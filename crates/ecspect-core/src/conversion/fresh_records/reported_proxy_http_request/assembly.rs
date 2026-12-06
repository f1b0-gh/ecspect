//! Stage a complete proxy request without taking over any existing owner.

use super::{
    Placement,
    records::{IndexedPools, MAX_OCCURRENCES, OBSERVATIONS, assemble},
    url,
};
use crate::conversion::Refusal;
use crate::{
    packages::transition::edit::{
        LocatedEdit, Segment, render_at_and_append_objects_wrapping_scalars, render_text_appends_at,
    },
    raw_document::{Kind, RawDocument, RawNode},
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

type Path = &'static [Segment<'static>];
type Pending = (Value, Path);
const HTTP: Path = &[Segment::Key("http")];
const URL: Path = &[Segment::Key("url")];
const AGENT: Path = &[Segment::Key("user_agent")];
const OBSERVATION_POOL: Path = &[
    Segment::Key("ecspect"),
    Segment::Key("target"),
    Segment::Key("http_request_observation"),
];
const HEADER_POOL: Path = &[
    Segment::Key("ecspect"),
    Segment::Key("target"),
    Segment::Key("http_request_source_header"),
];
const ADDRESSES: Path = &[Segment::Key("related"), Segment::Key("ip")];

pub(crate) struct Candidate {
    pub(crate) raw: String,
    pub(crate) wrapped: Vec<&'static str>,
    pub(crate) unconverted: Vec<String>,
}

fn lookup<'a>(root: RawNode<'a>, path: Path) -> Result<Option<RawNode<'a>>, Refusal> {
    let mut current = root;
    for step in path {
        let Segment::Key(key) = step else {
            return Err(Refusal::ContextShape);
        };
        if current.kind() != Kind::Object {
            return Err(Refusal::ContextShape);
        }
        let Some(child) = current.get(key) else {
            return Ok(None);
        };
        current = child;
    }
    Ok(Some(current))
}

fn pool(root: RawNode<'_>, path: Path, wrap: bool) -> Result<(usize, bool), Refusal> {
    let Some(value) = lookup(root, path)? else {
        return Ok((0, false));
    };
    if wrap && value.kind() == Kind::Object {
        return Ok((1, true));
    }
    let count = value.items().ok_or(Refusal::ContextShape)?.len();
    if count > MAX_OCCURRENCES {
        return Err(Refusal::OutputLimit);
    }
    Ok((count, false))
}

struct Forwarding {
    refs: Vec<String>,
    values: Option<Value>,
    existing_array: bool,
}

fn forwarding(context: RawNode<'_>, values: &[&str]) -> Result<Forwarding, Refusal> {
    if values.is_empty() {
        return Ok(Forwarding {
            refs: Vec::new(),
            values: None,
            existing_array: false,
        });
    }
    let existing = lookup(context, ADDRESSES)?;
    if let Some(scalar) = existing.and_then(RawNode::string) {
        if values.iter().all(|address| *address == scalar) {
            return Ok(Forwarding {
                refs: vec!["/related/ip".into(); values.len()],
                values: None,
                existing_array: false,
            });
        }
        return Err(Refusal::TargetConflict);
    }
    let mut pool = Vec::new();
    if let Some(existing) = existing {
        let items = existing.items().ok_or(Refusal::ContextShape)?;
        if items.len() > MAX_OCCURRENCES {
            return Err(Refusal::OutputLimit);
        }
        for value in items {
            pool.push(value.string().ok_or(Refusal::ContextShape)?);
        }
    }
    let before = pool.len();
    let mut indexes = BTreeMap::new();
    for (index, address) in pool.iter().enumerate() {
        indexes.entry(*address).or_insert(index);
    }
    let mut refs = Vec::with_capacity(values.len());
    for address in values {
        let index = match indexes.get(address) {
            Some(index) => *index,
            None => {
                let index = pool.len();
                if index >= MAX_OCCURRENCES {
                    return Err(Refusal::OutputLimit);
                }
                pool.push(address);
                indexes.insert(address, index);
                index
            }
        };
        refs.push(format!("/related/ip/{index}"));
    }
    Ok(Forwarding {
        refs,
        values: (pool.len() != before).then(|| json!(pool)),
        existing_array: existing.is_some(),
    })
}

/// The caller admits the selected root shapes and validates the completed candidate.
pub(crate) fn insert(
    context: RawNode<'_>,
    request: RawNode<'_>,
    methods: &[&str],
    categories: &[(u64, &str)],
    placement: Placement,
    existing_primary: bool,
) -> Result<Candidate, Refusal> {
    placement.require_unoccupied(context, existing_primary)?;
    let (http, wrap_http) = if existing_primary {
        (0, false)
    } else {
        pool(context, HTTP, true)?
    };
    let (observation, _) = pool(context, OBSERVATION_POOL, false)?;
    let (first_header, _) = pool(context, HEADER_POOL, false)?;
    let (user_agent, wrap_agent) = if request.get("user_agent").is_some() {
        pool(context, AGENT, true)?
    } else {
        (0, false)
    };
    let owner = format!("{OBSERVATIONS}/{observation}");
    let mut records = assemble(
        request,
        IndexedPools {
            http,
            observation,
            first_header,
            user_agent,
        },
        methods,
        placement,
        existing_primary,
    )?;
    let mut appends = Vec::new();
    let mut primary_edits = Vec::new();
    if existing_primary {
        for (pointer, path) in [
            (
                "/version",
                &[Segment::Key("http"), Segment::Key("version")][..],
            ),
            (
                "/request/id",
                &[
                    Segment::Key("http"),
                    Segment::Key("request"),
                    Segment::Key("id"),
                ],
            ),
            (
                "/request/referrer",
                &[
                    Segment::Key("http"),
                    Segment::Key("request"),
                    Segment::Key("referrer"),
                ],
            ),
            (
                "/request/bytes",
                &[
                    Segment::Key("http"),
                    Segment::Key("request"),
                    Segment::Key("bytes"),
                ],
            ),
            (
                "/request/body/bytes",
                &[
                    Segment::Key("http"),
                    Segment::Key("request"),
                    Segment::Key("body"),
                    Segment::Key("bytes"),
                ],
            ),
        ] {
            if let Some(value) = records.http.pointer(pointer) {
                if lookup(context, path)?.is_some() {
                    return Err(Refusal::TargetConflict);
                }
                primary_edits.push((value.clone(), path));
            }
        }
    } else {
        appends.push((records.http, HTTP));
    }
    let mut wraps = Vec::new();
    let mut wrapped = Vec::new();
    if wrap_http {
        wraps.push(HTTP);
        wrapped.push("/http");
    }
    if let Some(agent) = records.user_agent {
        appends.push((agent, AGENT));
        if wrap_agent {
            wraps.push(AGENT);
            wrapped.push("/user_agent");
        }
    }
    if let Some(url_source) = records.url {
        let (index, wrap_url) = pool(context, URL, true)?;
        if index >= MAX_OCCURRENCES {
            return Err(Refusal::OutputLimit);
        }
        let url = url::project(
            url_source,
            &owner,
            categories,
            placement.source_pointer(),
            &mut records.unconverted,
        )?;
        appends.push((url, URL));
        records.observation["url_ref"] = json!(format!("/url/{index}/ecspect/http_request"));
        if wrap_url {
            wraps.push(URL);
            wrapped.push("/url");
        }
    }
    let mut edits = vec![(json!(owner), placement.target_segments())];
    edits.extend(primary_edits);
    let mut text_append = None;
    if let Some(values) = records.forwarded {
        let plan = forwarding(context, &values)?;
        records.observation["x_forwarded_for_refs"] = json!(plan.refs);
        if let Some(values) = plan.values {
            if plan.existing_array {
                text_append = Some(values);
            } else {
                edits.push((values, ADDRESSES));
            }
        }
    }
    appends.push((records.observation, OBSERVATION_POOL));
    appends.extend(
        records
            .headers
            .into_iter()
            .map(|header| (header, HEADER_POOL)),
    );
    let expanded = text_append
        .map(|proposal| {
            let bytes = serde_json::to_vec(&proposal).map_err(|_| Refusal::OutputLimit)?;
            let decoded = RawDocument::parse(&bytes).map_err(|_| Refusal::OutputLimit)?;
            render_text_appends_at(
                context,
                &[LocatedEdit {
                    value: decoded.root(),
                    target: ADDRESSES,
                }],
            )
            .map_err(|_| Refusal::ContextShape)?
            .ok_or(Refusal::OutputLimit)
        })
        .transpose()?;
    let document = expanded
        .as_ref()
        .map(|text| RawDocument::parse(text.as_bytes()))
        .transpose()
        .map_err(|_| Refusal::OutputLimit)?;
    let base = document.as_ref().map_or(context, RawDocument::root);
    let raw = render(base, edits, appends, &wraps)?;
    Ok(Candidate {
        raw,
        wrapped,
        unconverted: records.unconverted,
    })
}

fn render(
    root: RawNode<'_>,
    edits: Vec<Pending>,
    appends: Vec<Pending>,
    wraps: &[Path],
) -> Result<String, Refusal> {
    let edit_count = edits.len();
    if edit_count + appends.len() + wraps.len() > MAX_OCCURRENCES {
        return Err(Refusal::OutputLimit);
    }
    let payloads = edits
        .into_iter()
        .chain(appends)
        .map(|(value, path)| {
            serde_json::to_vec(&value)
                .map(|bytes| (path, bytes))
                .map_err(|_| Refusal::OutputLimit)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let decoded = payloads
        .iter()
        .map(|(_, bytes)| RawDocument::parse(bytes).map_err(|_| Refusal::OutputLimit))
        .collect::<Result<Vec<_>, _>>()?;
    let operations = payloads
        .iter()
        .zip(&decoded)
        .map(|((path, _), doc)| LocatedEdit {
            value: doc.root(),
            target: path,
        })
        .collect::<Vec<_>>();
    let (edits, appends) = operations.split_at(edit_count);
    render_at_and_append_objects_wrapping_scalars(root, edits, appends, wraps)
        .map_err(|_| Refusal::ContextShape)?
        .ok_or(Refusal::OutputLimit)
}
