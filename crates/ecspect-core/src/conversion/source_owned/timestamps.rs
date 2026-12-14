//! Reuse paired timestamp admission; never synthesize a missing source representation.
use super::{Construction, Error, Refusal, charge, insert_member, invalid, name, path, reserve};
use crate::{
    conversion::{RecordTimestamp, anchored_records::RecordPair, record_groups::timestamps},
    raw_document::RawNode,
    validation::ValidationPlan,
};
use serde_json::{Map, Value};
use std::collections::BTreeSet;

pub(super) struct Prepared {
    pair: RecordTimestamp,
    values: timestamps::Prepared,
}
pub(super) fn compile(
    pairs: Vec<RecordTimestamp>,
    owner: &str,
    target: &str,
    reference: &Value,
    native: &ValidationPlan,
    sources: &mut BTreeSet<String>,
    targets: &mut BTreeSet<String>,
) -> Result<Vec<Prepared>, Error> {
    if pairs.len() > 8 {
        return Err(invalid("source-owned timestamp pair limit exceeded"));
    }
    let mut prepared = Vec::new();
    for pair in pairs {
        for field in pair.sources() {
            if !name(field) || !sources.insert(field.to_owned()) {
                return Err(invalid(
                    "invalid or overlapping source-owned timestamp source",
                ));
            }
        }
        for (index, field) in pair.targets().iter().enumerate() {
            if !path(field)
                || !reserve(targets, field)
                || !native.occurrence_scalar(&format!("{target}.{field}"), index == 1)
            {
                return Err(invalid(
                    "source-owned timestamp target domain or ownership differs",
                ));
            }
        }
        let values = timestamps::Prepared::compile(&pair, reference, owner)?;
        prepared.push(Prepared { pair, values });
    }
    Ok(prepared)
}
impl Prepared {
    pub(super) fn project(
        &self,
        source: RawNode<'_>,
        sp: &str,
        tp: &str,
        work: &mut Construction<'_>,
        output: &mut Map<String, Value>,
    ) -> Result<(), Refusal> {
        // The shared validator bounds text to 64 bytes before allocating output.
        // Charge representation and provenance before keeping their owned copies.
        for ((source_field, target_field), value) in self
            .pair
            .sources()
            .into_iter()
            .zip(self.pair.targets())
            .zip(self.values.values(&self.pair, source)?)
        {
            if let Some(value) = value {
                charge(
                    &mut work.budget,
                    value.as_str().map_or(20, str::len).saturating_mul(6)
                        + sp.len()
                        + tp.len()
                        + source_field.len()
                        + target_field.len() * 2
                        + 128,
                )?;
                insert_member(output, target_field, value)?;
                work.fields.push(RecordPair {
                    source: format!("{sp}/{source_field}"),
                    target: format!("{tp}/{}", target_field.replace('.', "/")),
                });
            }
        }
        Ok(())
    }
}
