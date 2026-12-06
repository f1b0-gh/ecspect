//! Append reported sensors and their reciprocal analytic references in one edit.
use crate::{
    conversion::{Refusal, anchored_records::RecordPair, reference_value_groups::bounded_json},
    packages::transition::edit::{LocatedEdit, Segment, render_at_and_append_objects},
    raw_document::{Limits, RawDocument, RawNode},
    validation::resolve_pointer,
};
use serde_json::{Value, json};

use crate::conversion::reported_analytic_sensor_anchor as anchor;
#[path = "reported_analytic_sensor_projection.rs"]
mod projection;
pub(super) use projection::Prepared;

const SENSOR_ROOT: &str = "/analytic/sensor_info_list";
const POOL: &str = "/ecspect/target/analytic_sensor";
const POOL_PATH: &[Segment<'_>] = &[
    Segment::Key("ecspect"),
    Segment::Key("target"),
    Segment::Key("analytic_sensor"),
];

pub(super) struct Output {
    pub(super) candidate: String,
    pub(super) roots: Vec<RecordPair>,
    pub(super) fields: Vec<RecordPair>,
    pub(super) references: Vec<RecordPair>,
    pub(super) unconverted: Vec<String>,
    pub(super) empty: bool,
}

pub(super) fn allocate(
    prepared: &Prepared,
    analytic: RawNode<'_>,
    (original, staged): (RawNode<'_>, RawNode<'_>),
    role: &str,
) -> Result<Output, Refusal> {
    let rule = anchor::bind(analytic, original, staged, role, "analytic")?;
    let refs = format!("{}/ecspect/analytic/sensor_refs", rule.pointer);
    if [original, staged]
        .into_iter()
        .any(|root| resolve_pointer(root, &refs).is_some())
    {
        return Err(Refusal::TargetConflict);
    }
    let offset = match (
        resolve_pointer(original, POOL),
        resolve_pointer(staged, POOL),
    ) {
        (None, None) => 0,
        (Some(before), Some(now)) if before.same_value(now) => {
            now.items().ok_or(Refusal::ContextShape)?.len()
        }
        _ => return Err(Refusal::TargetConflict),
    };
    let limit = Limits::default().max_bytes;
    let rows = prepared
        .project(analytic, &rule.pointer, limit)?
        .ok_or(Refusal::SourceValue)?;
    if offset.saturating_add(rows.len()) > 4096 || rows.len() >= 4096 {
        return Err(Refusal::OutputLimit);
    }
    let mut output = Output {
        candidate: String::new(),
        roots: Vec::new(),
        fields: Vec::new(),
        references: rule
            .witnesses
            .into_iter()
            .map(|(field, leaf)| RecordPair {
                source: format!("/analytic/{field}"),
                target: format!("{}/{leaf}", rule.pointer),
            })
            .collect(),
        unconverted: Vec::new(),
        empty: rows.is_empty(),
    };
    let mut values = Vec::new();
    let mut slots = Vec::new();
    let mut budget = limit;
    for (index, row) in rows.into_iter().enumerate() {
        let source = format!("{SENSOR_ROOT}/{index}");
        let target = format!("{POOL}/{}", offset + index);
        budget = budget
            .checked_sub(source.len() + target.len() + 96)
            .ok_or(Refusal::OutputLimit)?;
        for (from, to) in row.fields {
            budget = budget
                .checked_sub(source.len() + target.len() + from.len() + to.len() + 32)
                .ok_or(Refusal::OutputLimit)?;
            output.fields.push(RecordPair {
                source: format!("{source}/{from}"),
                target: format!("{target}/{to}"),
            });
        }
        for path in row.unconverted {
            budget = budget
                .checked_sub(source.len().saturating_add(path.len()).saturating_add(32))
                .ok_or(Refusal::OutputLimit)?;
            output.unconverted.push(format!("{source}{path}"));
        }
        slots.push(target.clone());
        output.roots.push(RecordPair { source, target });
        values.push(Value::Object(row.value));
    }
    let encoded = bounded_json(&json!({"rows":values,"sensor_refs":slots}), budget)?;
    let patch = RawDocument::parse(encoded.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
    let value = patch
        .root()
        .get("sensor_refs")
        .ok_or(Refusal::Representation)?;
    let rows = patch
        .root()
        .get("rows")
        .and_then(RawNode::items)
        .ok_or(Refusal::Representation)?;
    let appends: Vec<_> = rows
        .map(|value| LocatedEdit {
            target: POOL_PATH,
            value,
        })
        .collect();
    let mut path = vec![Segment::Key("rule")];
    if let Some(index) = rule.index {
        path.push(Segment::Index(index));
    }
    path.extend([
        Segment::Key("ecspect"),
        Segment::Key("analytic"),
        Segment::Key("sensor_refs"),
    ]);
    output.candidate = render_at_and_append_objects(
        staged,
        &[LocatedEdit {
            target: &path,
            value,
        }],
        &appends,
    )
    .map_err(|_| Refusal::TargetConflict)?
    .ok_or(Refusal::OutputLimit)?;
    Ok(output)
}
