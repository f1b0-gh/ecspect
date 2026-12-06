//! Preserve geographic facts exactly on their reporting peer, using the OCSF scope policy.
use super::super::{geographic::read_coordinates, object_geographic};
use super::{
    BTreeMap, BTreeSet, Error, RawNode, Refusal, ValidationPlan, Value, invalid, reported_details,
};
use crate::validation::{LinkedRecordValue, geo::Geo};
use serde_json::value::{RawValue, to_raw_value};

const TEXT: [(&str, &str); 9] = [
    ("city", "location.city"),
    ("continent", "location.continent"),
    ("country", "location.country"),
    ("desc", "location.desc"),
    ("geohash", "location.geohash"),
    ("isp", "location.isp"),
    ("postal_code", "location.postal_code"),
    ("provider", "location.provider"),
    ("region", "location.region"),
];
const ANCHORS: [&str; 4] = ["city", "country", "postal_code", "region"];
const AXES: [(&str, &str, Option<&str>); 3] = [
    ("coordinates", "location.coordinates", None),
    ("lat", "location.lat", Some("location.latitude_decimal")),
    ("long", "location.long", Some("location.longitude_decimal")),
];
const POINT: &str = "location.point";

pub(super) fn placements() -> impl Iterator<Item = (&'static str, &'static str)> {
    [
        ("location", "location"),
        ("location.is_on_premises", "location.is_on_premises"),
    ]
    .into_iter()
    .chain(TEXT.map(|(_, path)| (path, path)))
    .chain(AXES.into_iter().flat_map(|(_, path, partial)| {
        [(path, POINT)]
            .into_iter()
            .chain(partial.map(|target| (path, target)))
    }))
}

pub(super) struct Plan {
    bounds: Geo,
    excluded: BTreeSet<String>,
}

impl Plan {
    pub(super) fn compile(reference: &Value) -> Result<Self, Error> {
        let objects = &reference["objects"];
        let attachment = &objects["network_endpoint"]["attributes"]["location"];
        let location = &objects["location"];
        let attrs = location["attributes"]
            .as_object()
            .ok_or_else(|| invalid("reported peer location definition missing"))?;
        object_geographic::check_coordinate_members(attrs)?;
        let excluded: BTreeSet<String> = crate::crosswalk::excluded_shared_ocsf_attributes()?
            .into_iter()
            .filter_map(|path| {
                path.strip_prefix("objects.location.attributes.")
                    .map(str::to_owned)
            })
            .collect();
        let expected = TEXT
            .map(|(member, _)| member)
            .into_iter()
            .chain(AXES.map(|(member, _, _)| member))
            .chain(["is_on_premises"])
            .chain(excluded.iter().map(String::as_str))
            .collect::<BTreeSet<_>>();
        let scalar = |name, kind| {
            attrs.get(name).is_some_and(|rule| {
                rule["type"] == kind
                    && matches!(rule.get("is_array"), None | Some(Value::Bool(false)))
            })
        };
        if attachment["type"] != "object_t"
            || attachment["object_type"] != "location"
            || !matches!(attachment.get("is_array"), None | Some(Value::Bool(false)))
            || attrs.keys().map(String::as_str).collect::<BTreeSet<_>>() != expected
            || !TEXT.iter().all(|(name, _)| scalar(*name, "string_t"))
            || !scalar("is_on_premises", "boolean_t")
            || location["constraints"]["at_least_one"] != serde_json::json!(ANCHORS)
        {
            return Err(invalid("reported peer location source domain differs"));
        }
        Ok(Self {
            bounds: Geo::new()?,
            excluded,
        })
    }

    pub(super) fn collect(
        &self,
        source: RawNode<'_>,
        pairs: &mut Vec<(&'static str, &'static str)>,
        unconverted: &mut Vec<String>,
    ) -> Result<Box<RawValue>, Refusal> {
        if !ANCHORS.iter().any(|name| source.get(name).is_some()) {
            return Err(Refusal::SourceValue);
        }
        let mut fields = BTreeMap::new();
        pairs.push(("location", "location"));
        for (field, node) in source.members().ok_or(Refusal::SourceValue)? {
            if let Some(&(_, path)) = TEXT.iter().find(|(name, _)| *name == field) {
                let value = reported_details::text(node)?;
                fields.insert(
                    field,
                    to_raw_value(&value).map_err(|_| Refusal::Representation)?,
                );
                pairs.push((path, path));
            } else if field == "is_on_premises" {
                let value = node.boolean().ok_or(Refusal::SourceValue)?;
                fields.insert(
                    field,
                    to_raw_value(&value).map_err(|_| Refusal::Representation)?,
                );
                pairs.push(("location.is_on_premises", "location.is_on_premises"));
            } else if self.excluded.contains(field) {
                unconverted.push(format!("location/{field}"));
            } else if !AXES.iter().any(|(axis, _, _)| *axis == field) {
                return Err(Refusal::SourceValue);
            }
        }
        let coordinates =
            read_coordinates(&self.bounds, source).map_err(|_| Refusal::SourceValue)?;
        for (value, target) in object_geographic::desired(coordinates).iter().zip([
            "point",
            "latitude_decimal",
            "longitude_decimal",
        ]) {
            if value.present() {
                let raw =
                    RawValue::from_string(value.encoded()?).map_err(|_| Refusal::Representation)?;
                fields.insert(target, raw);
            }
        }
        for (name, path, partial) in AXES {
            if source.get(name).is_some() {
                let target = if fields.contains_key("point") {
                    POINT
                } else {
                    partial.ok_or(Refusal::Representation)?
                };
                pairs.push((path, target));
            }
        }
        to_raw_value(&fields).map_err(|_| Refusal::Representation)
    }
}

pub(super) fn validate_native(
    native: &ValidationPlan,
    selectors: &[(&str, Option<&str>)],
    prefix: &str,
) -> Result<(), Error> {
    let check = |path: &str, kind| {
        native.linked_record_value(
            super::POOL,
            &format!("{}.{prefix}{path}", reported_details::OWNER),
            selectors,
            kind,
        )
    };
    if !TEXT
        .iter()
        .all(|(_, path)| check(path, LinkedRecordValue::Text))
        || !check(POINT, LinkedRecordValue::GeoPoint)
        || !check("location.is_on_premises", LinkedRecordValue::Boolean)
        || !check("location.latitude_decimal", LinkedRecordValue::Text)
        || !check("location.longitude_decimal", LinkedRecordValue::Text)
    {
        return Err(invalid(
            "reported peer location needs typed native authority",
        ));
    }
    Ok(())
}
