//! Exact coordinate codecs scoped to one linked record's scalar location.
use super::*;
use crate::{
    conversion::{
        geographic::GeographicSourcePlan,
        object_geographic::{self, Desired},
        source_presence,
    },
    raw_document::RawNode,
};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AnchoredLinkedGeographic {
    pub source_coordinates: String,
    pub source_latitude: String,
    pub source_longitude: String,
    pub target_point: String,
    pub target_latitude: String,
    pub target_longitude: String,
}
impl AnchoredLinkedGeographic {
    pub(crate) fn sources(&self) -> [&str; 3] {
        [
            &self.source_coordinates,
            &self.source_latitude,
            &self.source_longitude,
        ]
    }
    pub(crate) fn targets(&self) -> [&str; 3] {
        [
            &self.target_point,
            &self.target_latitude,
            &self.target_longitude,
        ]
    }
    fn owner(&self) -> Result<&str, Error> {
        self.source_coordinates
            .strip_suffix(".coordinates")
            .filter(|s| name(s))
            .ok_or_else(|| invalid("linked geography requires a direct scalar location owner"))
    }
    pub(super) fn check(&self) -> Result<(), Error> {
        let owner = self.owner()?;
        if self.source_latitude != format!("{owner}.lat")
            || self.source_longitude != format!("{owner}.long")
            || self.targets().iter().any(|s| !path(s))
        {
            return Err(invalid(
                "linked geographic axes must have the same source location owner",
            ));
        }
        Ok(())
    }
}

pub(super) struct Prepared {
    owner: String,
    reader: GeographicSourcePlan,
    presence: source_presence::Plan,
}
impl Prepared {
    pub(super) fn compile(
        rule: &AnchoredLinkedGeographic,
        record: &AnchoredLinkedRecord,
        source: &str,
        reference: &Value,
        class: &str,
    ) -> Result<Self, Error> {
        rule.check()?;
        let owner = rule.owner()?;
        let attr = fields::attribute(reference, &record.source_record, owner)?;
        if !scalar_source(attr, "object_t") || attr["object_type"] != "location" {
            return Err(invalid(
                "linked geography requires declared scalar location source",
            ));
        }
        let location = format!("{source}.{owner}");
        let path = location.split('.').collect::<Vec<_>>();
        object_geographic::check_fields("location", &path, reference, class)?;
        fields::require_members(
            &record.members().collect::<Vec<_>>(),
            &reference["objects"]["location"],
            &format!("{owner}."),
            fields::PresenceCoverage::ProjectAll,
        )?;
        Ok(Self {
            owner: owner.into(),
            reader: GeographicSourcePlan::new(SourceObjectSelector::from_reference(
                reference, class, &path,
            )?)?,
            presence: source_presence::Plan::compile_with_record_domains(reference, "location")?,
        })
    }
    pub(super) fn build<'a>(
        &self,
        rule: &'a AnchoredLinkedGeographic,
        record: RawNode<'_>,
        pointers: (&str, &str),
        output: (&mut BTreeMap<&'a str, String>, &mut Vec<RecordPair>),
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        let Some(source) = fields::lookup(record, &self.owner)? else {
            return Ok(());
        };
        self.presence
            .validate(source)
            .map_err(|_| Refusal::SourceValue)?;
        let wanted =
            object_geographic::desired(self.reader.read(source).map_err(|_| Refusal::SourceValue)?);
        let (leaves, pairs) = output;
        for (desired, target) in wanted.iter().zip(rule.targets()) {
            let bytes = match desired {
                Desired::Absent => continue,
                Desired::Point {
                    longitude,
                    latitude,
                } => longitude
                    .number_token()
                    .ok_or(Refusal::SourceValue)?
                    .len()
                    .saturating_add(latitude.number_token().ok_or(Refusal::SourceValue)?.len())
                    .saturating_add(3),
                Desired::AxisText(axis) => axis
                    .number_token()
                    .ok_or(Refusal::SourceValue)?
                    .len()
                    .saturating_add(2),
            };
            charge(
                budget,
                target.len().saturating_add(bytes).saturating_add(48),
            )?;
            leaves.insert(target, desired.encoded()?);
        }
        for (index, (source_path, leaf)) in rule
            .sources()
            .into_iter()
            .zip(["coordinates", "lat", "long"])
            .enumerate()
        {
            if source.get(leaf).is_some() {
                let target = if wanted[0].present() {
                    &rule.target_point
                } else {
                    rule.targets()[index]
                };
                construction::add_pair(source_path, target, pointers, pairs, budget)?;
            }
        }
        Ok(())
    }
}

/// Compare managed geographic leaves by exact value while retaining the original
/// native representation. Geohashes and altitude-bearing points are not inferred.
pub(super) fn equivalent(
    record: &AnchoredLinkedRecord,
    path: &str,
    wanted: RawNode<'_>,
    current: RawNode<'_>,
) -> Option<bool> {
    let rule = record
        .geographics
        .iter()
        .find(|rule| rule.targets().contains(&path))?;
    Some(if path == rule.target_point {
        wanted
            .items()
            .filter(|items| items.len() == 2)
            .is_some_and(|mut items| {
                items
                    .next()
                    .zip(items.next())
                    .is_some_and(|(longitude, latitude)| {
                        Desired::Point {
                            longitude,
                            latitude,
                        }
                        .matches(current)
                    })
            })
    } else {
        wanted.string().is_some_and(|text| {
            RawDocument::parse(text.as_bytes())
                .is_ok_and(|document| Desired::AxisText(document.root()).matches(current))
        })
    })
}
