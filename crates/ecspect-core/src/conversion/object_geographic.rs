//! Geographic facts projected only through independently verified owner pairs.
use super::{
    ConversionPlan, Effect, Error, ObjectAssociationPlan, ObjectGeographicRule, OccurrenceResult,
    ProjectionReport, Refusal, Rule, RuleResult, SourceObjectSelector,
    geographic::{Coordinates, GeographicError, GeographicSourcePlan},
    invalid, object_integer, source_text,
};
use crate::{
    packages::{
        ObservationState,
        retirement::observe,
        transition::edit::{self, LocatedEdit, Segment},
    },
    raw_document::{Limits, RawDocument, RawNode},
    validation::{ValidationPlan, resolve_pointer},
};
use serde_json::Value;

const MAX_AXIS_TEXT_BYTES: usize = 32_766;

pub(super) fn check_source<'a>(
    r: &ObjectGeographicRule,
    reference: &'a Value,
    class: &str,
) -> Result<&'a Value, Error> {
    check_fields(
        &r.source_object,
        &r.object_path().collect::<Vec<_>>(),
        reference,
        class,
    )
}
pub(super) fn check_fields<'a>(
    object: &str,
    path: &[&str],
    reference: &'a Value,
    class: &str,
) -> Result<&'a Value, Error> {
    let selector = SourceObjectSelector::from_reference(reference, class, path)?;
    if selector.object_type() != object
        || !matches!(object, "location" | "unmanned_system_operating_area")
    {
        return Err(invalid(
            "geographic source owner differs from the reviewed OCSF object",
        ));
    }
    let attrs = &reference["objects"][object]["attributes"];
    check_coordinate_members(
        attrs
            .as_object()
            .ok_or_else(|| invalid("geographic source members missing"))?,
    )?;
    Ok(attrs)
}

pub(super) fn check_coordinate_members(
    attrs: &serde_json::Map<String, Value>,
) -> Result<(), Error> {
    for (field, array) in [("coordinates", true), ("lat", false), ("long", false)] {
        let attr = attrs
            .get(field)
            .ok_or_else(|| invalid("geographic coordinate source member missing"))?;
        let shape = match attr.get("is_array") {
            None => Some(false),
            Some(Value::Bool(value)) => Some(*value),
            _ => None,
        };
        if attr["type"] != "float_t"
            || shape != Some(array)
            || attr.get("enum").is_some()
            || attr["requirement"] != "optional"
        {
            return Err(invalid(
                "geographic source coordinate type, shape or presence differs",
            ));
        }
    }
    Ok(())
}
pub(super) struct Prepared {
    reader: GeographicSourcePlan,
    paths: [String; 3],
}
impl Prepared {
    pub(super) fn compile(
        r: &ObjectGeographicRule,
        reference: &Value,
        class: &str,
    ) -> Result<Self, Error> {
        check_source(r, reference, class)?;
        Ok(Self {
            reader: GeographicSourcePlan::new(SourceObjectSelector::from_reference(
                reference,
                class,
                &r.object_path().collect::<Vec<_>>(),
            )?)?,
            paths: [
                r.source_path("coordinates"),
                r.source_path("lat"),
                r.source_path("long"),
            ],
        })
    }
    pub(super) fn validate(&self, input: &RawDocument<'_>) -> Result<(), Option<&str>> {
        self.reader
            .select(input)
            .map(|_| ())
            .map_err(|error| match error {
                GeographicError::Traversal(_) => None,
                GeographicError::Coordinate { field, .. } => {
                    let index = match field {
                        "coordinates" => 0,
                        "lat" => 1,
                        "long" => 2,
                        _ => return None,
                    };
                    self.paths.get(index).map(String::as_str)
                }
            })
    }
}

pub(super) fn compile_association(
    r: &ObjectGeographicRule,
    reference: &Value,
    class: &str,
    plan: &ValidationPlan,
    rules: &[Rule],
) -> Result<ObjectAssociationPlan, Error> {
    check_source(r, reference, class)?;
    let path = r.object_path().collect::<Vec<_>>();
    let source = SourceObjectSelector::from_reference(reference, class, &path)?;
    let (owner, _) = r
        .target_path
        .rsplit_once('.')
        .ok_or_else(|| invalid("geographic target owner missing"))?;
    let target = plan.object_selector(owner)?;
    let prefix = format!("{owner}.");
    if !plan.occurrence_geo_point(&r.target_path)
        || ![&r.target_latitude_path, &r.target_longitude_path]
            .into_iter()
            .all(|field| field.starts_with(&prefix) && plan.occurrence_scalar(field, true))
    {
        return Err(invalid(
            "geographic targets require one current native point and two scalar texts within the same owner",
        ));
    }
    for witness in &r.witnesses {
        let end = path
            .len()
            .checked_sub(witness.source_depth)
            .filter(|n| *n > 0)
            .ok_or_else(|| invalid("geographic witness source ancestor missing"))?;
        let ancestor = SourceObjectSelector::from_reference(reference, class, &path[..end])?;
        let attr =
            &reference["objects"][ancestor.object_type()]["attributes"][&witness.source_field];
        if !source_text::scalar(reference, attr) {
            return Err(invalid(
                "geographic witness requires independently declared scalar source text",
            ));
        }
        let field = target.child_path(witness.target_depth, &witness.target_field)?;
        if !plan.occurrence_scalar(&field, true) {
            return Err(invalid(
                "geographic witness requires current scalar native text",
            ));
        }
        object_integer::independent(&field, rules)?;
    }
    ObjectAssociationPlan::new(source, target, r.witnesses.clone())
}

pub(super) enum Desired<'a> {
    Absent,
    Point {
        longitude: RawNode<'a>,
        latitude: RawNode<'a>,
    },
    AxisText(RawNode<'a>),
}
fn target_axes(node: RawNode<'_>) -> Option<(RawNode<'_>, RawNode<'_>)> {
    if let Some(mut items) = node.items().filter(|items| items.len() == 2) {
        return Some((items.next()?, items.next()?));
    }
    if node.members()?.count() != 2 {
        return None;
    }
    if let (Some(longitude), Some(latitude)) = (node.get("lon"), node.get("lat")) {
        return Some((longitude, latitude));
    }
    if node.get("type").and_then(RawNode::string) != Some("Point") {
        return None;
    }
    let mut items = node
        .get("coordinates")?
        .items()
        .filter(|items| items.len() == 2)?;
    Some((items.next()?, items.next()?))
}
impl Desired<'_> {
    pub(super) fn present(&self) -> bool {
        !matches!(self, Self::Absent)
    }
    pub(super) fn matches(&self, node: RawNode<'_>) -> bool {
        match self {
            Self::Absent => false,
            Self::Point {
                longitude,
                latitude,
            } => target_axes(node).is_some_and(|(lon, lat)| {
                lon.number() == longitude.number() && lat.number() == latitude.number()
            }),
            Self::AxisText(axis) => node
                .string()
                .filter(|text| text.len() <= MAX_AXIS_TEXT_BYTES)
                .is_some_and(|text| {
                    RawDocument::parse(text.as_bytes()).is_ok_and(|raw| {
                        raw.root().number_token() == Some(text)
                            && raw.root().number() == axis.number()
                    })
                }),
        }
    }
    pub(super) fn encoded(&self) -> Result<String, Refusal> {
        match self {
            Self::Absent => Err(Refusal::SourceValue),
            Self::Point {
                longitude,
                latitude,
            } => {
                let longitude = longitude.number_token().ok_or(Refusal::SourceValue)?;
                let latitude = latitude.number_token().ok_or(Refusal::SourceValue)?;
                if longitude
                    .len()
                    .saturating_add(latitude.len())
                    .saturating_add(3)
                    > Limits::default().max_bytes
                {
                    return Err(Refusal::OutputLimit);
                }
                Ok(format!("[{longitude},{latitude}]"))
            }
            Self::AxisText(axis) => {
                let token = axis.number_token().ok_or(Refusal::SourceValue)?;
                if token.len() > MAX_AXIS_TEXT_BYTES {
                    return Err(Refusal::OutputLimit);
                }
                // JSON number tokens contain no characters requiring string escaping.
                Ok(format!("\"{token}\""))
            }
        }
    }
}
fn refuse(report: &mut ProjectionReport<'_>, index: usize, reason: Refusal) -> Option<String> {
    report.refused_rule = Some(index);
    report.refusal = Some(reason);
    None
}
pub(super) fn project<'p>(
    plan: &'p ConversionPlan,
    input: &RawDocument<'_>,
    base: &RawDocument<'_>,
    staged: &RawDocument<'_>,
    report: &mut ProjectionReport<'p>,
) -> Result<Option<String>, Error> {
    let mut insertions = Vec::new();
    let mut generated_bytes = 0_usize;
    let mut report_bytes = 0_usize;
    for association_index in 0..report.object_associations.len() {
        let index = report.object_associations[association_index].rule_index;
        let Rule::ObjectGeographic(r) = &plan.rules[index] else {
            continue;
        };
        let prepared = plan.object_geographics[index]
            .as_ref()
            .ok_or_else(|| invalid("geographic preparation missing"))?;
        let (owner, _) = r
            .target_path
            .rsplit_once('.')
            .ok_or_else(|| invalid("geographic owner missing"))?;
        let prefix = format!("{owner}.");
        let paths = [
            &r.target_path,
            &r.target_latitude_path,
            &r.target_longitude_path,
        ]
        .map(|path| {
            path.strip_prefix(&prefix)
                .map(|suffix| suffix.split('.').collect::<Vec<_>>())
                .ok_or_else(|| invalid("geographic target owner changed"))
        });
        let [point, latitude, longitude] = paths;
        let paths = [point?, latitude?, longitude?];
        let mut changed = false;
        let mut existing = false;
        for pair_index in 0..report.object_associations[association_index]
            .verification
            .pairs
            .len()
        {
            let pair = &report.object_associations[association_index]
                .verification
                .pairs[pair_index];
            let source = resolve_pointer(input.root(), &pair.source)
                .ok_or_else(|| invalid("verified geographic source missing"))?;
            let target = resolve_pointer(base.root(), &pair.target)
                .ok_or_else(|| invalid("verified geographic target missing"))?;
            let coordinates = match prepared.reader.read(source) {
                Ok(value) => value,
                Err(_) => return Ok(refuse(report, index, Refusal::SourceValue)),
            };
            let desired = desired(coordinates);
            let source_present = desired.iter().any(Desired::present);
            let mut occurrence_changed = false;
            let mut occurrence_existing = false;
            for (wanted, path) in desired.iter().zip(&paths) {
                let current = observe(target, path);
                if !matches!(
                    current.observation.state,
                    ObservationState::Absent | ObservationState::Present
                ) {
                    return Ok(refuse(report, index, Refusal::Representation));
                }
                if let Some(current) = current.node {
                    if !wanted.present() {
                        return Ok(refuse(
                            report,
                            index,
                            if source_present {
                                Refusal::TargetConflict
                            } else {
                                Refusal::TargetWithoutSource
                            },
                        ));
                    }
                    if !wanted.matches(current) {
                        return Ok(refuse(report, index, Refusal::TargetConflict));
                    }
                    occurrence_existing = true;
                } else if wanted.present() {
                    let encoded = match wanted.encoded() {
                        Ok(value) => value,
                        Err(reason) => return Ok(refuse(report, index, reason)),
                    };
                    generated_bytes = generated_bytes.saturating_add(encoded.len());
                    if generated_bytes > Limits::default().max_bytes || insertions.len() >= 4096 {
                        return Ok(refuse(report, index, Refusal::OutputLimit));
                    }
                    let mut location = object_integer::typed_owner(base.root(), &pair.target)?;
                    location.extend(path.iter().map(|key| Segment::Key(key)));
                    insertions.push((encoded, location));
                    occurrence_changed = true;
                }
            }
            report_bytes = report_bytes
                .saturating_add(pair.source.len())
                .saturating_add(pair.target.len());
            if report_bytes > Limits::default().max_bytes {
                return Ok(refuse(report, index, Refusal::OutputLimit));
            }
            report.object_occurrences.push(OccurrenceResult {
                rule_index: index,
                source_pointer: pair.source.clone(),
                target_pointer: pair.target.clone(),
                effect: if occurrence_changed {
                    Effect::Project
                } else if occurrence_existing {
                    Effect::AlreadyPresent
                } else {
                    Effect::Absent
                },
            });
            changed |= occurrence_changed;
            existing |= occurrence_existing;
        }
        report.rules.push(RuleResult {
            rule: &plan.rules[index],
            effect: if changed {
                Effect::Project
            } else if existing {
                Effect::AlreadyPresent
            } else {
                Effect::Absent
            },
            targets: Vec::new(),
        });
    }
    let documents = insertions
        .iter()
        .map(|(value, _)| RawDocument::parse(value.as_bytes()))
        .collect::<Result<Vec<_>, _>>()?;
    let edits = insertions
        .iter()
        .zip(&documents)
        .map(|((_, path), doc)| LocatedEdit {
            value: doc.root(),
            target: path,
        })
        .collect::<Vec<_>>();
    let candidate = edit::render_at(staged.root(), &edits)?;
    if candidate.is_none() {
        report.refusal = Some(Refusal::OutputLimit);
    }
    report
        .rules
        .sort_by_key(|r| plan.rules.iter().position(|p| std::ptr::eq(p, r.rule)));
    Ok(candidate)
}

pub(super) fn desired(coordinates: Coordinates<'_>) -> [Desired<'_>; 3] {
    match coordinates {
        Coordinates::Absent => [Desired::Absent, Desired::Absent, Desired::Absent],
        Coordinates::Point {
            longitude,
            latitude,
        } => [
            Desired::Point {
                longitude,
                latitude,
            },
            Desired::Absent,
            Desired::Absent,
        ],
        Coordinates::Latitude(axis) => [Desired::Absent, Desired::AxisText(axis), Desired::Absent],
        Coordinates::Longitude(axis) => [Desired::Absent, Desired::Absent, Desired::AxisText(axis)],
    }
}
