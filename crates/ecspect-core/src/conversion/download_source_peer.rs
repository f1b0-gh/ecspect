//! Download-source endpoints anchored to an explicitly associated File occurrence.
use super::{
    Domain, MEMBERS, POOL, POOL_PATH, POOL_POINTER, Projection, Refusal, admit_members, invalid,
    resolve_pointer,
};
use crate::{
    Error,
    conversion::{
        AssociationDeclaration, ObjectAssociationPlan, SourceObjectSelector, TextWitness,
        source_text,
    },
    packages::transition::edit::{LocatedEdit, Segment, render_at_and_append_objects},
    raw_document::{RawDocument, RawNode},
    validation::{NativeObjectSelector, ValidationPlan},
};
use serde_json::{Value, json};
use std::collections::BTreeSet;

const FILE_BINDING: &str = "file_download_source_endpoint";
const OWNER_BINDING: &str = "endpoint_source_owner";
const REF: &str = "source_endpoint_ref";
const CARRIER_PATH: [Segment<'_>; 1] = [Segment::Key("source")];

pub(super) struct Prepared {
    association: ObjectAssociationPlan,
    endpoint: SourceObjectSelector,
    target_file: NativeObjectSelector,
    known_members: BTreeSet<String>,
}

fn download(owner: RawNode<'_>) -> Option<RawNode<'_>> {
    owner.get("ecspect")?.get("download")
}

impl Prepared {
    pub(super) fn compile(
        reference: &Value,
        class: &str,
        native: &ValidationPlan,
    ) -> Result<Self, Error> {
        let source = SourceObjectSelector::from_reference(reference, class, &["file"])?;
        let endpoint = SourceObjectSelector::from_reference(
            reference,
            class,
            &["file", "download_info", "src_endpoint"],
        )?;
        let file_path = &reference["objects"]["file"]["attributes"]["path"];
        if source.object_type() != "file"
            || !source.is_singleton()
            || endpoint.object_type() != "network_endpoint"
            || !endpoint.is_singleton()
            || !source_text::scalar(reference, file_path)
            || !native.context_witness_scalar("file.path", "keyword")
            || !native.object_selector("source")?.admits_root_array()
            || !native.object_selector(POOL)?.admits_root_array()
        {
            return Err(invalid("invalid nested File download endpoint route"));
        }
        let association = ObjectAssociationPlan::new(
            source,
            native.object_selector("file")?,
            vec![TextWitness {
                source_depth: 0,
                source_field: "path".into(),
                target_depth: 0,
                target_field: "path".into(),
            }],
        )?
        .with_unique_identifier_witness(0, false)?
        .with_preserved_target_owners()?;
        native.check_reference_binding(
            FILE_BINDING,
            "file.ecspect.download.source_endpoint_ref",
            POOL,
            None,
        )?;
        native.check_reference_binding(
            OWNER_BINDING,
            &format!("{POOL}.native_ref"),
            "source",
            None,
        )?;
        let attrs = reference["objects"]["network_endpoint"]["attributes"]
            .as_object()
            .ok_or_else(|| invalid("missing OCSF endpoint members"))?;
        for member in &MEMBERS {
            let carrier = format!("source.{}", member.carrier);
            if attrs.get(member.source).is_none_or(|attribute| {
                attribute["type"] != member.source_kind
                    || !matches!(attribute.get("is_array"), None | Some(Value::Bool(false)))
                    || attribute.get("enum").is_some()
            }) || !native.context_witness_scalar(&carrier, member.ecs_kind)
            {
                return Err(invalid("download endpoint member domain differs"));
            }
            native.check_primitive_reference_alternative(
                &format!("endpoint_{}", member.reference),
                &format!("{POOL}.{}", member.reference),
                &carrier,
                member.value_type,
            )?;
        }
        Ok(Self {
            association,
            endpoint,
            target_file: native.object_selector("file")?,
            known_members: attrs.keys().cloned().collect(),
        })
    }

    pub(super) fn project(
        &self,
        input: &RawDocument<'_>,
        context: &RawDocument<'_>,
        native: &ValidationPlan,
        originals: (&[u8], &[u8]),
        proof: Option<&AssociationDeclaration>,
    ) -> Result<Projection, Refusal> {
        let selected = self
            .endpoint
            .select(input)
            .map_err(|_| Refusal::SourceValue)?;
        let files = self
            .target_file
            .select(context)
            .map_err(|_| Refusal::ContextShape)?;
        let root = context.root();
        let occurrences = selected.occurrences.as_slice();
        let prior = input.root().get("file").is_some_and(|source_file| {
            let source_path = source_file
                .get("path")
                .and_then(RawNode::string)
                .filter(|path| !path.is_empty());
            files.occurrences.iter().any(|target_file| {
                download(target_file.value)
                    .and_then(|record| record.get(REF))
                    .is_some()
                    && source_path.is_none_or(|path| {
                        target_file.value.get("path").and_then(RawNode::string) == Some(path)
                    })
            })
        });
        let endpoint = match occurrences {
            [] if proof.is_none() && !prior => {
                if !native.validate(context).structure_valid() {
                    return Err(Refusal::TargetInvalid);
                }
                return Ok(Projection {
                    candidate: context
                        .write_compact()
                        .map_err(|_| Refusal::Representation)?,
                    pairs: Vec::new(),
                    unconverted: Vec::new(),
                    unrecognized_members: 0,
                });
            }
            [] => None,
            [endpoint] if endpoint.ancestors.as_slice() == ["/file", "/file/download_info"] => {
                Some(endpoint)
            }
            _ => return Err(Refusal::SourceValue),
        };
        let verified = self
            .association
            .verify(originals.0, originals.1, proof.ok_or(Refusal::Association)?)
            .map_err(|_| Refusal::Association)?;
        let [owner] = verified.pairs.as_slice() else {
            return Err(Refusal::Association);
        };
        let target = resolve_pointer(root, &owner.target).ok_or(Refusal::Association)?;
        let record = download(target);
        let previous = record.and_then(|row| row.get(REF));
        let Some(endpoint) = endpoint else {
            return if previous.is_some() {
                Err(Refusal::TargetWithoutSource)
            } else {
                if !native.validate(context).structure_valid() {
                    return Err(Refusal::TargetInvalid);
                }
                Ok(Projection {
                    candidate: context
                        .write_compact()
                        .map_err(|_| Refusal::Representation)?,
                    pairs: Vec::new(),
                    unconverted: Vec::new(),
                    unrecognized_members: 0,
                })
            };
        };
        let reported = record.and_then(|row| row.get("reported"));
        if reported.is_some_and(|value| value.boolean() != Some(true)) {
            return Err(Refusal::TargetConflict);
        }
        let pool = resolve_pointer(root, POOL_POINTER);
        let (pointer, carrier, reuse) = if let Some(previous) = previous {
            let pointer = previous.string().ok_or(Refusal::TargetConflict)?;
            let index = pointer
                .strip_prefix(&format!("{POOL_POINTER}/"))
                .and_then(|index| index.parse::<usize>().ok())
                .ok_or(Refusal::TargetConflict)?;
            if pointer != format!("{POOL_POINTER}/{index}")
                || reported.is_none()
                || files
                    .occurrences
                    .iter()
                    .filter(|file| {
                        download(file.value)
                            .and_then(|row| row.get(REF))
                            .and_then(RawNode::string)
                            == Some(pointer)
                    })
                    .count()
                    != 1
            {
                return Err(Refusal::TargetConflict);
            }
            let row = resolve_pointer(root, pointer).ok_or(Refusal::TargetConflict)?;
            let carrier = row
                .get("native_ref")
                .and_then(RawNode::string)
                .ok_or(Refusal::TargetConflict)?;
            if row.get("source_kind").and_then(RawNode::string) != Some("network_endpoint")
                || row.get("native_scope").and_then(RawNode::string) != Some("source")
                || pool
                    .and_then(RawNode::items)
                    .into_iter()
                    .flatten()
                    .filter(|entry| {
                        entry.get("native_ref").and_then(RawNode::string) == Some(carrier)
                    })
                    .count()
                    != 1
            {
                return Err(Refusal::TargetConflict);
            }
            (pointer.to_owned(), carrier.to_owned(), Some(row))
        } else {
            let row_count = count_array(pool)?;
            let carrier_count = count_array(root.get("source"))?;
            if row_count >= 4096 || carrier_count >= 4096 {
                return Err(Refusal::OutputLimit);
            }
            (
                format!("{POOL_POINTER}/{row_count}"),
                format!("/source/{carrier_count}"),
                None,
            )
        };
        let admitted = admit_members(endpoint.value)?;
        if reuse.is_some_and(|row| {
            MEMBERS.iter().any(|member| {
                row.get(member.reference).is_some()
                    != admitted
                        .fields
                        .iter()
                        .any(|(supplied, _, _)| supplied.source == member.source)
            })
        }) {
            return Err(Refusal::TargetWithoutSource);
        }
        let mut pairs = vec![(endpoint.pointer.clone(), pointer.clone())];
        let mut member_links = Vec::new();
        let mut fields = Vec::new();
        let mut observation =
            json!({"source_kind":"network_endpoint","native_scope":"source","native_ref":carrier});
        for (member, value, domain) in admitted.fields {
            let target = format!("{carrier}/{}", member.carrier);
            if let Some(row) = reuse {
                let existing = resolve_pointer(root, &target).ok_or(Refusal::TargetConflict)?;
                if row.get(member.reference).and_then(RawNode::string) != Some(target.as_str())
                    || Domain::read(member.source, existing) != Some(domain)
                    || (domain == Domain::Host && existing.string() != value.string())
                {
                    return Err(Refusal::TargetConflict);
                }
            } else {
                fields.push(format!(
                    "\"{}\":{}",
                    member.carrier,
                    value.write_compact().map_err(|_| Refusal::Representation)?
                ));
                observation[member.reference] = json!(target);
            }
            member_links.push((
                format!("endpoint_{}", member.reference),
                format!("{pointer}/{}", member.reference),
                target.clone(),
            ));
            pairs.push((format!("{}/{}", endpoint.pointer, member.source), target));
        }
        let mut unconverted = Vec::new();
        let mut unrecognized_members = 0;
        for (name, _) in admitted.node.members().ok_or(Refusal::SourceValue)? {
            if !MEMBERS.iter().any(|member| member.source == name) {
                if self.known_members.contains(name) {
                    unconverted.push(format!("{}/{name}", endpoint.pointer));
                } else {
                    unrecognized_members += 1;
                }
            }
        }
        let candidate = if reuse.is_some() {
            context
                .write_compact()
                .map_err(|_| Refusal::Representation)?
        } else {
            append(
                root,
                &owner.target,
                reported.is_some(),
                &pointer,
                &fields,
                &observation,
            )?
        };
        let output = RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        if !native.validate(&output).structure_valid() {
            return Err(Refusal::TargetInvalid);
        }
        native
            .verify_constructed_inline_links(
                FILE_BINDING,
                &[(
                    &format!("{}/ecspect/download/{REF}", owner.target),
                    &pointer,
                )],
                &output,
            )
            .and_then(|()| {
                native.verify_constructed_inline_links(
                    OWNER_BINDING,
                    &[(&format!("{pointer}/native_ref"), &carrier)],
                    &output,
                )
            })
            .map_err(|_| Refusal::TargetInvalid)?;
        if native.has_competing_inline_reference(
            &output,
            &format!("{}/ecspect/download/{REF}", owner.target),
            &pointer,
        ) {
            return Err(Refusal::TargetConflict);
        }
        for (binding, from, to) in member_links {
            native
                .verify_constructed_inline_links(&binding, &[(&from, &to)], &output)
                .map_err(|_| Refusal::TargetInvalid)?;
        }
        Ok(Projection {
            candidate,
            pairs,
            unconverted,
            unrecognized_members,
        })
    }
}

fn count_array(node: Option<RawNode<'_>>) -> Result<usize, Refusal> {
    node.map(|value| {
        value
            .items()
            .map(|items| items.len())
            .ok_or(Refusal::TargetConflict)
    })
    .transpose()
    .map(|count| count.unwrap_or(0))
}

fn append(
    root: RawNode<'_>,
    owner: &str,
    already_reported: bool,
    pointer: &str,
    fields: &[String],
    observation: &Value,
) -> Result<String, Refusal> {
    let mut download_path = vec![Segment::Key("file")];
    if owner != "/file" {
        let index = owner
            .strip_prefix("/file/")
            .and_then(|p| p.parse().ok())
            .ok_or(Refusal::Association)?;
        download_path.push(Segment::Index(index));
    }
    download_path.extend([Segment::Key("ecspect"), Segment::Key("download")]);
    let mut ref_path = download_path.clone();
    ref_path.push(Segment::Key(REF));
    download_path.push(Segment::Key("reported"));
    let reference = serde_json::to_vec(pointer).map_err(|_| Refusal::Representation)?;
    let reference = RawDocument::parse(&reference).map_err(|_| Refusal::Representation)?;
    let reported = RawDocument::parse(b"true").map_err(|_| Refusal::Representation)?;
    let mut edits = vec![LocatedEdit {
        value: reference.root(),
        target: &ref_path,
    }];
    if !already_reported {
        edits.push(LocatedEdit {
            value: reported.root(),
            target: &download_path,
        });
    }
    let carrier = format!("{{{}}}", fields.join(","));
    let carrier = RawDocument::parse(carrier.as_bytes()).map_err(|_| Refusal::Representation)?;
    let observation = serde_json::to_vec(observation).map_err(|_| Refusal::Representation)?;
    let observation = RawDocument::parse(&observation).map_err(|_| Refusal::Representation)?;
    render_at_and_append_objects(
        root,
        &edits,
        &[
            LocatedEdit {
                value: carrier.root(),
                target: &CARRIER_PATH,
            },
            LocatedEdit {
                value: observation.root(),
                target: &POOL_PATH,
            },
        ],
    )
    .map_err(|_| Refusal::TargetConflict)?
    .ok_or(Refusal::OutputLimit)
}
