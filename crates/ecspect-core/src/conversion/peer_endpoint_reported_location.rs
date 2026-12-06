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
        let release = crate::conversion::OcsfRelease::from_reference(reference)?;
        let site = crate::conversion::geographic::unprojected_physical_site(release, attrs)?;
        let excluded: BTreeSet<String> =
            crate::crosswalk::excluded_shared_ocsf_attributes_for_release(release)?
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
            .chain(site)
            .chain(excluded.iter().map(String::as_str))
            .collect::<BTreeSet<_>>();
        let scalar = |name, kind| {
            attrs.get(name).is_some_and(|rule| {
                rule["type"] == kind
                    && matches!(rule.get("is_array"), None | Some(Value::Bool(false)))
            })
        };
        let anchors: &[&str] = if site.is_some() {
            &["city", "country", "physical_site", "postal_code", "region"]
        } else {
            &ANCHORS
        };
        if attachment["type"] != "object_t"
            || attachment["object_type"] != "location"
            || !matches!(attachment.get("is_array"), None | Some(Value::Bool(false)))
            || attrs.keys().map(String::as_str).collect::<BTreeSet<_>>() != expected
            || !TEXT.iter().all(|(name, _)| scalar(*name, "string_t"))
            || !scalar("is_on_premises", "boolean_t")
            || location["constraints"]["at_least_one"] != serde_json::json!(anchors)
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
        crate::conversion::geographic::require_projectable_location(source)?;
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

#[cfg(test)]
mod release_tests {
    use super::*;
    use crate::{
        conversion::{
            OcsfRelease, SourceObjectSelector,
            network_proxy_reported_context_attachments::ReportedAttachments,
        },
        raw_document::RawDocument,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn both_releases_project_known_location_and_refuse_present_physical_site() -> Result<(), Error>
    {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let declarations = crate::evaluate(
            &root.join("correspondences/native/reported-proxy-configuration.ncl"),
            None,
        )?;
        let context = json!({"related":[{"ecspect":{"proxy":{"context":"proxy_address"}}}]});
        for release in [OcsfRelease::V1_9_0, OcsfRelease::V1_10_0] {
            let reference = release.load(&root)?;
            let peer = Plan::compile(&reference)?;
            let proxy =
                ReportedAttachments::compile(declarations["attachments"].clone(), &reference)?;
            let peer_path = SourceObjectSelector::from_reference(
                &reference,
                "network_activity",
                &["src_endpoint", "location"],
            )?;
            let proxy_path =
                SourceObjectSelector::from_reference(&reference, "network_activity", &["proxy"])?;
            let version = release.version();
            for (supported, location) in [
                (
                    true,
                    r#"{"country":"FR","coordinates":[2,48.000000000000001]}"#,
                ),
                (
                    false,
                    r#"{"country":"FR","physical_site":{"uid":"building-3","floor":"3"}}"#,
                ),
                (false, r#"{"country":"FR","physical_site":{}}"#),
                (false, r#"{"physical_site":{"uid":"building-3"}}"#),
                (false, r#"{"country":"FR","physical_site":null}"#),
            ] {
                let profiles = if !supported && release == OcsfRelease::V1_10_0 {
                    r#", "profiles":["physical_site"]"#
                } else {
                    ""
                };
                let input = format!(
                    r#"{{"class_uid":4001,"category_uid":4,"activity_id":1,"type_uid":400101,"time":1716811200000,"severity_id":1,"metadata":{{"version":"{version}","product":{{"name":"ECSpect qualification"}}{profiles}}},"src_endpoint":{{"ip":"192.0.2.1","location":{location}}},"proxy":{{"ip":"198.51.100.1","location":{location}}}}}"#
                );
                let event = RawDocument::parse(input.as_bytes())?;
                let peers = peer_path.select(&event)?;
                let relays = proxy_path.select(&event)?;
                let location = peers
                    .occurrences
                    .first()
                    .ok_or_else(|| invalid("missing peer location"))?
                    .value;
                let relay = relays
                    .occurrences
                    .first()
                    .ok_or_else(|| invalid("missing reported relay"))?
                    .value;
                let mut fields = Vec::new();
                let mut exclusions = Vec::new();
                let peer_result = peer.collect(location, &mut fields, &mut exclusions);
                let proxy_result = proxy.project(context.clone(), 0, &[relay]);
                if supported {
                    let projected = peer_result.map_err(|why| invalid(format!("{why:?}")))?;
                    assert!(projected.get().contains("48.000000000000001"));
                    let projected = proxy_result.map_err(|why| invalid(format!("{why:?}")))?;
                    assert!(projected.candidate.contains("48.000000000000001"));
                    assert!(projected.excluded.is_empty());
                } else {
                    assert!(matches!(peer_result, Err(Refusal::Representation)));
                    assert!(matches!(proxy_result, Err(Refusal::Representation)));
                    assert!(fields.is_empty());
                }
                assert!(exclusions.is_empty());
            }
        }
        Ok(())
    }
}
