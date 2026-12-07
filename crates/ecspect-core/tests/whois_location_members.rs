//! Generic location facts retain their contact owner and source spelling.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{ConversionPlan, FreshRecordPreconditions},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::PathBuf};
struct Outcome<'a> {
    candidate: Option<String>,
    report: ecspect_core::conversion::ProjectionReport<'a>,
}
fn project<'a>(
    plan: &'a ConversionPlan,
    source: &Value,
    context: &Value,
) -> Result<Outcome<'a>, Error> {
    let source = serde_json::to_vec(source)?;
    let context = serde_json::to_vec(context)?;
    let hash = |b: &[u8]| {
        Sha256::digest(b)
            .iter()
            .map(|v| format!("{v:02x}"))
            .collect()
    };
    let result = plan.project_with_evidence(
        &source,
        &context,
        &BTreeMap::new(),
        Some(&FreshRecordPreconditions {
            source_sha256: hash(&source),
            context_sha256: hash(&context),
        }),
    )?;
    Ok(Outcome {
        candidate: result.candidate,
        report: result.report,
    })
}
#[test]
fn registered_location_members_preserve_each_contact_and_refuse_wrong_shapes() -> Result<(), Error>
{
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plan = ConversionPlan::load(
        &Catalogue::load(&root)?,
        "ocsf.osint_inventory_info.whois.osint_inventory",
    )?;
    let source = json!({"class_uid":5021,"activity_id":1,"osint":[{"type_id":2,"value":"same.test","whois":{"domain":"same.test","isp":"WHOIS provider","domain_contacts":[
        {"type_id":1,"name":"same","location":{"country":"FR","lat":48,"long":2,"desc":"Office A","geohash":"u09tv","provider":"location source A","isp":"contact ISP A","is_on_premises":false,"aerial_height":"1234"}},
        {"type_id":1,"name":"same","location":{"country":"FR","desc":"Office B","geohash":"reported spelling","provider":"location source B","isp":"contact ISP B","is_on_premises":true}}
    ]}}]});
    let context = json!({"@timestamp":"2026-11-27T12:00:00Z","event":{"kind":"enrichment","action":"log","dataset":"qualification.whois"}});
    for (activity, kind, action) in [
        (1, "enrichment", "log"),
        (2, "enrichment", "collect"),
        (0, "event", "reported-unknown"),
        (99, "event", "reported-other"),
    ] {
        let mut raw = source.clone();
        raw["activity_id"] = json!(activity);
        let mut ctx = context.clone();
        ctx["event"]["kind"] = json!(kind);
        ctx["event"]["action"] = json!(action);
        if activity == 0 || activity == 99 {
            ctx["ecspect"] = json!({"normalization":{"unmapped":[{"source_field":"activity_id","reason":"unknown_value","source_value":activity.to_string()}]}});
        }
        let result = project(&plan, &raw, &ctx)?;
        let value: Value = serde_json::from_str(result.candidate.as_deref().ok_or_else(|| {
            Error::Invalid(format!("location refused: {:?}", result.report.refusal))
        })?)?;
        let targets = &value["entity"]["target"];
        assert_eq!(
            targets[1]["ecspect"]["domain_contact"]["geo"]["name"], "Office A",
            "generic location description was not normalized"
        );
        assert_eq!(
            targets[2]["ecspect"]["domain_contact"]["geo"]["name"],
            "Office B"
        );
        assert_eq!(targets[0]["ecspect"]["whois"]["isp"], "WHOIS provider");
        for (index, label, hash, on_site) in [
            (1, "A", "u09tv", false),
            (2, "B", "reported spelling", true),
        ] {
            let location = &targets[index]["ecspect"]["location"];
            assert_eq!(location["provider"], format!("location source {label}"));
            assert_eq!(location["isp_name"], format!("contact ISP {label}"));
            assert_eq!(location["geohash"], hash);
            assert_eq!(location["is_on_premises"], on_site);
            assert!(location.get("aerial_height").is_none());
        }
        assert_eq!(value["event"]["action"], action);
        let effects = result
            .report
            .fresh_records
            .as_ref()
            .ok_or_else(|| Error::Invalid("missing fresh effects".into()))?;
        assert!(
            effects
                .unconverted_source_paths
                .iter()
                .any(|p| p.ends_with("/location/aerial_height"))
        );
        for field in ["desc", "geohash", "provider", "isp", "is_on_premises"] {
            assert!(
                !effects
                    .unconverted_source_paths
                    .iter()
                    .any(|p| p.ends_with(&format!("/location/{field}")))
            );
        }
    }
    for bad_location in [
        json!(null),
        json!([]),
        json!({}),
        json!({"country":"FR","provider":7}),
        json!({"country":"FR","geohash":7}),
        json!({"country":"FR","desc":[]}),
        json!({"country":"FR","is_on_premises":"false"}),
        json!({"country":"FR","is_on_premises":null}),
    ] {
        let mut raw = source.clone();
        raw["osint"][0]["whois"]["domain_contacts"][1]["location"] = bad_location;
        assert!(
            project(&plan, &raw, &context)?.candidate.is_none(),
            "malformed last contact must refuse atomically"
        );
    }
    let mut empty = source.clone();
    empty["osint"][0]["whois"]["domain_contacts"][1]["location"] = json!({"country":"FR","desc":"","geohash":"","provider":"","isp":"","is_on_premises":false});
    let result = project(&plan, &empty, &context)?;
    let value: Value = serde_json::from_str(
        result
            .candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid("empty reported text refused".into()))?,
    )?;
    assert_eq!(
        value["entity"]["target"][2]["ecspect"]["location"]["geohash"],
        ""
    );
    assert_eq!(
        value["entity"]["target"][2]["ecspect"]["location"]["is_on_premises"],
        false
    );
    Ok(())
}

#[test]
fn linked_contact_locations_bind_the_selected_release_and_refuse_unprojected_sites()
-> Result<(), Error> {
    use ecspect_core::conversion::{OcsfRelease, Refusal};
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let id = "ocsf.osint_inventory_info.whois.osint_inventory";
    let context = json!({"@timestamp":"2026-11-27T12:00:00Z","event":{"kind":"enrichment","action":"log","dataset":"qualification.whois"}});
    let source = json!({"class_uid":5021,"activity_id":1,"osint":[{"type_id":2,"value":"first.test","whois":{"domain":"first.test","domain_contacts":[
        {"type_id":1,"name":"First","location":{"city":"Paris"}},
        {"type_id":1,"name":"Second","location":{"country":"DE"}}
    ]}}]});
    for release in [OcsfRelease::V1_9_0, OcsfRelease::V1_10_0] {
        let plan = ConversionPlan::load_for_release(&catalogue, id, release)?;
        let result = project(&plan, &source, &context)?;
        let document: Value =
            serde_json::from_str(result.candidate.as_deref().ok_or_else(|| {
                Error::Invalid(format!(
                    "{id} {} refused: {:?}",
                    release.version(),
                    result.report.refusal
                ))
            })?)?;
        let targets = &document["entity"]["target"];
        assert_eq!(
            targets[1]["ecspect"]["domain_contact"]["geo"]["city_name"],
            "Paris"
        );
        assert_eq!(
            targets[2]["ecspect"]["domain_contact"]["geo"]["country_iso_code"],
            "DE"
        );
        if release == OcsfRelease::V1_10_0 {
            for (location, well_formed) in [
                (json!({"physical_site":{"uid":"site-1"}}), true),
                (
                    json!({"city":"Berlin","physical_site":{"name":"Office"}}),
                    true,
                ),
                (json!({"country":"DE","physical_site":{}}), false),
            ] {
                let mut raw = source.clone();
                raw["osint"][0]["whois"]["domain_contacts"][1]["location"] = location.clone();
                let result = project(&plan, &raw, &context)?;
                match (&result.report.refusal, well_formed) {
                    (Some(Refusal::Representation), _) | (Some(Refusal::SourceValue), false) => {}
                    (observed, _) => {
                        return Err(Error::Invalid(format!(
                            "{location} refused as {observed:?}"
                        )));
                    }
                }
                assert!(result.candidate.is_none());
            }
        }
    }
    Ok(())
}
