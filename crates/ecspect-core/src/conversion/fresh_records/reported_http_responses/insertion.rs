//! Stage complete HTTP response occurrences before applying any event edits.

use super::{MAX_RECORDS, RESPONSE_PATH, Role, assemble};
use crate::conversion::Refusal;
use crate::{
    packages::transition::edit::{
        LocatedEdit, Segment, render_at_and_append_objects_wrapping_scalars,
    },
    raw_document::{Kind, RawDocument, RawNode},
};
use serde_json::{Value, json};

type Path = &'static [Segment<'static>];
type Pending = (Value, Path);

const HTTP: Path = &[Segment::Key("http")];
const OBSERVATIONS: Path = &[
    Segment::Key("ecspect"),
    Segment::Key("target"),
    Segment::Key("http_response_observation"),
];
const HEADERS: Path = &[
    Segment::Key("ecspect"),
    Segment::Key("target"),
    Segment::Key("http_response_source_header"),
];
const EVENT_REFERENCE: Path = &[
    Segment::Key("ecspect"),
    Segment::Key("target"),
    Segment::Key("http"),
    Segment::Key("response_observation_ref"),
];
const PROXY_REFERENCE: Path = &[
    Segment::Key("ecspect"),
    Segment::Key("target"),
    Segment::Key("network"),
    Segment::Key("proxy_http_response_ref"),
];

fn lookup<'a>(root: RawNode<'a>, path: Path) -> Result<Option<RawNode<'a>>, Refusal> {
    let mut value = Some(root);
    for segment in path {
        let Some(owner) = value else {
            break;
        };
        let Segment::Key(key) = segment else {
            return Err(Refusal::ContextShape);
        };
        if owner.kind() != Kind::Object {
            return Err(Refusal::ContextShape);
        }
        value = owner.get(key);
    }
    Ok(value)
}

fn array_size(value: Option<RawNode<'_>>) -> Result<usize, Refusal> {
    let size = value
        .map(|node| {
            node.items()
                .map(|items| items.len())
                .ok_or(Refusal::ContextShape)
        })
        .transpose()?
        .unwrap_or(0);
    if size > MAX_RECORDS {
        return Err(Refusal::OutputLimit);
    }
    Ok(size)
}

fn render(
    context: RawNode<'_>,
    edits: Vec<Pending>,
    appends: Vec<Pending>,
    wrap_http: bool,
) -> Result<String, Refusal> {
    let edit_count = edits.len();
    if edit_count + appends.len() + usize::from(wrap_http) > MAX_RECORDS {
        return Err(Refusal::OutputLimit);
    }
    let encoded = edits
        .into_iter()
        .chain(appends)
        .map(|(value, path)| {
            let bytes = serde_json::to_vec(&value).map_err(|_| Refusal::OutputLimit)?;
            Ok((bytes, path))
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    let documents = encoded
        .iter()
        .map(|(bytes, _)| RawDocument::parse(bytes).map_err(|_| Refusal::OutputLimit))
        .collect::<Result<Vec<_>, _>>()?;
    let changes: Vec<_> = documents
        .iter()
        .zip(&encoded)
        .map(|(document, (_, target))| LocatedEdit {
            value: document.root(),
            target,
        })
        .collect();
    let (fields, objects) = changes.split_at(edit_count);
    let wraps = [HTTP];
    render_at_and_append_objects_wrapping_scalars(
        context,
        fields,
        objects,
        if wrap_http { &wraps } else { &[] },
    )
    .map_err(|_| Refusal::ContextShape)?
    .ok_or(Refusal::OutputLimit)
}

/// The caller must admit the HTTP array and validate the completed candidate.
pub(super) fn insert(
    context: RawNode<'_>,
    responses: [Option<RawNode<'_>>; 2],
) -> Result<Option<String>, Refusal> {
    if responses.iter().all(Option::is_none) {
        return Ok(None);
    }
    let http = lookup(context, HTTP)?;
    let wrap_http = http.is_some_and(|node| node.kind() == Kind::Object);
    let mut indices = [
        if wrap_http { 1 } else { array_size(http)? },
        array_size(lookup(context, OBSERVATIONS)?)?,
        array_size(lookup(context, HEADERS)?)?,
    ];
    let mut edits = Vec::new();
    let mut appends = Vec::new();
    let routes = [
        (Role::Event, EVENT_REFERENCE),
        (Role::Proxy, PROXY_REFERENCE),
    ];
    for (source, (role, reference)) in responses.into_iter().zip(routes) {
        let Some(source) = source else {
            continue;
        };
        if lookup(context, reference)?.is_some() {
            return Err(Refusal::TargetConflict);
        }
        let records = assemble(source, role, indices)?;
        edits.push((json!(format!("{RESPONSE_PATH}/{}", indices[1])), reference));
        appends.push((records.http, HTTP));
        appends.push((records.observation, OBSERVATIONS));
        indices[0] += 1;
        indices[1] += 1;
        indices[2] += records.headers.len();
        appends.extend(records.headers.into_iter().map(|value| (value, HEADERS)));
    }
    render(context, edits, appends, wrap_http).map(Some)
}
