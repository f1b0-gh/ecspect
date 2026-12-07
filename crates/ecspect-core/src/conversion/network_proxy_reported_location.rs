//! Project a reported location on the exact related relay, retaining numeric tokens.
use super::{Refusal, geographic::read_coordinates, object_geographic};
use crate::{
    Error,
    packages::transition::edit::{self, LocatedEdit, Segment},
    raw_document::{RawDocument, RawNode},
    validation::geo::Geo,
};
use serde::Deserialize;
use serde_json::{Value, value::RawValue};
use std::collections::{BTreeMap, BTreeSet};

const SOURCE: &str = "objects.location.attributes.";
const COORDINATES: [&str; 3] = ["coordinates", "lat", "long"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Declaration {
    text: BTreeMap<String, String>,
    anchors: BTreeSet<String>,
}

pub(crate) struct ReportedLocation {
    declaration: Declaration,
    excluded: BTreeSet<String>,
    bounds: Geo,
}

pub(crate) struct LocationProjection {
    pub(crate) candidate: String,
    pub(crate) excluded: Vec<String>,
}

impl ReportedLocation {
    pub(crate) fn compile(declaration: Value, reference: &Value) -> Result<Self, Error> {
        let declaration: Declaration = serde_json::from_value(declaration)?;
        let attachment = &reference["objects"]["network_proxy"]["attributes"]["location"];
        let location = &reference["objects"]["location"];
        let attributes = location["attributes"]
            .as_object()
            .ok_or_else(|| Error::Invalid("Missing pinned location attributes".into()))?;
        object_geographic::check_coordinate_members(attributes)?;
        let release = crate::conversion::OcsfRelease::from_reference(reference)?;
        let site = super::geographic::unprojected_physical_site(release, attributes)?;
        let policy = crate::crosswalk::excluded_shared_ocsf_attributes_for_release(release)?;
        let excluded = policy
            .iter()
            .filter_map(|path| path.strip_prefix(SOURCE))
            .map(str::to_owned)
            .collect::<BTreeSet<_>>();
        let source_members = declaration
            .text
            .keys()
            .map(String::as_str)
            .chain(COORDINATES)
            .chain(["is_on_premises"])
            .chain(site)
            .chain(excluded.iter().map(String::as_str))
            .collect::<BTreeSet<_>>();
        let expected = attributes
            .keys()
            .map(String::as_str)
            .collect::<BTreeSet<_>>();
        let mut anchors: BTreeSet<String> =
            serde_json::from_value(location["constraints"]["at_least_one"].clone())?;
        if let Some(field) = site
            && !anchors.remove(field)
        {
            return Err(Error::Invalid(
                "OCSF physical site is missing from location anchors".into(),
            ));
        }
        let scalar = |name: &str, kind: &str| {
            attributes.get(name).is_some_and(|rule| {
                rule["type"] == kind
                    && matches!(rule.get("is_array"), None | Some(Value::Bool(false)))
            })
        };
        let target_members = declaration
            .text
            .values()
            .map(String::as_str)
            .chain([
                "is_on_premises",
                "location",
                "latitude_decimal",
                "longitude_decimal",
            ])
            .collect::<BTreeSet<_>>();
        if attachment["type"] != "object_t"
            || attachment["object_type"] != "location"
            || !matches!(attachment.get("is_array"), None | Some(Value::Bool(false)))
            || source_members != expected
            || source_members.len()
                != declaration.text.len() + 4 + excluded.len() + usize::from(site.is_some())
            || target_members.len() != declaration.text.len() + 4
            || declaration
                .text
                .keys()
                .any(|name| !scalar(name, "string_t"))
            || !scalar("is_on_premises", "boolean_t")
            || anchors != declaration.anchors
            || anchors.is_empty()
            || anchors
                .iter()
                .any(|name| !declaration.text.contains_key(name))
        {
            return Err(Error::Invalid(
                "Proxy Location differs from the pinned geographic contract".into(),
            ));
        }
        Ok(Self {
            declaration,
            excluded,
            bounds: Geo::new()?,
        })
    }

    pub(crate) fn project(
        &self,
        context: &RawDocument<'_>,
        relay: RawNode<'_>,
        relay_index: usize,
    ) -> Result<LocationProjection, Refusal> {
        let unchanged = |excluded| {
            let candidate = context
                .write_compact()
                .map_err(|_| Refusal::Representation)?;
            Ok(LocationProjection {
                candidate,
                excluded,
            })
        };
        let Some(location) = relay.get("location") else {
            return unchanged(Vec::new());
        };
        super::geographic::require_projectable_location(location)?;
        let related = context
            .root()
            .get("related")
            .and_then(|rows| rows.at(relay_index))
            .and_then(|row| row.get("ecspect"))
            .ok_or(Refusal::Association)?;
        if related
            .get("proxy")
            .and_then(|node| node.get("context"))
            .and_then(RawNode::string)
            != Some("proxy_address")
        {
            return Err(Refusal::Association);
        }
        if !self
            .declaration
            .anchors
            .iter()
            .any(|name| location.get(name).is_some())
        {
            return Err(Refusal::SourceValue);
        }
        let mut excluded = Vec::new();
        let mut fields = BTreeMap::new();
        for (name, value) in location.members().ok_or(Refusal::SourceValue)? {
            if let Some(target) = self.declaration.text.get(name) {
                let text = value.string().ok_or(Refusal::SourceValue)?;
                fields.insert(
                    target.as_str(),
                    serde_json::value::to_raw_value(text).map_err(|_| Refusal::Representation)?,
                );
            } else if name == "is_on_premises" {
                let flag = value.boolean().ok_or(Refusal::SourceValue)?;
                fields.insert(
                    name,
                    serde_json::value::to_raw_value(&flag).map_err(|_| Refusal::Representation)?,
                );
            } else if self.excluded.contains(name) {
                excluded.push(format!("{SOURCE}{name}"));
            } else if !COORDINATES.contains(&name) {
                return Err(Refusal::Representation);
            }
        }
        let axes = read_coordinates(&self.bounds, location).map_err(|_| Refusal::SourceValue)?;
        for (value, target) in object_geographic::desired(axes).iter().zip([
            "location",
            "latitude_decimal",
            "longitude_decimal",
        ]) {
            if value.present() {
                let raw =
                    RawValue::from_string(value.encoded()?).map_err(|_| Refusal::Representation)?;
                fields.insert(target, raw);
            }
        }
        let bytes = serde_json::to_vec(&fields).map_err(|_| Refusal::Representation)?;
        let projected = RawDocument::parse(&bytes).map_err(|_| Refusal::OutputLimit)?;
        if let Some(original) = related.get("proxy_location") {
            if !original.same_value(projected.root()) {
                return Err(Refusal::TargetConflict);
            }
            return unchanged(excluded);
        }
        let path = [
            Segment::Key("related"),
            Segment::Index(relay_index),
            Segment::Key("ecspect"),
            Segment::Key("proxy_location"),
        ];
        let candidate = edit::render_at(
            context.root(),
            &[LocatedEdit {
                value: projected.root(),
                target: &path,
            }],
        )
        .map_err(|_| Refusal::Representation)?
        .ok_or(Refusal::OutputLimit)?;
        Ok(LocationProjection {
            candidate,
            excluded,
        })
    }
}
