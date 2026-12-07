//! Statically bound geographic facts; every source and target parent is scalar.
use super::{
    ConversionPlan, Effect, Error, OccurrenceResult, ProjectionReport, Refusal, Rule, RuleResult,
    SingletonGeographicRule, SourceObjectSelector,
    geographic::{Coordinates, GeographicSourcePlan},
    invalid, object_geographic,
    singleton_presence::Presence,
};
use crate::{
    packages::{
        ObservationState,
        retirement::observe,
        transition::edit::{self, LocatedEdit, Segment},
    },
    raw_document::{Kind, Limits, RawDocument, RawNode},
    validation::ValidationPlan,
};
use serde_json::Value;

pub(super) fn check_source<'a>(
    r: &SingletonGeographicRule,
    reference: &'a Value,
    class: &str,
) -> Result<&'a Value, Error> {
    let path = r.object_path().collect::<Vec<_>>();
    if !SourceObjectSelector::from_reference(reference, class, &path)?.is_singleton() {
        return Err(invalid(
            "singleton geography requires scalar source parents",
        ));
    }
    object_geographic::check_fields(&r.source_object, &path, reference, class)
}

pub(super) fn check_target(
    r: &SingletonGeographicRule,
    plan: &ValidationPlan,
) -> Result<(), Error> {
    let (owner, _) = r
        .target_path
        .rsplit_once('.')
        .ok_or_else(|| invalid("geographic target owner missing"))?;
    let prefix = format!("{owner}.");
    if !plan.object_selector(owner)?.is_singleton()
        || !plan.occurrence_geo_point(&r.target_path)
        || ![&r.target_latitude_path, &r.target_longitude_path]
            .into_iter()
            .all(|path| path.starts_with(&prefix) && plan.singleton_scalar(path, true))
    {
        return Err(invalid(
            "singleton geography requires a current point and scalar texts within scalar owners",
        ));
    }
    Ok(())
}

pub(super) struct Prepared {
    path: Vec<(String, bool)>,
    reader: GeographicSourcePlan,
    presence: Presence,
    source_pointer: String,
    target_pointer: String,
}
impl Prepared {
    pub(super) fn compile(
        r: &SingletonGeographicRule,
        reference: &Value,
        class: &str,
    ) -> Result<Self, Error> {
        check_source(r, reference, class)?;
        let mut attrs = &reference["classes"][class]["attributes"];
        let mut path = Vec::new();
        for key in r.object_path() {
            let attr = &attrs[key];
            path.push((key.to_owned(), attr["requirement"] == "required"));
            let object = attr["object_type"]
                .as_str()
                .ok_or_else(|| invalid("source owner missing"))?;
            attrs = &reference["objects"][object]["attributes"];
        }
        let owner = r
            .target_path
            .rsplit_once('.')
            .ok_or_else(|| invalid("target owner missing"))?
            .0;
        Ok(Self {
            source_pointer: format!("/{}", r.object_path().collect::<Vec<_>>().join("/")),
            target_pointer: format!("/{}", owner.replace('.', "/")),
            path,
            reader: GeographicSourcePlan::new(SourceObjectSelector::from_reference(
                reference,
                class,
                &r.object_path().collect::<Vec<_>>(),
            )?)?,
            presence: Presence::compile(
                &reference["objects"][&r.source_object],
                &["coordinates", "lat", "long"],
            )?,
        })
    }
    fn read<'a>(&self, mut node: RawNode<'a>) -> Result<(Coordinates<'a>, bool), Refusal> {
        for (key, required) in &self.path {
            if node.kind() != Kind::Object {
                return Err(Refusal::SourceValue);
            }
            let Some(child) = node.get(key) else {
                return if *required {
                    Err(Refusal::SourceValue)
                } else {
                    Ok((Coordinates::Absent, false))
                };
            };
            if child.kind() != Kind::Object {
                return Err(Refusal::SourceValue);
            }
            node = child;
        }
        self.presence.validate(node)?;
        Ok((
            self.reader.read(node).map_err(|_| Refusal::SourceValue)?,
            true,
        ))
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
    for (index, prepared) in plan.singleton_geographics.iter().enumerate() {
        let Some(prepared) = prepared else {
            continue;
        };
        let Rule::SingletonGeographic(r) = &plan.rules[index] else {
            return Err(invalid("geographic singleton preparation differs"));
        };
        let (coordinates, present) = match prepared.read(input.root()) {
            Ok(value) => value,
            Err(reason) => return Ok(refuse(report, index, reason)),
        };
        let desired = object_geographic::desired(coordinates);
        let source_present = desired.iter().any(object_geographic::Desired::present);
        let mut changed = false;
        let mut existing = false;
        for (wanted, full) in desired.iter().zip([
            &r.target_path,
            &r.target_latitude_path,
            &r.target_longitude_path,
        ]) {
            let path = full.split('.').collect::<Vec<_>>();
            let current = observe(base.root(), &path);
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
                existing = true;
            } else if wanted.present() {
                let encoded = match wanted.encoded() {
                    Ok(value) => value,
                    Err(reason) => return Ok(refuse(report, index, reason)),
                };
                generated_bytes = generated_bytes.saturating_add(encoded.len());
                if generated_bytes > Limits::default().max_bytes || insertions.len() >= 4096 {
                    return Ok(refuse(report, index, Refusal::OutputLimit));
                }
                insertions.push((
                    encoded,
                    path.into_iter().map(Segment::Key).collect::<Vec<_>>(),
                ));
                changed = true;
            }
        }
        let effect = if changed {
            Effect::Project
        } else if existing {
            Effect::AlreadyPresent
        } else {
            Effect::Absent
        };
        if present {
            report_bytes = report_bytes
                .saturating_add(prepared.source_pointer.len())
                .saturating_add(prepared.target_pointer.len());
            if report_bytes > Limits::default().max_bytes {
                return Ok(refuse(report, index, Refusal::OutputLimit));
            }
            report.object_occurrences.push(OccurrenceResult {
                rule_index: index,
                source_pointer: prepared.source_pointer.clone(),
                target_pointer: prepared.target_pointer.clone(),
                effect,
            });
        }
        report.rules.push(RuleResult {
            rule: &plan.rules[index],
            effect,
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
