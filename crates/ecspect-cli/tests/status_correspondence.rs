use ecspect_core::{site_export, snapshot};
use serde_json::{Value, json};
use std::{env, fs, path::PathBuf, process::Command};

type Error = Box<dyn std::error::Error>;
static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
const LABEL: &str = "event.ecspect.result.status_label";
const CODE: &str = "event.ecspect.result.unmapped_status_code";
const NATIVE: &str = "event.ecspect.result.status";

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

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
impl Fixture {
    fn write(&self, path: &str, value: &Value) -> Result<(), Error> {
        fs::write(self.0.join(path), nickel(value)?)?;
        Ok(())
    }

    fn new() -> Result<Self, Error> {
        let parent = env::var_os("ECSPECT_TEST_RUN").ok_or("test run required")?;
        let f = Self(PathBuf::from(parent).join(format!(
            "status-audit-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        )));
        fs::create_dir(&f.0)?;
        for name in [
            "catalogue/observables",
            "correspondences/native",
            "crates/ecspect-core/reference",
            "reference/ocsf",
            "reference/ecs",
        ] {
            fs::create_dir_all(f.0.join(name))?;
        }
        let maintained = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        for path in [
            "reference/ocsf/1.9.0.ncl",
            "reference/ecs/9.5.0.ncl",
            "crates/ecspect-core/reference/ocsf-scope.ncl",
        ] {
            let input = if path == "reference/ecs/9.5.0.ncl" {
                maintained.join("crates/ecspect-core/reference/ecs/9.5.0.ncl")
            } else {
                maintained.join(path)
            };
            fs::copy(input, f.0.join(path))?;
        }
        let entries = json!([
            {"id":"events/auth","kind":"event","module":"auth.ncl"},
            {"id":"records/raw","kind":"record","module":"raw.ncl"},
            {"id":"objects/result","kind":"extension_object","module":"result.ncl"}
        ]);
        f.write(
            "catalogue/manifest.ncl",
            &json!({"format_version":1,"ecs_version":"9.5.0","entries":entries}),
        )?;
        let fields = json!({"event.outcome":{"cardinality":"scalar","allowed_values":["success","failure","unknown"]},
            LABEL:{"cardinality":"scalar"}, CODE:{"cardinality":"scalar","allowed_values":[0,99]},
            NATIVE:{"cardinality":"scalar","allowed_values":["success","failure"]}});
        f.write(
            "catalogue/auth.ncl",
            &json!({"class":"authentication","domain":"identity",
            "compatible_event_category":["authentication"],"activities":[{"name":"logon"}],
            "schema":{"format_version":1,"fields":fields}}),
        )?;
        f.write(
            "catalogue/raw.ncl",
            &json!({"record":"unclassified","schema":{"format_version":1,"fields":fields}}),
        )?;
        f.write(
            "catalogue/result.ncl",
            &json!({"name":"result","instantiated_as":"result","roles":["target"],
            "fields":[{"path":LABEL,"type":"keyword"},{"path":CODE,"type":"long"},
            {"path":NATIVE,"type":"keyword","allowed_values":["success","failure"]}]}),
        )?;
        f.write("catalogue/observables/main.ncl", &json!({"observables":{}}))?;
        f.write("correspondences/catalogue_manifest.ncl", &json!({"entries":[
            {"yaml":"auth","entry":"auth.ncl"},{"yaml":"raw","entry":"raw.ncl"},{"yaml":"result","entry":"result.ncl"}]}))?;
        f.write(
            "correspondences/metadata.ncl",
            &json!({"ocsf_version":"1.9.0"}),
        )?;
        for name in ["fields", "classes"] {
            f.write(&format!("correspondences/{name}.ncl"), &json!([]))?;
        }
        for name in ["groups", "audits"] {
            f.write(&format!("correspondences/{name}.ncl"), &json!({}))?;
        }
        f.write(
            "correspondences/observables.ncl",
            &json!({"ocsf_to_ecspect":[],"ecspect_to_ocsf":[]}),
        )?;
        let pin = snapshot::capture(&f.0)?;
        let source_pin = pin
            .files
            .get("reference/ocsf/1.9.0.ncl")
            .ok_or("source pin missing")?;
        let mut registry = Vec::new();
        for (name, target, required) in [("ecs", "event.outcome", true), ("native", NATIVE, false)]
        {
            let id = format!("ocsf.authentication.{name}_status");
            let file = format!("{name}.ncl");
            let mut rule = json!({"operation":"paired_enumeration","source_field":"status_id","source_label_field":"status",
                "target_path":target,"target_label_path":LABEL,"target_unmapped_path":CODE,"target_object":"objects/result",
                "known_values":[{"source_id":1,"target_value":"success"},{"source_id":2,"target_value":"failure"}],
                "meaning":"Synthetic export fixture: reported outcome; no semantic certification."});
            if required {
                rule["require_other_label"] = json!(true);
                rule["target_validation"] = json!("supplied_context");
            }
            f.write(&format!("correspondences/native/{file}"), &json!({"format_version":1,"id":id,
                "source":{"version":"1.9.0","class":"authentication","class_uid":3002,"nickel_sha256":source_pin},
                "routes":[{"source_activities":[1,2,3,4,5,6,7],"target":{"kind":"event","definition":"events/auth","activity":"logon","profiles":[]}},
                    {"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}],"rules":[rule]}))?;
            registry.push(json!({"id":id,"file":file}));
        }
        f.write(
            "correspondences/native/manifest.ncl",
            &json!({"format_version":1,"entries":registry}),
        )?;
        Ok(f)
    }
}

#[test]
fn ecs_authority_survives_audit_csv_and_site_without_false_extension_ownership() -> Result<(), Error>
{
    let f = Fixture::new()?;
    let audit = f.0.join("audit");
    let result = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .arg("crosswalk-audit")
        .arg(&f.0)
        .arg(&audit)
        .output()?;
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let rows: Vec<Value> = serde_json::from_slice(&fs::read(audit.join("fields.json"))?)?;
    assert_eq!(rows.len(), 6);
    let primary = rows
        .iter()
        .find(|r| r["target"] == "event.outcome")
        .ok_or("ECS target missing")?;
    assert_eq!(
        primary["nickel_definitions"],
        json!([]),
        "ECS belongs to its reference, not the auxiliary extension owner"
    );
    let authority = &primary["target_context"]["ecs_reference"];
    let inputs = snapshot::capture(&f.0)?;
    assert_eq!(authority["reference"], "reference/ecs/9.5.0.ncl");
    assert_eq!(
        authority["reference_sha256"],
        json!(inputs.files["reference/ecs/9.5.0.ncl"])
    );
    assert_eq!(authority["version"], "9.5.0");
    assert_eq!(
        authority["source_sha256"],
        "bc671f69376d43cf82fce42396ee6b5eb0237830022d2dd78584e7a9940066e4"
    );
    assert_eq!(authority["field"], "event.outcome");
    assert_eq!(authority["type"], "keyword");
    assert_eq!(authority["many"], false);
    assert_eq!(
        authority["allowed_values"],
        json!(["failure", "success", "unknown"])
    );
    assert_eq!(
        primary["target_context"]["pair"]["require_other_label"],
        true
    );
    for row in rows
        .iter()
        .filter(|r| r["group"] == "native:ocsf.authentication.ecs_status")
    {
        assert_eq!(
            row["target_context"]["pair"]["target_validation"],
            "supplied_context"
        );
    }
    for row in rows.iter().filter(|r| r["target"] != "event.outcome") {
        assert_eq!(row["nickel_definitions"], json!(["result.ncl"]));
        assert!(row["target_context"].get("ecs_reference").is_none());
        if row["group"] == "native:ocsf.authentication.native_status" {
            assert!(
                row["target_context"]["pair"]
                    .get("target_validation")
                    .is_none()
            );
            assert!(
                row["target_context"]["pair"]
                    .get("require_other_label")
                    .is_none()
            );
        }
    }
    for row in &rows {
        assert!(row["target_context"].get("source_requirements").is_none());
        if row["target"] == LABEL {
            assert_eq!(
                row["target_context"]["source_predicate"]["missing_id"],
                "label_only"
            );
        }
    }
    let reverse: Vec<Value> =
        serde_json::from_slice(&fs::read(audit.join("nickel_inventory.json"))?)?;
    let inverse = reverse
        .iter()
        .find(|r| r["nickel_field"] == "event.outcome")
        .ok_or("ECS inverse missing")?;
    assert_eq!(inverse["definitions"], json!([]));
    assert_eq!(inverse["mapping_rows"], json!([primary["id"]]));
    let csv = fs::read_to_string(audit.join("field-correspondences.csv"))?;
    assert!(csv.contains("reference/ecs/9.5.0.ncl"));
    assert!(csv.contains("\"\"ecs_reference\"\""));
    assert_eq!(csv.matches("supplied_context").count(), 3);
    let output = f.0.join("site");
    let receipt = site_export::export(&f.0, &audit, &output)?;
    let summary: Value = serde_json::from_slice(&fs::read(audit.join("summary.json"))?)?;
    let scoped = &receipt["summary"];
    assert!(
        scoped["excluded_attributes"]
            .as_u64()
            .is_some_and(|n| n > 0)
    );
    for key in [
        "excluded_attributes",
        "in_scope_attributes",
        "linked_attributes",
        "unlinked_attributes",
    ] {
        assert_eq!(summary[key], scoped[key]);
    }
    assert!(
        !output
            .join("knowledge/classes/drone_flights_activity.md")
            .exists()
    );
    let location = fs::read_to_string(output.join("knowledge/objects/location.md"))?;
    assert!(location.contains("| city |"));
    assert!(!location.contains("aerial&#95;height"));
    let inventory_path = audit.join("source_inventory.json");
    let original_inventory = fs::read(&inventory_path)?;
    let mut inventory: Vec<Value> = serde_json::from_slice(&original_inventory)?;
    let excluded = inventory
        .iter_mut()
        .find(|item| item["canonical"] == "objects.location.attributes.aerial_height")
        .ok_or("missing excluded OCSF field in audit")?;
    excluded["exclusion_reason"] = Value::Null;
    let refused = f.0.join("wrong-exclusion");
    fs::write(&inventory_path, serde_json::to_vec(&inventory)?)?;
    let result = site_export::export(&f.0, &audit, &refused);
    fs::write(&inventory_path, original_inventory)?;
    assert!(
        matches!(result, Err(ecspect_core::Error::Invalid(reason)) if reason.contains("pinned OCSF policy"))
    );
    assert!(!refused.exists());
    let targets = fs::read_to_string(output.join("knowledge/targets.md"))?;
    assert!(targets.contains("ECS 9.5.0"));
    assert!(targets.contains("reference/ecs/9.5.0.ncl"));
    // A source-bound audit is local evidence, but altered authority must still
    // be refused before publishing a site that names the wrong definition.
    let index = primary["id"].as_u64().ok_or("missing row ID")? as usize;
    for (key, value) in [
        ("reference", json!("reference/elsewhere.ncl")),
        ("reference_sha256", json!("stale")),
        ("source_sha256", json!("different upstream source")),
        ("version", json!("unreviewed")),
        ("field", json!("event.action")),
        ("type", json!("long")),
        ("many", json!(true)),
        ("allowed_values", json!(["partial"])),
    ] {
        let mut changed = rows.clone();
        changed[index]["target_context"]["ecs_reference"][key] = value;
        fs::write(audit.join("fields.json"), serde_json::to_vec(&changed)?)?;
        let bad = f.0.join("bad-site");
        assert!(
            site_export::export(&f.0, &audit, &bad).is_err(),
            "altered {key} accepted"
        );
        assert!(!bad.exists());
    }
    for replacement in [Value::Null, json!({})] {
        let mut changed = rows.clone();
        changed[index]["target_context"]["ecs_reference"] = replacement;
        fs::write(audit.join("fields.json"), serde_json::to_vec(&changed)?)?;
        let bad = f.0.join("bad-site");
        assert!(site_export::export(&f.0, &audit, &bad).is_err());
        assert!(!bad.exists());
    }
    let mut changed = rows.clone();
    changed[index]["nickel_definitions"] = json!(["result.ncl"]);
    fs::write(audit.join("fields.json"), serde_json::to_vec(&changed)?)?;
    assert!(site_export::export(&f.0, &audit, &f.0.join("wrong-owner")).is_err());
    assert!(!f.0.join("wrong-owner").exists());
    let auxiliary = rows
        .iter()
        .position(|row| row["target"] == LABEL)
        .ok_or("missing auxiliary")?;
    let mut changed = rows.clone();
    changed[auxiliary]["target_context"]["ecs_reference"] = authority.clone();
    fs::write(audit.join("fields.json"), serde_json::to_vec(&changed)?)?;
    assert!(site_export::export(&f.0, &audit, &f.0.join("wrong-authority")).is_err());
    assert!(!f.0.join("wrong-authority").exists());
    Ok(())
}

// Append to ecspect-cli/tests/status_correspondence.rs.
#[test]
fn required_source_id_is_visible_in_audit_and_csv_without_promising_label_only() -> Result<(), Error>
{
    let f = Fixture::new()?;
    let mut spec = ecspect_core::evaluate(&f.0.join("correspondences/native/native.ncl"), None)?;
    spec["id"] = json!("ocsf.incident_finding.status");
    spec["source"]["class"] = json!("incident_finding");
    spec["source"]["class_uid"] = json!(2005);
    spec["routes"] = json!([
        {"source_activities":[1,2,3],"target":{"kind":"event","definition":"events/auth","activity":"create","profiles":[]}},
        {"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}]);
    spec["rules"][0]["require_other_label"] = json!(true);
    spec["rules"][0]["meaning"] =
        json!("Synthetic incident lifecycle export; required source status ID.");
    let values = ["new", "in_progress", "on_hold", "resolved", "closed"];
    spec["rules"][0]["known_values"] = json!(
        values
            .iter()
            .enumerate()
            .map(|(index, value)| json!({"source_id":index+1,"target_value":value}))
            .collect::<Vec<_>>()
    );
    f.write("correspondences/native/native.ncl", &spec)?;
    f.write(
        "correspondences/native/manifest.ncl",
        &json!({"format_version":1,"entries":[
        {"id":"ocsf.incident_finding.status","file":"native.ncl"}]}),
    )?;
    let mut record = ecspect_core::evaluate(&f.0.join("catalogue/raw.ncl"), None)?;
    record["schema"]["fields"][NATIVE]["allowed_values"] = json!(values);
    f.write("catalogue/raw.ncl", &record)?;
    f.write("catalogue/auth.ncl", &json!({"class":"finding","domain":"findings",
        "compatible_event_category":["threat"],"activities":[{"name":"create"}],"schema":record["schema"]}))?;
    let mut object = ecspect_core::evaluate(&f.0.join("catalogue/result.ncl"), None)?;
    let field = object["fields"]
        .as_array_mut()
        .ok_or("owner fields")?
        .iter_mut()
        .find(|field| field["path"] == NATIVE)
        .ok_or("status field")?;
    field["allowed_values"] = json!(values);
    f.write("catalogue/result.ncl", &object)?;
    let audit = f.0.join("audit");
    let result = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .arg("crosswalk-audit")
        .arg(&f.0)
        .arg(&audit)
        .output()?;
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let rows: Vec<Value> = serde_json::from_slice(&fs::read(audit.join("fields.json"))?)?;
    assert_eq!(rows.len(), 3);
    for row in &rows {
        assert_eq!(
            row["target_context"]["source_requirements"],
            json!({"status_id":"required"})
        );
    }
    let label = rows
        .iter()
        .find(|row| row["target"] == LABEL)
        .ok_or("label branch")?;
    assert_eq!(
        label["target_context"]["source_predicate"]["missing_id"],
        "refused"
    );
    let csv = fs::read_to_string(audit.join("field-correspondences.csv"))?;
    assert_eq!(csv.matches("source_requirements").count(), 3);
    assert!(!csv.contains("label_only"));
    site_export::export(&f.0, &audit, &f.0.join("site"))?;
    Ok(())
}

// Append to ecspect-cli/tests/status_correspondence.rs in the isolated probe.
#[test]
fn remediation_exports_both_known_branches_without_certifying_preserved_context()
-> Result<(), Error> {
    let f = Fixture::new()?;
    let detail = "event.ecspect.result.remediation_detail";
    let values = ["does_not_exist", "partial", "unsupported", "error"];
    let mut spec = ecspect_core::evaluate(&f.0.join("correspondences/native/ecs.ncl"), None)?;
    spec["id"] = json!("ocsf.remediation_activity.status");
    spec["source"]["class"] = json!("remediation_activity");
    spec["source"]["class_uid"] = json!(7001);
    spec["routes"][0]["source_activities"] = json!([1, 2, 3, 4, 5, 6]);
    spec["rules"][0]["native_detail"] = json!({"target_path":detail,"known_values":[
        {"source_id":3,"target_value":"does_not_exist"},
        {"source_id":4,"target_value":"partial"},
        {"source_id":5,"target_value":"unsupported"},
        {"source_id":6,"target_value":"error"}]});
    spec["rules"][0]["meaning"] =
        json!("Synthetic remediation export: ECS outcomes and distinct native detail.");
    f.write("correspondences/native/remediation.ncl", &spec)?;
    let mut registry =
        ecspect_core::evaluate(&f.0.join("correspondences/native/manifest.ncl"), None)?;
    registry["entries"]
        .as_array_mut()
        .ok_or("registry entries")?
        .push(json!({"id":"ocsf.remediation_activity.status","file":"remediation.ncl"}));
    f.write("correspondences/native/manifest.ncl", &registry)?;
    for file in ["catalogue/auth.ncl", "catalogue/raw.ncl"] {
        let mut record = ecspect_core::evaluate(&f.0.join(file), None)?;
        record["schema"]["fields"][detail] =
            json!({"cardinality":"scalar","allowed_values":values});
        f.write(file, &record)?;
    }
    let mut owner = ecspect_core::evaluate(&f.0.join("catalogue/result.ncl"), None)?;
    owner["fields"]
        .as_array_mut()
        .ok_or("owner fields")?
        .push(json!({"path":detail,"type":"keyword","allowed_values":values}));
    f.write("catalogue/result.ncl", &owner)?;
    let audit = f.0.join("audit");
    let result = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .arg("crosswalk-audit")
        .arg(&f.0)
        .arg(&audit)
        .output()?;
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let rows: Vec<Value> = serde_json::from_slice(&fs::read(audit.join("fields.json"))?)?;
    assert_eq!(rows.len(), 10);
    let current: Vec<_> = rows
        .iter()
        .filter(|r| r["group"] == "native:ocsf.remediation_activity.status")
        .collect();
    assert_eq!(current.len(), 4);
    let primary = current
        .iter()
        .find(|r| r["target"] == "event.outcome")
        .ok_or("main branch")?;
    assert_eq!(
        primary["target_context"]["source_predicate"],
        json!({"field":"status_id","in":[1,2],"otherwise":"preserve_context"})
    );
    assert_eq!(primary["nickel_definitions"], json!([]));
    assert_eq!(
        primary["target_context"]["ecs_reference"]["field"],
        "event.outcome"
    );
    let secondary = current
        .iter()
        .find(|r| r["target"] == detail)
        .ok_or("native detail branch")?;
    assert_eq!(
        secondary["target_context"]["source_predicate"],
        json!({"field":"status_id","in":[3,4,5,6]})
    );
    assert_eq!(secondary["nickel_definitions"], json!(["result.ncl"]));
    assert!(secondary["target_context"].get("ecs_reference").is_none());
    for row in current {
        assert_eq!(
            row["target_context"]["pair"]["native_detail"],
            spec["rules"][0]["native_detail"]
        );
        assert_eq!(row["semantic_equivalence"], "not_certified");
    }
    for row in rows
        .iter()
        .filter(|r| r["group"] != "native:ocsf.remediation_activity.status")
    {
        assert!(row["target_context"]["pair"].get("native_detail").is_none());
        assert!(
            row["target_context"]["source_predicate"]
                .get("otherwise")
                .is_none()
        );
    }
    let csv = fs::read_to_string(audit.join("field-correspondences.csv"))?;
    assert_eq!(
        csv.matches("native:ocsf.remediation_activity.status")
            .count(),
        4
    );
    assert!(csv.contains("preserve_context"));
    site_export::export(&f.0, &audit, &f.0.join("site"))?;
    Ok(())
}

#[test]
fn temporal_aliases_units_and_refusal_domains_survive_csv_and_site() -> Result<(), Error> {
    let f = Fixture::new()?;
    let duration = "event.ecspect.result.duration_ns";
    let fields = json!({"@timestamp":{"cardinality":"scalar"},duration:{"cardinality":"scalar"}});
    f.write(
        "catalogue/auth.ncl",
        &json!({"class":"authentication","domain":"identity",
        "compatible_event_category":["authentication"],"activities":[{"name":"logon"}],
        "schema":{"format_version":1,"fields":fields}}),
    )?;
    f.write(
        "catalogue/raw.ncl",
        &json!({"record":"unclassified","schema":{"format_version":1,"fields":fields}}),
    )?;
    f.write(
        "catalogue/result.ncl",
        &json!({"name":"result","instantiated_as":"result",
        "roles":["target"],"fields":[{"path":duration,"type":"long"}]}),
    )?;
    let pin = snapshot::capture(&f.0)?;
    let source_pin = pin
        .files
        .get("reference/ocsf/1.9.0.ncl")
        .ok_or("source pin missing")?;
    f.write(
        "correspondences/native/manifest.ncl",
        &json!({"format_version":1,
        "entries":[{"id":"ocsf.authentication.temporal.fixture","file":"temporal.ncl"}]}),
    )?;
    f.write("correspondences/native/temporal.ncl", &json!({"format_version":1,
        "id":"ocsf.authentication.temporal.fixture",
        "source":{"version":"1.9.0","class":"authentication","class_uid":3002,"nickel_sha256":source_pin},
        "routes":[{"source_activities":[1,2,3,4,5,6,7],"target":{"kind":"event","definition":"events/auth","activity":"logon","profiles":[]}},
            {"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}],
        "rules":[{"operation":"paired_timestamp_millis","source_field":"time","source_datetime_field":"time_dt",
            "target_path":"@timestamp","meaning":"Synthetic export fixture; not semantic certification."},
            {"operation":"duration_millis_to_nanos","source_field":"duration","target_path":duration,
            "target_object":"objects/result","meaning":"Synthetic aggregation duration in a native field with an explicit nanosecond unit."}]}))?;
    let audit = f.0.join("audit");
    let output = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .arg("crosswalk-audit")
        .arg(&f.0)
        .arg(&audit)
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let rows: Vec<Value> = serde_json::from_slice(&fs::read(audit.join("fields.json"))?)?;
    assert_eq!(rows.len(), 3);
    for source in ["class:authentication.time", "class:authentication.time_dt"] {
        let row = rows
            .iter()
            .find(|r| r["source"] == source)
            .ok_or("temporal source missing")?;
        assert_eq!(row["target"], "@timestamp");
        assert_eq!(row["target_type"], "date");
        assert_eq!(row["nickel_definitions"], json!([]));
        assert_eq!(
            row["target_context"]["ecs_reference"]["field"],
            "@timestamp"
        );
        let predicate = &row["target_context"]["source_predicate"];
        assert_eq!(predicate["epoch_field"], "time");
        assert_eq!(predicate["datetime_field"], "time_dt");
        assert_eq!(predicate["epoch_required"], true);
        assert_eq!(predicate["pair"], "exact_same_instant");
        assert_eq!(predicate["nonzero_submillisecond"], "refused");
        assert_eq!(predicate["unknown_offset"], "refused");
        assert_eq!(predicate["utc_year_range"], json!([1, 9999]));
        assert_eq!(predicate["text_max_bytes"], 64);
        assert_eq!(row["semantic_equivalence"], "not_certified");
    }
    let row = rows
        .iter()
        .find(|r| r["target"] == duration)
        .ok_or("duration missing")?;
    assert_eq!(row["nickel_definitions"], json!(["result.ncl"]));
    assert!(row["target_context"].get("ecs_reference").is_none());
    assert_eq!(
        row["target_context"]["source_predicate"]["source_unit"],
        "milliseconds"
    );
    assert_eq!(
        row["target_context"]["source_predicate"]["target_unit"],
        "nanoseconds"
    );
    assert_eq!(
        row["target_context"]["source_predicate"]["maximum"],
        9_223_372_036_854_i64
    );
    let csv = fs::read_to_string(audit.join("field-correspondences.csv"))?;
    assert_eq!(csv.matches("exact_same_instant").count(), 2);
    assert!(csv.contains("duration_millis_to_nanos"));
    let site = f.0.join("site");
    site_export::export(&f.0, &audit, &site)?;
    let targets = fs::read_to_string(site.join("knowledge/targets.md"))?;
    assert!(targets.contains("@timestamp") && targets.contains("ECS 9.5.0"));
    Ok(())
}

#[test]
fn aggregate_condition_survives_real_csv_without_inventing_a_count_mapping() -> Result<(), Error> {
    let f = Fixture::new()?;
    let fields =
        json!({"event.start":{"cardinality":"scalar"},"event.duration":{"cardinality":"scalar"}});
    f.write("catalogue/auth.ncl", &json!({"class":"authentication","domain":"identity","compatible_event_category":["authentication"],"activities":[{"name":"logon"}],"schema":{"format_version":1,"fields":fields}}))?;
    f.write(
        "catalogue/raw.ncl",
        &json!({"record":"unclassified","schema":{"format_version":1,"fields":fields}}),
    )?;
    let pin = snapshot::capture(&f.0)?;
    let source_pin = pin
        .files
        .get("reference/ocsf/1.9.0.ncl")
        .ok_or("source pin missing")?;
    f.write("correspondences/native/manifest.ncl",&json!({"format_version":1,"entries":[{"id":"ocsf.authentication.aggregate.fixture","file":"aggregate.ncl"}]}))?;
    f.write("correspondences/native/aggregate.ncl",&json!({"format_version":1,"id":"ocsf.authentication.aggregate.fixture",
        "source":{"version":"1.9.0","class":"authentication","class_uid":3002,"nickel_sha256":source_pin},
        "routes":[{"source_activities":[1,2,3,4,5,6,7],"target":{"kind":"event","definition":"events/auth","activity":"logon","profiles":[]}},
            {"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}],
        "rules":[{"operation":"paired_timestamp_millis","source_field":"start_time","source_datetime_field":"start_time_dt","target_path":"event.start","source_condition":"aggregate","meaning":"Synthetic aggregate boundary; no complete semantic certification."},
            {"operation":"duration_millis_to_nanos","source_field":"duration","target_path":"event.duration","source_condition":"aggregate","meaning":"Synthetic aggregate duration; no complete semantic certification."}]}))?;
    let audit = f.0.join("audit");
    let output = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .arg("crosswalk-audit")
        .arg(&f.0)
        .arg(&audit)
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let rows: Vec<Value> = serde_json::from_slice(&fs::read(audit.join("fields.json"))?)?;
    assert_eq!(rows.len(), 3);
    for row in &rows {
        assert_eq!(
            row["target_context"]["source_predicate"]["source_condition"],
            json!({
            "kind":"aggregate","field":"count","type":"integer","minimum":2,"upper_bound":"none",
            "when":"any_rule_source_leaf_present","missing":"refused","invalid":"refused","no_rule_source_leaf":"preserve_absence",
            "primary_time":{
                "epoch_field":"time","datetime_field":"time_dt","epoch_required":true,
                "epoch_unit":"milliseconds","text_format":"rfc3339_explicit_offset","pair":"exact_same_instant",
                "start_epoch_field":"start_time","start_datetime_field":"start_time_dt","start_required":false,
                "relation":"same_instant_when_start_present","missing_epoch":"refused","conflict":"refused",
                "null":"refused","nonzero_submillisecond":"refused","unknown_offset":"refused","leap_second":"refused",
                "utc_year_range":[1,9999],"text_max_bytes":64,"target_projection":"none",
                "managed_end_relation":"not_before_primary_time",
                "managed_duration_relation":"elapsed_from_primary_time_when_managed_end_present",
                "missing_start":"not_materialized"
            }})
        );
        assert_eq!(row["nickel_definitions"], json!([]));
        assert_eq!(row["semantic_equivalence"], "not_certified");
        assert_ne!(row["source"], "class:authentication.count");
        assert_ne!(row["source"], "class:authentication.time");
        assert_ne!(row["source"], "class:authentication.time_dt");
    }
    let csv = fs::read_to_string(audit.join("field-correspondences.csv"))?;
    assert_eq!(csv.matches("source_condition").count(), 3);
    assert_eq!(csv.matches("any_rule_source_leaf_present").count(), 3);
    assert_eq!(csv.matches("same_instant_when_start_present").count(), 3);
    assert_eq!(csv.matches(r#"""primary_time"":"#).count(), 3);
    let site = f.0.join("site");
    site_export::export(&f.0, &audit, &site)?;
    let targets = fs::read_to_string(site.join("knowledge/targets.md"))?;
    assert!(
        targets.contains("event.start")
            && targets.contains("event.duration")
            && targets.contains("ECS 9.5.0")
    );
    Ok(())
}

#[test]
fn timezone_exports_bounds_meaning_and_ecs_authority_to_csv_and_site() -> Result<(), Error> {
    let f = Fixture::new()?;
    let mut spec = ecspect_core::evaluate(&f.0.join("correspondences/native/ecs.ncl"), None)?;
    spec["id"] = json!("ocsf.authentication.timezone.fixture");
    spec["rules"] = json!([{
        "operation":"timezone_offset_minutes", "source_field":"timezone_offset",
        "target_path":"event.timezone",
        "meaning":"Reported offset in minutes; no geographical zone inferred."
    }]);
    f.write("correspondences/native/timezone.ncl", &spec)?;
    f.write(
        "correspondences/native/manifest.ncl",
        &json!({"format_version":1,
        "entries":[{"id":"ocsf.authentication.timezone.fixture","file":"timezone.ncl"}]}),
    )?;
    for file in ["catalogue/auth.ncl", "catalogue/raw.ncl"] {
        let mut schema = ecspect_core::evaluate(&f.0.join(file), None)?;
        schema["schema"]["fields"]["event.timezone"] = json!({"cardinality":"scalar"});
        f.write(file, &schema)?;
    }
    let audit = f.0.join("audit");
    let output = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .arg("crosswalk-audit")
        .arg(&f.0)
        .arg(&audit)
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let rows: Vec<Value> = serde_json::from_slice(&fs::read(audit.join("fields.json"))?)?;
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert_eq!(row["source"], "class:authentication.timezone_offset");
    assert_eq!(row["target"], "event.timezone");
    assert_eq!(row["target_type"], "keyword");
    assert_eq!(row["nickel_definitions"], json!([]));
    assert_eq!(row["semantic_equivalence"], "not_certified");
    let context = &row["target_context"];
    assert_eq!(context["operation"], "timezone_offset_minutes");
    assert_eq!(context["meaning"], spec["rules"][0]["meaning"]);
    assert!(
        context["source_description"]
            .as_str()
            .is_some_and(|s| s.contains("minutes"))
    );
    assert_eq!(
        context["source_predicate"],
        json!({
            "field":"timezone_offset", "type":"integer", "source_unit":"minutes",
            "minimum":-1080,"maximum":1080,"target_encoding":"signed_hh_mm",
            "missing":"absent_unless_required","required":false,"null":"refused",
            "zero":"+00:00","geographical_zone_inferred":false,"target_equivalence":"exact_text"
        })
    );
    let authority = &context["ecs_reference"];
    assert_eq!(authority["field"], "event.timezone");
    assert_eq!(authority["reference"], "reference/ecs/9.5.0.ncl");
    assert_eq!(
        authority["reference_sha256"],
        json!(snapshot::capture(&f.0)?.files["reference/ecs/9.5.0.ncl"])
    );
    assert_eq!(authority["type"], "keyword");
    assert_eq!(authority["many"], false);
    let csv = fs::read_to_string(audit.join("field-correspondences.csv"))?;
    for literal in [
        "event.timezone",
        "timezone_offset_minutes",
        "signed_hh_mm",
        "-1080",
        "geographical_zone_inferred",
        "exact_text",
    ] {
        assert!(csv.contains(literal), "missing CSV predicate {literal}");
    }
    let site = f.0.join("site");
    site_export::export(&f.0, &audit, &site)?;
    let targets = fs::read_to_string(site.join("knowledge/targets.md"))?;
    assert!(targets.contains("event.timezone") && targets.contains("ECS 9.5.0"));
    Ok(())
}

// A batched worker must yield the same independently checked receipts as singles,
// and never print a successful prefix when a later declaration is invalid.
#[test]
fn batch_worker_preserves_receipts_and_first_refusal_without_partial_publication()
-> Result<(), Error> {
    let f = Fixture::new()?;
    let manifest = ecspect_core::evaluate(&f.0.join("correspondences/native/manifest.ncl"), None)?;
    let entries = manifest["entries"].as_array().ok_or("fixture entries")?;
    let ids: Vec<_> = entries
        .iter()
        .map(|entry| entry["id"].as_str().ok_or("fixture ID"))
        .collect::<Result<_, _>>()?;
    let invoke = |operation: &str, ids: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_ecspect"))
            .arg(operation)
            .arg(&f.0)
            .args(ids)
            .output()
    };
    let batch = invoke("crosswalk-native-prepare-batch", &ids)?;
    assert!(
        batch.status.success(),
        "batch worker unavailable: {}",
        String::from_utf8_lossy(&batch.stderr)
    );
    let values: Vec<Value> = serde_json::from_slice(&batch.stdout)?;
    assert_eq!(values.len(), 2);
    for (id, value) in ids.iter().zip(&values) {
        let single = invoke("crosswalk-native-prepare", &[*id])?;
        assert!(
            single.status.success(),
            "{}",
            String::from_utf8_lossy(&single.stderr)
        );
        assert_eq!(*value, serde_json::from_slice::<Value>(&single.stdout)?);
        assert_eq!(value["identity"]["id"], *id);
        assert_eq!(value["identity"]["source"]["class"], "authentication");
        assert_eq!(value["routes"].as_array().ok_or("routes")?.len(), 2);
    }
    // Earlier target failure has priority over an undecodable later declaration.
    let first_path = format!(
        "correspondences/native/{}",
        entries[0]["file"].as_str().ok_or("file")?
    );
    let second_path = format!(
        "correspondences/native/{}",
        entries[1]["file"].as_str().ok_or("file")?
    );
    let mut first = ecspect_core::evaluate(&f.0.join(&first_path), None)?;
    first["routes"][0]["target"]["definition"] = json!("events/missing");
    f.write(&first_path, &first)?;
    fs::write(f.0.join(&second_path), "this is not a Nickel declaration")?;
    let single = invoke("crosswalk-native-prepare", &[ids[0]])?;
    let batch = invoke("crosswalk-native-prepare-batch", &ids)?;
    assert!(!single.status.success() && !batch.status.success());
    assert!(single.stdout.is_empty() && batch.stdout.is_empty());
    assert_eq!(
        batch.stderr, single.stderr,
        "later parse must not hide earlier target refusal"
    );
    let audit = f.0.join("refused-audit");
    let result = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .arg("crosswalk-audit")
        .arg(&f.0)
        .arg(&audit)
        .output()?;
    assert!(!result.status.success() && result.stdout.is_empty());
    assert!(
        result.stderr.starts_with(&single.stderr),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(!audit.join("summary.json").exists());
    assert!(!audit.join("field-correspondences.csv").exists());
    Ok(())
}

// Actual subprocesses, with a transparent recording launcher, prove chunking
// without substituting compilation or deriving expected row order from the code.
#[cfg(unix)]
#[test]
fn audit_batches_five_bindings_as_four_then_one_and_keeps_row_order() -> Result<(), Error> {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new()?;
    let mut spec = ecspect_core::evaluate(&f.0.join("correspondences/native/ecs.ncl"), None)?;
    let mut entries = Vec::new();
    for i in 0..5 {
        let id = format!("fixture.batch.{i}");
        let file = format!("batch_{i}.ncl");
        spec["id"] = json!(id);
        f.write(&format!("correspondences/native/{file}"), &spec)?;
        entries.push(json!({"id":id,"file":file}));
    }
    f.write(
        "correspondences/native/manifest.ncl",
        &json!({"format_version":1,"entries":entries}),
    )?;
    let quote = |s: &str| format!("'{}'", s.replace('\'', "'\\''"));
    let calls = f.0.join("worker-calls.log");
    let launcher = f.0.join("worker-launcher.sh");
    fs::write(
        &launcher,
        format!(
            "#!/bin/sh\ncase \"$1\" in crosswalk-native-prepare-batch) printf '%s\\n' \"$(( $# - 2 ))\" >> {} ;; esac\nexec {} \"$@\"\n",
            quote(calls.to_str().ok_or("calls path")?),
            quote(env!("CARGO_BIN_EXE_ecspect"))
        ),
    )?;
    fs::set_permissions(&launcher, fs::Permissions::from_mode(0o700))?;
    let audit = f.0.join("batch-audit");
    ecspect_core::crosswalk::audit(&f.0, &launcher, &audit)?;
    assert_eq!(fs::read_to_string(&calls)?, "4\n1\n");
    let rows: Vec<Value> = serde_json::from_slice(&fs::read(audit.join("fields.json"))?)?;
    assert_eq!(rows.len(), 15);
    for (index, row) in rows.iter().enumerate() {
        assert_eq!(row["id"], index);
        assert_eq!(row["group"], format!("native:fixture.batch.{}", index / 3));
        assert_eq!(row["target"], ["event.outcome", CODE, LABEL][index % 3]);
        assert_eq!(row["semantic_equivalence"], "not_certified");
        assert_eq!(row["diagnostics"], json!([]));
    }
    let csv = fs::read_to_string(audit.join("field-correspondences.csv"))?;
    for i in 0..5 {
        assert!(csv.contains(&format!("native:fixture.batch.{i}")));
    }
    assert!(audit.join("summary.json").exists());
    Ok(())
}

#[path = "status_correspondence/raw_fingerprint.rs"]
mod raw_fingerprint;

#[test]
fn compliance_csv_distinguishes_required_parent_and_optional_code() -> Result<(), Error> {
    let f = Fixture::new()?;
    let mut manifest = ecspect_core::evaluate(&f.0.join("catalogue/manifest.ncl"), None)?;
    manifest["entries"]
        .as_array_mut()
        .ok_or("entries")?
        .push(json!({
            "id":"objects/compliance", "kind":"extension_object", "module":"compliance.ncl"
        }));
    f.write("catalogue/manifest.ncl", &manifest)?;
    f.write(
        "catalogue/compliance.ncl",
        &json!({
            "name":"compliance", "instantiated_as":"compliance", "roles":["target"],
            "fields":[{"path":"event.ecspect.compliance.status_code","type":"keyword"},
                      {"path":"event.ecspect.compliance.control","type":"keyword"}]
        }),
    )?;
    let mut aliases =
        ecspect_core::evaluate(&f.0.join("correspondences/catalogue_manifest.ncl"), None)?;
    aliases["entries"]
        .as_array_mut()
        .ok_or("aliases")?
        .push(json!({"yaml":"compliance","entry":"compliance.ncl"}));
    f.write("correspondences/catalogue_manifest.ncl", &aliases)?;
    for path in ["catalogue/auth.ncl", "catalogue/raw.ncl"] {
        let mut value = ecspect_core::evaluate(&f.0.join(path), None)?;
        value["schema"]["fields"]["event.ecspect.compliance"] = json!({
            "cardinality":"scalar", "fields":{"control":{"cardinality":"scalar"},"status_code":{"cardinality":"scalar"}}
        });
        f.write(path, &value)?;
    }
    let source_pin = snapshot::capture(&f.0)?.files["reference/ocsf/1.9.0.ncl"].clone();
    let mut registry = Vec::new();
    for (class, uid) in [("compliance_finding", 2003), ("security_finding", 2001)] {
        let id = format!("ocsf.{class}.compliance_code");
        let file = format!("{class}.ncl");
        f.write(&format!("correspondences/native/{file}"), &json!({
            "format_version":1,"id":id,
            "source":{"version":"1.9.0","class":class,"class_uid":uid,"nickel_sha256":source_pin},
            "routes":[{"source_activities":[1,2,3],"target":{"kind":"event","definition":"events/auth","activity":"logon","profiles":[]}},
                      {"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}],
            "rules":[{"operation":"singleton_string","source_field":"compliance","source_descend":[],"source_object":"compliance",
                "source_value_field":"status_code","target_path":"event.ecspect.compliance.status_code","target_object":"objects/compliance",
                "owner_witness":{"source_field":"control","target_field":"control"},"meaning":"Export fixture only; partial parent code projection."}]
        }))?;
        registry.push(json!({"id":id,"file":file}));
    }
    f.write(
        "correspondences/native/manifest.ncl",
        &json!({"format_version":1,"entries":registry}),
    )?;
    let audit = f.0.join("compliance-audit");
    let output = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .args(["crosswalk-audit"])
        .arg(&f.0)
        .arg(&audit)
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let rows: Vec<Value> = serde_json::from_slice(&fs::read(audit.join("fields.json"))?)?;
    assert_eq!(rows.len(), 2);
    for (class, required) in [("compliance_finding", true), ("security_finding", false)] {
        let row = rows
            .iter()
            .find(|r| r["group"] == format!("native:ocsf.{class}.compliance_code"))
            .ok_or("projection row")?;
        let predicate = &row["target_context"]["source_predicate"];
        assert_eq!(
            predicate["source_parents"],
            json!([{
                "field":"compliance","source_object":"compliance","required":required,
                "missing":if required {"refused"} else {"absent"},"null":"refused","array":"refused"
            }]),
            "the source parent requirement must survive export for {class}"
        );
        assert_eq!(predicate["required_when_parent_present"], false);
        assert_eq!(predicate["owner_witness_required_by_source"], false);
        assert_eq!(
            predicate["existing_other_facts"],
            "require_nonempty_equal_witness"
        );
        assert_eq!(predicate["parent_conversion"], "partial");
        assert_eq!(
            row["canonical"],
            "objects.compliance.attributes.status_code"
        );
    }
    let csv = fs::read_to_string(audit.join("field-correspondences.csv"))?;
    assert_eq!(csv.matches("source_parents").count(), 2);
    assert_eq!(csv.matches("required_when_parent_present").count(), 2);
    assert!(csv.contains("objects.compliance.attributes.status_code"));
    Ok(())
}

#[test]
fn final_review_explicit_route_defaults_audit_and_late_source_refusal() -> Result<(), Error> {
    let f = Fixture::new()?;
    let manifest = ecspect_core::evaluate(&f.0.join("correspondences/native/manifest.ncl"), None)?;
    let entries = manifest["entries"].as_array().ok_or("entries")?;
    let ids = entries
        .iter()
        .map(|e| e["id"].as_str().ok_or("id"))
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(ids.len(), 2);
    let first_path = format!(
        "correspondences/native/{}",
        entries[0]["file"].as_str().ok_or("file")?
    );
    let second_path = format!(
        "correspondences/native/{}",
        entries[1]["file"].as_str().ok_or("file")?
    );
    let mut first = ecspect_core::evaluate(&f.0.join(&first_path), None)?;
    first["routes"][0]["context"] = json!([]);
    first["routes"][0]["context_action"] = Value::Null;
    f.write(&first_path, &first)?;
    let audit = f.0.join("explicit-default-audit");
    let output = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .arg("crosswalk-audit")
        .arg(&f.0)
        .arg(&audit)
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(audit.join("summary.json").is_file());
    fs::write(f.0.join(&second_path), "this is not a Nickel declaration")?;
    let invoke = |operation: &str, ids: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_ecspect"))
            .arg(operation)
            .arg(&f.0)
            .args(ids)
            .output()
    };
    assert!(
        invoke("crosswalk-native-prepare", &[ids[0]])?
            .status
            .success()
    );
    let single = invoke("crosswalk-native-prepare", &[ids[1]])?;
    let batch = invoke("crosswalk-native-prepare-batch", &ids)?;
    assert!(!single.status.success() && !batch.status.success());
    assert!(single.stdout.is_empty() && batch.stdout.is_empty());
    assert_eq!(single.stderr, batch.stderr);
    let refused = f.0.join("late-refused-audit");
    let output = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .arg("crosswalk-audit")
        .arg(&f.0)
        .arg(&refused)
        .output()?;
    assert!(!output.status.success() && output.stdout.is_empty());
    assert!(output.stderr.starts_with(&single.stderr));
    assert!(!refused.join("summary.json").exists());
    assert!(!refused.join("field-correspondences.csv").exists());
    Ok(())
}

#[test]
fn span_csv_preserves_identity_reference_and_required_source_members() -> Result<(), Error> {
    let f = Fixture::new()?;
    let maintained = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut entries = ecspect_core::evaluate(&f.0.join("catalogue/manifest.ncl"), None)?;
    let mut aliases =
        ecspect_core::evaluate(&f.0.join("correspondences/catalogue_manifest.ncl"), None)?;
    for name in ["trace_context", "span_context"] {
        let file = format!("{name}.ncl");
        fs::copy(
            maintained.join(format!("catalogue/objects/extensions/{name}/main.ncl")),
            f.0.join("catalogue").join(&file),
        )?;
        entries["entries"]
            .as_array_mut()
            .ok_or("entries")?
            .push(json!({"id":format!("objects/{name}"),"kind":"extension_object","module":file}));
        aliases["entries"]
            .as_array_mut()
            .ok_or("aliases")?
            .push(json!({"yaml":name,"entry":file}));
    }
    f.write("catalogue/manifest.ncl", &entries)?;
    f.write("correspondences/catalogue_manifest.ncl", &aliases)?;
    let schema = ecspect_core::evaluate(
        &maintained.join("catalogue/library/profiles/trace-context.ncl"),
        None,
    )?;
    for path in ["catalogue/auth.ncl", "catalogue/raw.ncl"] {
        let mut value = ecspect_core::evaluate(&f.0.join(path), None)?;
        value["schema"] = schema.clone();
        f.write(path, &value)?;
    }
    let source_pin = snapshot::capture(&f.0)?.files["reference/ocsf/1.9.0.ncl"].clone();
    let witnesses =
        json!([{"source_depth":0,"source_field":"uid","target_depth":1,"target_field":"id"}]);
    let references = json!([{"source_depth":1,"source_field":"uid","target_depth":0,"target_field":"trace_ref","referenced_owner":"trace","referenced_field":"id"}]);
    let mut registry = Vec::new();
    for (class, uid, last) in [("api_activity", 6003, 4), ("http_activity", 4002, 40)] {
        let id = format!("ocsf.{class}.span_code");
        let file = format!("{class}.ncl");
        f.write(&format!("correspondences/native/{file}"), &json!({
            "format_version":1,"id":id,"source":{"version":"1.9.0","class":class,"class_uid":uid,"nickel_sha256":source_pin},
            "routes":[{"source_activities":(1..=last).collect::<Vec<_>>(),"target":{"kind":"event","definition":"events/auth","activity":"logon","profiles":[]}},
                      {"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}],
            "rules":[{"operation":"object_string","association_id":"span_code","source_field":"trace","source_descend":["span"],"source_object":"span","source_value_field":"status_code",
                "target_path":"span.ecspect.context.status_code","target_object":"objects/span_context","witnesses":witnesses,"reference_witnesses":references,
                "meaning":"Export fixture only: independent span identity and trace reference; partial exact code."}]
        }))?;
        registry.push(json!({"id":id,"file":file}));
    }
    f.write(
        "correspondences/native/manifest.ncl",
        &json!({"format_version":1,"entries":registry}),
    )?;
    let audit = f.0.join("span-audit");
    let output = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .arg("crosswalk-audit")
        .arg(&f.0)
        .arg(&audit)
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let rows: Vec<Value> = serde_json::from_slice(&fs::read(audit.join("fields.json"))?)?;
    assert_eq!(rows.len(), 2);
    for class in ["api_activity", "http_activity"] {
        let row = rows
            .iter()
            .find(|r| r["group"] == format!("native:ocsf.{class}.span_code"))
            .ok_or("span row")?;
        assert_eq!(row["canonical"], "objects.span.attributes.status_code");
        let predicate = &row["target_context"]["source_predicate"];
        assert_eq!(
            predicate["source_parents"],
            json!([
                {"field":"trace","source_object":"trace","required":false,"required_members":[{"field":"uid","type":"string_t","null":"refused","domain":"nonempty_text"}],"array":"refused","null":"refused"},
                {"field":"trace.span","source_object":"span","required":false,"required_members":[
                    {"field":"end_time","type":"timestamp_t","null":"refused","domain":"signed_integer"},
                    {"field":"start_time","type":"timestamp_t","null":"refused","domain":"signed_integer"},
                    {"field":"uid","type":"string_t","null":"refused","domain":"nonempty_text"}],"array":"refused","null":"refused"}
            ])
        );
        assert_eq!(predicate["witnesses"], witnesses);
        assert_eq!(predicate["reference_witnesses"], references);
        assert_eq!(predicate["association"], "explicit_exhaustive_bijection");
        assert_eq!(
            predicate["reference_resolution"],
            "canonical_selected_owner_with_unique_matching_identity"
        );
        assert_eq!(predicate["parent_conversion"], "partial");
        assert_eq!(predicate["required_when_parent_present"], false);
        assert_eq!(predicate["target_equivalence"], "exact_text");
    }
    let csv = fs::read_to_string(audit.join("field-correspondences.csv"))?;
    assert_eq!(csv.matches("reference_witnesses").count(), 2);
    assert_eq!(csv.matches("required_members").count(), 4);
    assert!(csv.contains("objects.span.attributes.status_code"));
    let path = "correspondences/native/api_activity.ncl";
    let mut invalid = ecspect_core::evaluate(&f.0.join(path), None)?;
    invalid["rules"][0]["reference_witnesses"][0]["target_field"] = json!("status_code");
    f.write(path, &invalid)?;
    let rejected = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .arg("crosswalk-audit")
        .arg(&f.0)
        .arg(f.0.join("invalid-span-audit"))
        .output()?;
    assert!(
        !rejected.status.success(),
        "the projected code cannot establish its own owner identity"
    );
    Ok(())
}

#[path = "status_correspondence/uid_pair.rs"]
mod uid_pair;

#[path = "status_correspondence/uid_array.rs"]
mod uid_array;

#[path = "status_correspondence/message_uid.rs"]
mod message_uid;

#[path = "status_correspondence/uid_reference.rs"]
mod uid_reference;

#[path = "status_correspondence/geographic.rs"]
mod geographic;

#[test]
fn release_selector_binds_audit_workers_source_scope_and_site() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    let root = &fixture.0;
    let maintained = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let new_reference = "reference/ocsf/1.10.0.ncl";
    let new_scope = "crates/ecspect-core/reference/ocsf-scope-1.10.0.ncl";
    for path in [new_reference, new_scope] {
        fs::copy(maintained.join(path), root.join(path))?;
    }
    let registry = "correspondences/native/1.10.0";
    fs::create_dir(root.join(registry))?;
    fixture.write("correspondences/standalone-objects.ncl", &json!([]))?;
    fs::write(
        root.join("correspondences/standalone-objects-1.10.0.ncl"),
        r#"import "standalone-objects.ncl""#,
    )?;
    let pin = snapshot::capture(root)?;
    let source_sha = pin
        .files
        .get(new_reference)
        .ok_or("missing release reference")?;
    let mut entry = ecspect_core::evaluate(&root.join("correspondences/native/ecs.ncl"), None)?;
    entry["source"]["version"] = json!("1.10.0");
    entry["source"]["nickel_sha256"] = json!(source_sha);
    fixture.write(&format!("{registry}/ecs.ncl"), &entry)?;
    fixture.write(
        &format!("{registry}/manifest.ncl"),
        &json!({
            "format_version":1,"entries":[{"id":entry["id"],"file":"ecs.ncl"}]
        }),
    )?;
    let invoke = |args: &[&str]| -> Result<std::process::Output, Error> {
        Ok(Command::new(env!("CARGO_BIN_EXE_ecspect"))
            .current_dir(root)
            .args(args)
            .output()?)
    };
    let run = invoke(&[
        "crosswalk-audit",
        ".",
        "audit-new",
        "--parallel-native",
        "--ocsf-version",
        "1.10.0",
    ])?;
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let summary: Value = serde_json::from_slice(&run.stdout)?;
    assert_eq!(summary["ocsf_version"], "1.10.0");
    assert_eq!(summary["ocsf_source"]["sha256"], *source_sha);
    assert_eq!(summary["ocsf_source"]["scope_path"], new_scope);
    assert_eq!(summary["legacy_correspondence_version"], "1.9.0");
    let rows: Vec<Value> = serde_json::from_slice(&fs::read(root.join("audit-new/fields.json"))?)?;
    assert_eq!(rows.len(), 3);
    assert!(
        rows.iter()
            .all(|row| row["group"] == "native:ocsf.authentication.ecs_status")
    );
    let site = invoke(&[
        "site-export",
        ".",
        "audit-new",
        "site-new",
        "--ocsf-version",
        "1.10.0",
    ])?;
    assert!(
        site.status.success(),
        "{}",
        String::from_utf8_lossy(&site.stderr)
    );
    assert!(fs::read_to_string(root.join("site-new/knowledge/index.md"))?.contains("OCSF 1.10.0"));
    for args in [
        vec![
            "site-export",
            ".",
            "audit-new",
            "wrong",
            "--ocsf-version",
            "1.9.0",
        ],
        vec![
            "crosswalk-audit",
            ".",
            "wrong",
            "--ocsf-version",
            "1.11.0-dev",
        ],
        vec![
            "crosswalk-audit",
            ".",
            "wrong",
            "--ocsf-version",
            "1.9.0",
            "--ocsf-version",
            "1.10.0",
        ],
    ] {
        assert!(!invoke(&args)?.status.success());
        assert!(!root.join("wrong").exists());
    }
    let path = root.join("audit-new/summary.json");
    let mut tampered = summary.clone();
    tampered["ocsf_source"]["sha256"] = json!(pin.files["reference/ocsf/1.9.0.ncl"]);
    fs::write(&path, serde_json::to_vec(&tampered)?)?;
    assert!(
        !invoke(&["site-export", ".", "audit-new", "wrong"])?
            .status
            .success()
    );
    assert!(!root.join("wrong").exists());
    fs::copy(
        root.join("reference/ocsf/1.9.0.ncl"),
        root.join(new_reference),
    )?;
    assert!(
        !invoke(&["crosswalk-audit", ".", "wrong", "--ocsf-version", "1.10.0"])?
            .status
            .success()
    );
    assert!(!root.join("wrong").exists());
    Ok(())
}
