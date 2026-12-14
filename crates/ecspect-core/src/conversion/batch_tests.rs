//! Real pinned-source admission tests; no production input is invented by a batch.
use super::*;
use serde_json::{Value, json};
use std::{
    env, fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};
static NEXT: AtomicUsize = AtomicUsize::new(0);
const TARGETS: [&str; 4] = ["size_a", "size_b", "size_c", "size_d"];
struct Fixture(PathBuf);
fn nickel(value: &Value) -> Result<String, Error> {
    Ok(match value {
        Value::Object(map) => format!(
            "{{{}}}",
            map.iter()
                .map(|(k, v)| Ok(format!("{}={}", serde_json::to_string(k)?, nickel(v)?)))
                .collect::<Result<Vec<_>, Error>>()?
                .join(",")
        ),
        Value::Array(values) => format!(
            "[{}]",
            values
                .iter()
                .map(nickel)
                .collect::<Result<Vec<_>, _>>()?
                .join(",")
        ),
        _ => serde_json::to_string(value)?,
    })
}
impl Fixture {
    fn new() -> Result<Self, Error> {
        let parent =
            env::var_os("ECSPECT_TEST_RUN").ok_or_else(|| invalid("owned test run required"))?;
        let root = PathBuf::from(parent).join(format!(
            "conversion-batch-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        for area in [
            "catalogue",
            "correspondences/native",
            "reference/ocsf",
            "reference/ecs",
        ] {
            fs::create_dir_all(root.join(area))?;
        }
        let maintained = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        fs::copy(
            maintained.join("reference/ocsf/1.9.0.ncl"),
            root.join("reference/ocsf/1.9.0.ncl"),
        )?;
        fs::copy(
            maintained.join("crates/ecspect-core/reference/ecs/9.5.0.ncl"),
            root.join("reference/ecs/9.5.0.ncl"),
        )?;
        let f = Self(root);
        f.write("catalogue/manifest.ncl",&json!({"format_version":1,"ecs_version":"9.5.0","entries":[{"id":"objects/size","kind":"extension_object","module":"object.ncl"},{"id":"records/raw","kind":"record","module":"raw.ncl"},{"id":"events/http","kind":"event","module":"http.ncl"}]}))?;
        f.write("catalogue/object.ncl",&json!({"name":"original","instantiated_as":"original","roles":["target"],"fields":TARGETS.iter().map(|s|json!({"path":format!("event.ecspect.original.{s}"),"type":"long"})).collect::<Vec<_>>()}))?;
        let fields: serde_json::Map<_, _> = TARGETS
            .iter()
            .map(|s| {
                (
                    format!("event.ecspect.original.{s}"),
                    json!({"cardinality":"scalar","minimum":0}),
                )
            })
            .collect();
        f.write(
            "catalogue/raw.ncl",
            &json!({"record":"unclassified","schema":{"format_version":1,"fields":fields}}),
        )?;
        f.write("catalogue/http.ncl",&json!({"class":"http","domain":"network","compatible_event_category":["web"],"activities":[{"name":"request"}],"schema":{"format_version":1,"fields":fields}}))?;
        f.write("correspondences/native/manifest.ncl",&json!({"format_version":1,"entries":(0..4).map(|i|json!({"id":format!("binding.{i}"),"file":format!("binding_{i}.ncl")})).collect::<Vec<_>>()}))?;
        for i in 0..4 {
            f.write_spec(i, &f.spec(i))?;
        }
        Ok(f)
    }
    fn write(&self, path: &str, value: &Value) -> Result<(), Error> {
        fs::write(self.0.join(path), nickel(value)?)?;
        Ok(())
    }
    fn write_spec(&self, index: usize, value: &Value) -> Result<(), Error> {
        self.write(
            &format!("correspondences/native/binding_{index}.ncl"),
            value,
        )
    }
    fn spec(&self, index: usize) -> Value {
        json!({"format_version":1,"id":format!("binding.{index}"),"source":{"version":"1.9.0","nickel_sha256":SOURCE_SHA,"class":"base_event","class_uid":0},"routes":[{"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}],"rules":[{"operation":"identity_byte_count","source_field":"raw_data_size","target_path":format!("event.ecspect.original.{}",TARGETS[index]),"target_object":"objects/size","meaning":format!("Independent explicit byte count projection {index}")}]})
    }
    fn catalogue(&self) -> Result<Catalogue, Error> {
        Catalogue::load(&self.0)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn batch_conversion_keeps_independent_plans_and_exact_projection_reports() -> Result<(), Error> {
    let f = Fixture::new()?;
    let cat = f.catalogue()?;
    let plans =
        ConversionPlan::load_many(&cat, &["binding.0", "binding.1", "binding.2", "binding.3"])?;
    assert_eq!(plans.len(), 4);
    let ctx = br#"{"event":{"action":"explicit"}}"#;
    for (i, plan) in plans.iter().enumerate() {
        let separate = ConversionPlan::load(&cat, &format!("binding.{i}"))?;
        assert_eq!(json!(plan.identity()), json!(separate.identity()));
        assert_eq!(json!(plan.routes()), json!(separate.routes()));
        assert_eq!(json!(plan.rules()), json!(separate.rules()));
        assert_eq!(plan.source_descriptions(), separate.source_descriptions());
        for raw in [
            br#"{"class_uid":0,"activity_id":99,"raw_data_size":7}"#.as_slice(),
            br#"{"class_uid":0,"activity_id":99,"raw_data_size":-1}"#,
            br#"{"class_uid":0,"activity_id":99}"#,
        ] {
            let together = plan.project(raw, ctx)?;
            let alone = separate.project(raw, ctx)?;
            assert_eq!(together.candidate, alone.candidate);
            assert_eq!(json!(together.report), json!(alone.report));
        }
        let result = plan.project(
            br#"{"class_uid":0,"activity_id":99,"raw_data_size":7}"#,
            ctx,
        )?;
        let expected = json!({"event":{"action":"explicit","ecspect":{"original":{TARGETS[i]:7}}}});
        assert_eq!(
            serde_json::from_str::<Value>(
                result
                    .candidate
                    .as_deref()
                    .ok_or_else(|| invalid(format!("projection refused: {:?}", result.report)))?
            )?,
            expected
        );
        assert!(
            plan.project(
                br#"{"class_uid":0,"activity_id":99,"raw_data_size":-1}"#,
                ctx
            )?
            .candidate
            .is_none()
        );
    }
    let first = plans[0].plans[0]
        .sources()
        .find(|s| s.id == "objects/size")
        .ok_or_else(|| invalid("missing owner"))?;
    let second = plans[1].plans[0]
        .sources()
        .find(|s| s.id == "objects/size")
        .ok_or_else(|| invalid("missing owner"))?;
    assert!(
        std::ptr::eq(first, second),
        "batch reloaded identical object provenance"
    );
    Ok(())
}

#[test]
fn batch_conversion_refuses_bounds_duplicates_unknown_and_identity_substitution()
-> Result<(), Error> {
    let f = Fixture::new()?;
    let cat = f.catalogue()?;
    for ids in [
        vec![],
        vec!["binding.0"; 5],
        vec!["binding.0", "binding.0"],
        vec!["absent"],
        vec![""],
    ] {
        assert!(ConversionPlan::load_many(&cat, &ids).is_err());
    }
    // Distinct IDs must hit the batch bound before looking up the fifth ID.
    let over_limit = ConversionPlan::load_many(
        &cat,
        &[
            "binding.0",
            "binding.1",
            "binding.2",
            "binding.3",
            "binding.4",
        ],
    )
    .err()
    .ok_or_else(|| invalid("oversized distinct batch admitted"))?;
    assert!(
        over_limit
            .to_string()
            .contains("between 1 and 4 unique conversion registry IDs required"),
        "{over_limit}"
    );
    let mut spec = f.spec(1);
    spec["id"] = json!("substituted");
    f.write_spec(1, &spec)?;
    assert!(ConversionPlan::load_many(&cat, &["binding.0", "binding.1"]).is_err());
    Ok(())
}

#[test]
fn batch_conversion_preserves_first_target_refusal_before_later_source_refusal() -> Result<(), Error>
{
    let f = Fixture::new()?;
    f.write("catalogue/raw.ncl",&json!({"record":"unclassified","schema":{"format_version":1,"fields":{"event.action":{"cardinality":"scalar"}}}}))?;
    let mut later = f.spec(1);
    later["source"]["class_uid"] = json!(999);
    f.write_spec(1, &later)?;
    let cat = f.catalogue()?;
    let error = ConversionPlan::load_many(&cat, &["binding.0", "binding.1"])
        .err()
        .ok_or_else(|| invalid("bad batch admitted"))?;
    assert!(
        error.to_string().contains("every route must validate"),
        "{error}"
    );
    assert_eq!(
        error.to_string(),
        ConversionPlan::load(&cat, "binding.0")
            .err()
            .ok_or_else(|| invalid("bad first admitted"))?
            .to_string()
    );
    Ok(())
}

#[test]
fn batch_conversion_refuses_late_source_failure_and_reloads_on_new_call() -> Result<(), Error> {
    let f = Fixture::new()?;
    let cat = f.catalogue()?;
    let mut bad = f.spec(1);
    bad["source"]["class_uid"] = json!(999);
    f.write_spec(1, &bad)?;
    let error = ConversionPlan::load_many(&cat, &["binding.0", "binding.1"])
        .err()
        .ok_or_else(|| invalid("bad later binding admitted"))?;
    assert!(error.to_string().contains("class UID differs"), "{error}");
    f.write_spec(1, &f.spec(1))?;
    assert_eq!(
        ConversionPlan::load_many(&cat, &["binding.0", "binding.1"])?.len(),
        2
    );
    f.write("catalogue/raw.ncl",&json!({"record":"unclassified","schema":{"format_version":1,"fields":{"event.action":{"cardinality":"scalar"}}}}))?;
    assert!(ConversionPlan::load_many(&cat, &["binding.0", "binding.1"]).is_err());
    Ok(())
}

#[test]
fn batch_conversion_source_epoch_refuses_same_mtime_changes_between_bindings() -> Result<(), Error>
{
    for path in [
        "catalogue/raw.ncl",
        "correspondences/native/manifest.ncl",
        "correspondences/native/binding_1.ncl",
        "reference/ocsf/1.9.0.ncl",
        "reference/ecs/9.5.0.ncl",
    ] {
        let f = Fixture::new()?;
        let cat = f.catalogue()?;
        let before = snapshot::capture(&f.0)?;
        let mut preparation = Preparation::new(&cat, &before, OcsfRelease::V1_9_0);
        let bytes = nickel(&f.spec(0))?;
        preparation.compile(bytes.as_bytes(), decode_spec(bytes.as_bytes())?)?;
        let path = f.0.join(path);
        let stamp = path.metadata()?.modified()?;
        let mut bytes = fs::read(&path)?;
        bytes.extend_from_slice(b"\n# changed content\n");
        fs::write(&path, bytes)?;
        fs::File::options()
            .write(true)
            .open(&path)?
            .set_times(fs::FileTimes::new().set_modified(stamp))?;
        assert_eq!(path.metadata()?.modified()?, stamp);
        let bytes = nickel(&f.spec(1))?;
        let error = preparation
            .compile(bytes.as_bytes(), decode_spec(bytes.as_bytes())?)
            .err()
            .ok_or_else(|| invalid("source epoch drift admitted"))?;
        assert!(
            error
                .to_string()
                .contains("changed during conversion preparation"),
            "{error}"
        );
    }
    Ok(())
}

#[test]
fn batch_conversion_renews_selection_preparation_before_exceeding_64_routes() -> Result<(), Error> {
    let f = Fixture::new()?;
    for i in 0..2 {
        let mut spec = f.spec(i);
        spec["source"]["class"] = json!("http_activity");
        spec["source"]["class_uid"] = json!(4002);
        let mut routes:Vec<_>=(1..=40).map(|id|json!({"source_activities":[id],"target":{"kind":"event","definition":"events/http","activity":"request","profiles":[]}})).collect();
        for id in [0, 99] {
            routes.push(json!({"source_activities":[id],"target":{"kind":"record","definition":"records/raw"}}));
        }
        spec["routes"] = json!(routes);
        f.write_spec(i, &spec)?;
    }
    let plans = ConversionPlan::load_many(&f.catalogue()?, &["binding.0", "binding.1"])?;
    assert_eq!((plans[0].routes().len(), plans[1].routes().len()), (42, 42));
    let first = plans[0].plans[0]
        .sources()
        .find(|s| s.id == "objects/size")
        .ok_or_else(|| invalid("missing owner"))?;
    let second = plans[1].plans[0]
        .sources()
        .find(|s| s.id == "objects/size")
        .ok_or_else(|| invalid("missing owner"))?;
    assert!(
        !std::ptr::eq(first, second),
        "route budget did not renew preparation"
    );
    Ok(())
}

#[path = "maintained_batch_tests.rs"]
mod maintained;

mod dual_release;
