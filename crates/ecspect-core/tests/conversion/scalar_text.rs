//! Mechanics only: synthetic target routes do not certify catalogue mappings.
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{
    env, fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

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
    fn new() -> Result<(Self, Value), Error> {
        let parent = env::var_os("ECSPECT_TEST_RUN")
            .ok_or_else(|| Error::Invalid("private test directory required".into()))?;
        let f = Self(PathBuf::from(parent).join(format!(
            "scalar-text-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        )));
        fs::create_dir(&f.0)?;
        for area in [
            "catalogue",
            "correspondences",
            "reference/ocsf",
            "reference/ecs",
        ] {
            fs::create_dir_all(f.0.join(area))?;
        }
        let maintained = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        fs::copy(
            maintained.join("reference/ocsf/1.9.0.ncl"),
            f.0.join("reference/ocsf/1.9.0.ncl"),
        )?;
        fs::copy(
            maintained.join("crates/ecspect-core/reference/ecs/9.5.0.ncl"),
            f.0.join("reference/ecs/9.5.0.ncl"),
        )?;
        f.write(
            "manifest.ncl",
            &json!({"format_version":1,"ecs_version":"9.5.0","entries":[
                {"id":"events/test","kind":"event","module":"event.ncl"},
                {"id":"records/raw","kind":"record","module":"raw.ncl"},
                {"id":"objects/context","kind":"extension_object","module":"object.ncl"}
            ]}),
        )?;
        f.write(
            "event.ncl",
            &json!({"class":"authentication","domain":"identity",
            "compatible_event_category":["authentication"],"activities":[{"name":"logon"}],
            "schema":{"format_version":1,"fields":{"event.url":{"cardinality":"scalar"}}}}),
        )?;
        f.write(
            "raw.ncl",
            &json!({"record":"unclassified","schema":{"format_version":1,
            "fields":{"event.url":{"cardinality":"scalar"}}}}),
        )?;
        f.write(
            "object.ncl",
            &json!({"name":"context","instantiated_as":"context","roles":["target"],
            "fields":[{"path":"event.ecspect.context.text","type":"keyword"}]}),
        )?;
        let spec = json!({"format_version":1,"id":"ocsf.incident_finding.url",
            "source":{"version":"1.9.0","class":"incident_finding","class_uid":2005,
                "nickel_sha256":"b1e0489d62f69d301f52844d440a9d3f3af16a19610475fe6f2d99636fb236ee"},
            "routes":[{"source_activities":[1,2,3],"target":{"kind":"event","definition":"events/test","activity":"logon","profiles":[]}},
                {"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}],
            "rules":[{"operation":"identity_string","source_field":"src_url","target_path":"event.url",
                "meaning":"Preserve the reported original incident investigation link exactly; partial text projection only."}]});
        Ok((f, spec))
    }
    fn write(&self, file: &str, value: &Value) -> Result<(), Error> {
        fs::write(self.0.join("catalogue").join(file), nickel(value)?)?;
        Ok(())
    }
    fn compile(&self, spec: &Value) -> Result<ConversionPlan, Error> {
        ConversionPlan::compile(&Catalogue::load(&self.0)?, nickel(spec)?.as_bytes())
    }
}

#[test]
fn incident_url_compiles_without_a_duplicate_native_owner() -> Result<(), Error> {
    let (f, spec) = Fixture::new()?;
    f.compile(&spec)?;
    Ok(())
}

#[test]
fn url_alias_is_accepted_with_an_existing_explicit_owner() -> Result<(), Error> {
    let (f, mut spec) = Fixture::new()?;
    spec["rules"][0]["target_object"] = json!("objects/context");
    f.compile(&spec)?;
    Ok(())
}

#[test]
fn existing_owned_string_rules_keep_their_serialized_contract() -> Result<(), Error> {
    let declaration = json!({"source_field":"message","target_path":"event.ecspect.context.text",
        "target_object":"objects/context","meaning":"Preserve observed text."});
    let rule: ecspect_core::conversion::StringRule = serde_json::from_value(declaration.clone())?;
    assert_eq!(serde_json::to_value(rule)?, declaration);
    Ok(())
}

#[test]
fn text_projection_preserves_bytes_replay_and_refuses_conflicts() -> Result<(), Error> {
    let (f, spec) = Fixture::new()?;
    let plan = f.compile(&spec)?;
    for activity in [0, 1, 2, 3, 99] {
        let context = if matches!(activity, 0 | 99) {
            json!({})
        } else {
            json!({"ecspect":{"class":"authentication","activity":"logon"}})
        };
        let supplied = serde_json::to_vec(&context)?;
        for url in [
            "",
            "https://example.test/Incident?a=%2F&b=É",
            "https://é.test/🦀",
            " opaque text ",
        ] {
            let source = json!({"class_uid":2005,"activity_id":activity,"src_url":url});
            let raw = serde_json::to_vec(&source)?;
            let result = plan.project(&raw, &supplied)?;
            let candidate = result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid(format!("text refused: {:?}", result.report)))?;
            let mut expected = context.clone();
            expected["event"] = json!({"url":url});
            assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
            assert_eq!(result.original, raw);
            assert_eq!(result.context, supplied);
            assert!(!result.report.complete_source_conversion);
            let replay = plan.project(&raw, candidate.as_bytes())?;
            assert_eq!(replay.candidate.as_deref(), Some(candidate));
            expected["event"]["url"] = json!("different source link");
            let changed = serde_json::to_vec(&expected)?;
            assert!(plan.project(&raw, &changed)?.candidate.is_none());
        }
        let absent = serde_json::to_vec(&json!({"class_uid":2005,"activity_id":activity}))?;
        let result = plan.project(&absent, &supplied)?;
        assert_eq!(
            serde_json::from_str::<Value>(
                result
                    .candidate
                    .as_deref()
                    .ok_or_else(|| Error::Invalid("absent recommended text refused".into()))?
            )?,
            context
        );
        for bad in [
            json!(null),
            json!(true),
            json!(4),
            json!([]),
            json!({"value":"url"}),
        ] {
            let raw = serde_json::to_vec(
                &json!({"class_uid":2005,"activity_id":activity,"src_url":bad}),
            )?;
            let result = plan.project(&raw, &supplied)?;
            assert!(result.candidate.is_none());
            assert_eq!(result.original, raw);
            assert_eq!(result.context, supplied);
        }
        for bad in [
            json!({"class_uid":2004,"activity_id":activity,"src_url":"https://example.test"}),
            json!({"class_uid":2005,"activity_id":42,"src_url":"https://example.test"}),
            json!({"class_uid":2005,"src_url":"https://example.test"}),
        ] {
            let raw = serde_json::to_vec(&bad)?;
            assert!(plan.project(&raw, &supplied)?.candidate.is_none());
        }
    }
    Ok(())
}

#[test]
fn scalar_text_rejects_incompatible_or_unowned_targets() -> Result<(), Error> {
    let (f, base) = Fixture::new()?;
    // Positive control ensures all later refusals reach the real admitted path.
    f.compile(&base)?;
    for path in [
        "event.sequence",
        "event.category",
        "event.outcome",
        "event.ecspect.context.text",
        "unknown.path",
    ] {
        let mut spec = base.clone();
        spec["rules"][0]["target_path"] = json!(path);
        assert!(
            f.compile(&spec).is_err(),
            "accepted inappropriate target {path}"
        );
    }
    for cardinality in ["array", "scalar_or_array"] {
        f.write(
            "raw.ncl",
            &json!({"record":"unclassified","schema":{"format_version":1,
            "fields":{"event.url":{"cardinality":cardinality}}}}),
        )?;
        assert!(f.compile(&base).is_err(), "accepted target {cardinality}");
    }
    Ok(())
}

impl Fixture {
    fn composed(&self, spec: &mut Value, fields: Value, refinement: Value) -> Result<(), Error> {
        let mut manifest = ecspect_core::evaluate(&self.0.join("catalogue/manifest.ncl"), None)?;
        manifest["entries"]
            .as_array_mut()
            .ok_or_else(|| Error::Invalid("entries".into()))?
            .push(json!({"id":"profiles/scalar","kind":"profile","module":"scalar.ncl"}));
        self.write("manifest.ncl", &manifest)?;
        self.write(
            "event.ncl",
            &json!({"class":"authentication","domain":"identity",
            "compatible_event_category":["authentication"],"activities":[{"name":"logon"}],
            "schema":{"format_version":1,"fields":fields}}),
        )?;
        self.write(
            "scalar.ncl",
            &json!({"name":"scalar","classes":["authentication"],
            "requirements":{"format_version":1,"domain":"identity"},"schema":refinement}),
        )?;
        spec["routes"][0]["target"]["profiles"] = json!(["profiles/scalar"]);
        Ok(())
    }
}

#[test]
fn scalar_profile_refines_a_permissive_leaf_without_weakening_validation() -> Result<(), Error> {
    let (f, mut spec) = Fixture::new()?;
    f.composed(
        &mut spec,
        json!({"event.url":{"cardinality":"native"}}),
        json!({"format_version":1,"fields":{"event.url":{"cardinality":"scalar","max_length":3}}}),
    )?;
    let plan = f.compile(&spec)?;
    let context = br#"{"ecspect":{"class":"authentication","activity":"logon"}}"#;
    let accepted = plan.project(
        br#"{"class_uid":2005,"activity_id":1,"src_url":"abc"}"#,
        context,
    )?;
    assert_eq!(
        serde_json::from_str::<Value>(
            accepted
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid("scalar refinement refused".into()))?
        )?,
        json!({"ecspect":{"class":"authentication","activity":"logon"},"event":{"url":"abc"}})
    );
    for raw in [
        br#"{"class_uid":2005,"activity_id":1,"src_url":"abcd"}"#.as_slice(),
        br#"{"class_uid":2005,"activity_id":1,"src_url":["abc"]}"#,
    ] {
        assert!(plan.project(raw, context)?.candidate.is_none());
    }
    Ok(())
}

#[test]
fn scalar_refinement_needs_unconditional_proof_and_scalar_ancestors() -> Result<(), Error> {
    for (fields, refinement) in [
        (
            json!({"event.url":{"cardinality":"native"}}),
            json!({"format_version":1,"fields":{"event.id":{"cardinality":"scalar"}}}),
        ),
        (
            json!({"event.url":{"cardinality":"native"}}),
            json!({"format_version":1,"fields":{"event.id":{"cardinality":"scalar"},"event.url":{"cardinality":"native"}},
            "if_present":{"event.id":{"fields":{"event.url":{"cardinality":"scalar"}}}}}),
        ),
        (
            json!({"event.url":{"cardinality":"array"}}),
            json!({"format_version":1,"fields":{"event.url":{"cardinality":"scalar"}}}),
        ),
        (
            json!({"event":{"cardinality":"array","fields":{"url":{"cardinality":"scalar"}}}}),
            json!({"format_version":1,"fields":{"event.url":{"cardinality":"scalar"}}}),
        ),
    ] {
        let (f, mut spec) = Fixture::new()?;
        f.composed(&mut spec, fields, refinement)?;
        let error = match f.compile(&spec) {
            Ok(_) => return Err(Error::Invalid("unsafe singleton admission".into())),
            Err(error) => error,
        };
        assert!(
            error
                .to_string()
                .contains("scalar owners and declared leaf cardinality"),
            "unexpected error: {error}"
        );
    }
    Ok(())
}

#[test]
fn managed_url_without_source_is_refused_and_originals_survive() -> Result<(), Error> {
    let (f, spec) = Fixture::new()?;
    let plan = f.compile(&spec)?;
    let raw = br#"{"class_uid":2005,"activity_id":1}"#;
    let context = br#"{"ecspect":{"class":"authentication","activity":"logon"},"event":{"url":"https://independent.example"}}"#;
    let result = plan.project(raw, context)?;
    assert!(result.candidate.is_none());
    assert_eq!(result.original, raw);
    assert_eq!(result.context, context);
    Ok(())
}

impl Fixture {
    fn text_target(&self, path: &str, kind: &str) -> Result<(), Error> {
        self.write(
            "event.ncl",
            &json!({"class":"authentication","domain":"identity",
            "compatible_event_category":["authentication"],"activities":[{"name":"logon"}],
            "schema":{"format_version":1,"fields":{path:{"cardinality":"scalar"}}}}),
        )?;
        self.write(
            "raw.ncl",
            &json!({"record":"unclassified","schema":{"format_version":1,
            "fields":{path:{"cardinality":"scalar"}}}}),
        )?;
        if path.starts_with("event.ecspect.") {
            self.write(
                "object.ncl",
                &json!({"name":"context","instantiated_as":"context","roles":["target"],
                "fields":[{"path":path,"type":kind,"substring_searchable":true}]}),
            )?;
        }
        Ok(())
    }
}

#[test]
fn wildcard_string_rule_declares_exact_type_and_keeps_keyword_default() -> Result<(), Error> {
    let base = json!({"source_field":"risk_details","target_path":"event.ecspect.context.text",
        "target_object":"objects/context","meaning":"Preserve source text."});
    for operation in ["identity_string", "lowercase_string"] {
        for kind in [None, Some("keyword"), Some("wildcard")] {
            let mut raw = base.clone();
            raw["operation"] = json!(operation);
            if let Some(kind) = kind {
                raw["target_kind"] = json!(kind);
            }
            let rule: ecspect_core::conversion::Rule = serde_json::from_value(raw.clone())?;
            assert_eq!(
                rule.targets().collect::<Vec<_>>(),
                vec![("event.ecspect.context.text", kind.unwrap_or("keyword"))]
            );
            if kind == Some("keyword") {
                raw.as_object_mut()
                    .ok_or_else(|| Error::Invalid("rule object".into()))?
                    .remove("target_kind");
            }
            assert_eq!(serde_json::to_value(rule)?, raw);
        }
    }
    for kind in [
        json!(null),
        json!(false),
        json!("text"),
        json!("ip"),
        json!("float"),
    ] {
        let mut raw = base.clone();
        raw["operation"] = json!("identity_string");
        raw["target_kind"] = kind;
        assert!(serde_json::from_value::<ecspect_core::conversion::Rule>(raw).is_err());
    }
    Ok(())
}

fn wildcard_projection(path: &str, owner: Option<&str>, operation: &str) -> Result<(), Error> {
    let (f, mut spec) = Fixture::new()?;
    f.text_target(path, "wildcard")?;
    spec["rules"][0]["target_path"] = json!(path);
    spec["rules"][0]["target_kind"] = json!("wildcard");
    spec["rules"][0]["operation"] = json!(operation);
    if let Some(owner) = owner {
        spec["rules"][0]["target_object"] = json!(owner);
    }
    let plan = f.compile(&spec)?;
    let long = "É 🦀 ".repeat(8_000);
    for activity in [0, 1, 2, 3, 99] {
        let context = if matches!(activity, 0 | 99) {
            json!({})
        } else {
            json!({"ecspect":{"class":"authentication","activity":"logon"}})
        };
        let ctx = serde_json::to_vec(&context)?;
        for value in ["", " A\nÉ 🦀 Σ ", long.as_str()] {
            let raw = serde_json::to_vec(
                &json!({"class_uid":2005,"activity_id":activity,"src_url":value}),
            )?;
            let result = plan.project(&raw, &ctx)?;
            let candidate = result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid(format!("wildcard refused: {:?}", result.report)))?;
            let expected = if operation == "lowercase_string" {
                value.to_lowercase()
            } else {
                value.to_owned()
            };
            let mut target = context.clone();
            if owner.is_some() {
                target["event"] = json!({"ecspect":{"context":{"text":expected}}});
            } else {
                target["url"] = json!({"full":expected});
            }
            assert_eq!(serde_json::from_str::<Value>(candidate)?, target);
            assert_eq!(result.original, raw);
            assert_eq!(result.context, ctx);
            assert_eq!(
                plan.project(&raw, candidate.as_bytes())?
                    .candidate
                    .as_deref(),
                Some(candidate)
            );
            if owner.is_some() {
                target["event"]["ecspect"]["context"]["text"] = json!("conflict");
            } else {
                target["url"]["full"] = json!("conflict");
            }
            assert!(
                plan.project(&raw, &serde_json::to_vec(&target)?)?
                    .candidate
                    .is_none()
            );
        }
        let absent = serde_json::to_vec(&json!({"class_uid":2005,"activity_id":activity}))?;
        let result = plan.project(&absent, &ctx)?;
        assert_eq!(
            serde_json::from_str::<Value>(
                result
                    .candidate
                    .as_deref()
                    .ok_or_else(|| Error::Invalid("absent source refused".into()))?
            )?,
            context
        );
        for value in [json!(null), json!(false), json!(1), json!([]), json!({})] {
            let raw = serde_json::to_vec(
                &json!({"class_uid":2005,"activity_id":activity,"src_url":value}),
            )?;
            assert!(plan.project(&raw, &ctx)?.candidate.is_none());
        }
    }
    Ok(())
}

#[test]
fn wildcard_native_text_preserves_long_unicode_and_atomic_refusals() -> Result<(), Error> {
    wildcard_projection(
        "event.ecspect.context.text",
        Some("objects/context"),
        "identity_string",
    )
}

#[test]
fn wildcard_official_ecs_text_and_explicit_lowercase_have_distinct_semantics() -> Result<(), Error>
{
    wildcard_projection("url.full", None, "identity_string")?;
    wildcard_projection("url.full", None, "lowercase_string")
}

#[test]
fn wildcard_requires_matching_native_or_ecs_authority() -> Result<(), Error> {
    let (f, mut spec) = Fixture::new()?;
    // event.url is officially keyword: a declaration cannot relabel it wildcard.
    spec["rules"][0]["target_kind"] = json!("wildcard");
    assert!(f.compile(&spec).is_err());
    spec["rules"][0]["target_path"] = json!("event.ecspect.context.text");
    spec["rules"][0]["target_object"] = json!("objects/context");
    // The existing native owner also declares keyword.
    assert!(f.compile(&spec).is_err());
    f.text_target("event.ecspect.context.text", "wildcard")?;
    spec["rules"][0]["target_kind"] = json!("keyword");
    assert!(f.compile(&spec).is_err());
    Ok(())
}
