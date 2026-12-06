use super::{native::Links, standalone_objects};
use crate::{
    Error,
    catalogue::Catalogue,
    conversion::OcsfRelease,
    raw_document::RawDocument,
    snapshot,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::Path};

#[test]
fn physical_site_registry_and_record_preserve_one_site_and_its_zone() -> Result<(), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let inputs = snapshot::capture(&root)?;
    for (release, expected) in [(OcsfRelease::V1_10_0, 12), (OcsfRelease::V1_9_0, 0)] {
        let source = release.load(&root)?;
        let mut links = Links {
            rows: Vec::new(),
            groups: Vec::new(),
            selected_modules: BTreeSet::new(),
        };
        standalone_objects::append(&catalogue, &source, &inputs, 0, &mut links, release)?;
        let rows: Vec<_> = links
            .rows
            .iter()
            .filter(|row| row["group"] == "native:ocsf.object.physical_site")
            .collect();
        assert_eq!(rows.len(), expected);
        assert!(
            rows.iter().all(|row| row["path_verified"] == true
                && row["semantic_equivalence"] == "not_certified")
        );
        if expected > 0 {
            let group = links
                .groups
                .iter()
                .find(|row| row["id"] == "native:ocsf.object.physical_site")
                .ok_or_else(|| Error::Invalid("Missing physical site registry entry".into()))?;
            assert_eq!(group["declaration"]["event_routes"], json!([]));
        }
    }
    let plan = ValidationPlan::compile(
        &catalogue,
        &Selection::Record {
            definition: "records/physical_site".into(),
        },
    )?;
    let mut pointers = Vec::new();
    for (site, zone, armed) in [("east", "public", false), ("west", "secure", true)] {
        let value = json!({"ecspect":{"target":{"physical_site":{"name":site,"uid":"site","uid_numeric":9223372036854775807_i64,"building":"HQ","floor":"B2","site_zone":{"name":zone,"uid":"zone","uid_numeric":7,"type":"Source caption","type_id":99,"is_armed":armed}}}}});
        let bytes = serde_json::to_vec(&value)?;
        assert!(plan.validate_raw(&bytes)?.structure_valid());
        let doc = RawDocument::parse(&bytes)?;
        let round_trip: Value = serde_json::from_str(&doc.write_compact()?)?;
        assert_eq!(round_trip, value);
        let owner = &round_trip["ecspect"]["target"]["physical_site"];
        pointers.push((
            owner["name"].clone(),
            owner["site_zone"]["name"].clone(),
            owner["site_zone"]["is_armed"].clone(),
        ));
        for (member, bad) in [
            ("type_id", json!(7)),
            ("is_armed", json!("false")),
            ("uid_numeric", json!(7.5)),
        ] {
            let mut broken = value.clone();
            broken["ecspect"]["target"]["physical_site"]["site_zone"][member] = bad;
            assert!(
                !plan
                    .validate_raw(&serde_json::to_vec(&broken)?)?
                    .structure_valid()
            );
        }
        let mut orphan = value.clone();
        orphan["ecspect"]["target"]["physical_site"]["site_zone"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("Missing nested zone".into()))?
            .remove("uid");
        assert!(
            !plan
                .validate_raw(&serde_json::to_vec(&orphan)?)?
                .structure_valid()
        );
    }
    assert!(pointers.contains(&(json!("east"), json!("public"), json!(false))));
    assert!(!pointers.contains(&(json!("east"), json!("secure"), json!(true))));
    Ok(())
}
