#![forbid(unsafe_code)]
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::PathBuf};

#[test]
fn origin_cloud_replays_all_profile_class_activities() -> Result<(), Error> {
    let catalogue = Catalogue::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))?;
    let cases: Vec<Value> =
        serde_json::from_slice(include_bytes!("fixtures/cloud-origin-contexts.json"))?;
    assert_eq!(cases.len(), 114);
    let mut groups = BTreeMap::<&str, Vec<&Value>>::new();
    for case in &cases {
        let id = case["id"]
            .as_str()
            .ok_or_else(|| Error::Invalid("Cloud context fixture omitted registry ID".into()))?;
        groups.entry(id).or_default().push(case);
    }
    assert_eq!(groups.len(), 25);
    let groups: Vec<_> = groups.into_iter().collect();
    let mut activities = 0_usize;
    for chunk in groups.chunks(4) {
        let ids = chunk.iter().map(|(id, _)| *id).collect::<Vec<_>>();
        let plans = ConversionPlan::load_many(&catalogue, &ids)?;
        for (plan, (id, fixtures)) in plans.iter().zip(chunk) {
            for case in fixtures {
                let context = serde_json::to_vec(&case["context"])?;
                let source = serde_json::to_vec(&json!({
                    "class_uid":case["class_uid"],"activity_id":case["activity"],
                    "metadata":{"profiles":["cloud"]},
                    "cloud":{"provider":"AWS","region":"example-region","zone":"example-zone",
                        "project_uid":"prior-project","org":{"name":"observed-org"}}
                }))?;
                let projected = plan.project(&source, &context)?;
                let candidate = projected.candidate.as_deref().ok_or_else(|| {
                    Error::Invalid(format!(
                        "Cloud context {} activity {} refused: {:?}",
                        id, case["activity"], projected.report
                    ))
                })?;
                let normalized: Value = serde_json::from_str(candidate)?;
                assert_eq!(
                    normalized["cloud"],
                    json!({"provider":"AWS","region":"example-region","availability_zone":"example-zone",
                           "project":{"id":"prior-project"}})
                );
                let report = projected
                    .report
                    .cloud_origin
                    .ok_or_else(|| Error::Invalid("Missing Cloud origin report".into()))?;
                assert_eq!(report.unconverted_source_paths, ["cloud.org"]);
                assert_eq!(projected.original, source);
                let replay = plan.project(&source, candidate.as_bytes())?;
                assert_eq!(replay.candidate.as_deref(), Some(candidate));
                activities += 1;
            }
            eprintln!("{id}: {} activity routes passed", fixtures.len());
        }
    }
    assert_eq!(activities, 114);
    Ok(())
}
