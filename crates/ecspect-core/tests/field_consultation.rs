use ecspect_core::{Error, catalogue::Catalogue, consultation, documentation::NativeDocumentation};
use std::{
    env, fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Result<Self, Error> {
        let run = PathBuf::from(
            env::var_os("ECSPECT_TEST_RUN")
                .ok_or_else(|| Error::Invalid("test run required".into()))?,
        );
        let root = run.join(format!(
            "field-consultation-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root)?;
        fs::create_dir(root.join("catalogue"))?;
        fs::write(
            root.join("catalogue/manifest.ncl"),
            r#"{format_version=1,ecs_version="9.5.0",entries=[
          {id="records/process",kind="record",module="process.ncl"},
          {id="profiles/actor",kind="profile",module="actor.ncl"},
          {id="objects/custom",kind="extension_object",module="custom.ncl"}
        ]}"#,
        )?;
        fs::write(
            root.join("catalogue/process.ncl"),
            r#"{record="process",schema={format_version=1,
          fields={"event.action"={cardinality="scalar"},"process.exit_code"={},
            process={cardinality="array",fields={"parent.exit_code"={required=true}}}},
          variant={field="event.action",cases={"exit/event~"={fields={"process.exit_code"={required=true,minimum=0}}},
            start={forbidden=["process.exit_code"]},blocked_parent={forbidden=["process"]}}},
          if_present={"process.pid"={fields={"process.exit_code"={required=true}}}},
          record_links={links={source="process"}}
        }}"#,
        )?;
        fs::write(
            root.join("catalogue/actor.ncl"),
            r#"{name="actor",requirements={format_version=2,domain="identity",
          fields={"event.action"={type="keyword"}},
          any_of=[{"user.id"={type="keyword",semantics={role="actor",stable=true}},"user.name"={type="keyword"}},
            {"source.ip"={type="ip"}}]}}
        "#,
        )?;
        fs::write(
            root.join("catalogue/custom.ncl"),
            r#"{name="vendor",instantiated_as="vendor",roles=["target"],
          fields=[{path="ecspect.target.vendor.status",type="keyword",allowed_values=["ok","unknown"]}]}"#,
        )?;
        Ok(Self(root))
    }
}

#[test]
fn consultation_keeps_untagged_value_branches_and_refuses_truncated_results() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    let catalogue = Catalogue::load(&fixture.0)?;
    let docs = NativeDocumentation::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))?;
    let file = fixture.0.join("catalogue/process.ncl");
    fs::write(
        &file,
        r#"{record="process",schema={format_version=1,
      fields={"event.action"={cardinality="scalar"},"event.outcome"={cardinality="scalar"},"source.ip"={}},
      variant={field="event.action",required=false,cases={login={fields={"source.ip"={required=true}}}},
        untagged={fields={"source.ip"={required=false}}}},
      value_variants=[{field="event.outcome",cases={failure={fields={"source.ip"={allowed_values=["192.0.2.1"]}}}}}]
    }}"#,
    )?;
    let result = consultation::field(&catalogue, &docs, "records/process", "source.ip")?;
    let hits = result["declarations"]
        .as_array()
        .ok_or_else(|| Error::Invalid("missing declarations".into()))?;
    assert_eq!(hits.len(), 4);
    assert!(
        hits.iter()
            .any(|h| h["contexts"].as_array().is_some_and(|c| c
                .iter()
                .any(|v| v["kind"] == "untagged_variant" && v["selector"] == "event.action")))
    );
    assert!(hits.iter().any(
        |h| h["rule"]["allowed_values"] == serde_json::json!(["192.0.2.1"])
            && h["contexts"].as_array().is_some_and(|c| {
                c.iter()
                    .any(|v| v["mode"] == "value" && v["case"] == "failure")
            })
    ));
    fs::write(
        &file,
        r#"{record="process",schema={format_version=1,fields={message={allowed_values=["source.ip"]}}}}"#,
    )?;
    assert_eq!(
        consultation::field(&catalogue, &docs, "records/process", "source.ip")?["declarations"],
        serde_json::json!([])
    );
    let cases = (0..257)
        .map(|i| format!("v{i}={{fields={{\"source.ip\"={{}}}}}}"))
        .collect::<Vec<_>>()
        .join(",");
    fs::write(
        &file,
        format!(
            "{{record=\"process\",schema={{format_version=1,fields={{\"event.action\"={{}}}},variant={{field=\"event.action\",cases={{{cases}}}}}}}}}"
        ),
    )?;
    let error = consultation::field(&catalogue, &docs, "records/process", "source.ip")
        .err()
        .ok_or_else(|| Error::Invalid("unexpected truncation/acceptance".into()))?;
    assert!(error.to_string().contains("declaration budget"), "{error}");
    Ok(())
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn consultation_keeps_conditions_roles_and_source_provenance_separate() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    let catalogue = Catalogue::load(&fixture.0)?;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let docs = NativeDocumentation::load(&root)?;
    let result = consultation::field(&catalogue, &docs, "records/process", "process.exit_code")?;
    assert_eq!(result["qualification"]["plan_admission"], "not_evaluated");
    assert_eq!(result["qualification"]["semantic_mapping"], "not_evaluated");
    assert_eq!(result["native"]["path"], "process.exit_code");
    let hits = result["declarations"]
        .as_array()
        .ok_or_else(|| Error::Invalid("missing declarations".into()))?;
    assert_eq!(hits.len(), 5);
    assert!(hits.iter().any(|h| h["kind"] == "forbidden"
        && h["path"] == "process"
        && h["applies_to_descendant"] == true));
    assert_eq!(
        result["unexpanded_relation_blocks"],
        serde_json::json!(["/schema/record_links"])
    );
    assert!(
        result["related_native_fields"]
            .as_array()
            .is_some_and(|a| a.iter().any(|v| v["path"] == "process.parent.exit_code"))
    );
    let conditional = hits
        .iter()
        .find(|h| h["pointer"] == "/schema/variant/cases/exit~1event~0/fields/process.exit_code")
        .ok_or_else(|| Error::Invalid("missing conditional declaration".into()))?;
    assert_eq!(conditional["rule"]["required"], true);
    assert!(conditional["contexts"].as_array().is_some_and(|a| {
        a.iter().any(|v| {
            v["kind"] == "variant_case"
                && v["selector"] == "event.action"
                && v["case"] == "exit/event~"
        })
    }));
    assert!(hits.iter().any(|h| h["kind"] == "forbidden"));
    assert!(
        hits.iter()
            .any(|h| h["contexts"].as_array().is_some_and(|a| a
                .iter()
                .any(|v| v["kind"] == "if_present" && v["trigger"] == "process.pid")))
    );
    let nested = consultation::field(
        &catalogue,
        &docs,
        "records/process",
        "process.parent.exit_code",
    )?;
    assert_eq!(
        nested["declarations"][0]["pointer"],
        "/schema/fields/process/fields/parent.exit_code"
    );
    assert!(
        nested["declarations"][0]["contexts"]
            .as_array()
            .is_some_and(|a| a
                .iter()
                .any(|v| v["kind"] == "parent_field" && v["rule"]["cardinality"] == "array"))
    );
    let profile = consultation::field(&catalogue, &docs, "profiles/actor", "user.id")?;
    assert_eq!(
        profile["declarations"][0]["rule"]["semantics"]["role"],
        "actor"
    );
    assert_eq!(
        profile["declarations"][0]["contexts"][0]["kind"],
        "requirement_alternative"
    );
    assert_eq!(profile["declarations"][0]["contexts"][0]["group"], 0);
    assert_eq!(
        profile["declarations"][0]["contexts"][0]["required_together"]["user.name"]["type"],
        "keyword"
    );
    let custom = consultation::field(
        &catalogue,
        &docs,
        "objects/custom",
        "ecspect.target.vendor.status",
    )?;
    assert!(custom["native"].is_null());
    assert_eq!(custom["definition"]["metadata"]["roles"][0], "target");
    assert_eq!(custom["declarations"][0]["rule"]["type"], "keyword");
    assert_eq!(
        custom["documentation_status"],
        "additive_definition_available"
    );
    assert_eq!(custom["additive"]["owner"]["id"], "objects/custom");
    let absent = consultation::field(&catalogue, &docs, "records/process", "source.ip")?;
    assert_eq!(absent["declarations"], serde_json::json!([]));
    assert_eq!(absent["qualification"]["absence_means_forbidden"], false);
    assert!(consultation::field(&catalogue, &docs, "records/missing", "source.ip").is_err());
    let old_hash = result["definition"]["evaluated_sha256"].clone();
    fs::write(
        fixture.0.join("catalogue/process.ncl"),
        r#"{record="process",schema={format_version=1,fields={"process.exit_code"={minimum=1}}}}"#,
    )?;
    let changed = consultation::field(&catalogue, &docs, "records/process", "process.exit_code")?;
    assert_ne!(old_hash, changed["definition"]["evaluated_sha256"]);
    fs::write(
        fixture.0.join("catalogue/process.ncl"),
        r#"{record="process",schema={format_version=1,unknown_rule=true}}"#,
    )?;
    assert!(
        consultation::field(&catalogue, &docs, "records/process", "process.exit_code").is_err()
    );
    Ok(())
}
