#[path = "conversion/aggregate_primary_end.rs"]
mod aggregate_primary_end;
#[path = "conversion/aggregate_primary_time.rs"]
mod aggregate_primary_time;
#[path = "conversion/byte_count.rs"]
mod byte_count;
#[path = "conversion/context_guards.rs"]
mod context_guards;
#[path = "conversion/count_family.rs"]
mod count_family;
#[path = "conversion/creation_time.rs"]
mod creation_time;
#[path = "conversion/enumeration.rs"]
mod enumeration;
#[path = "conversion/nonnegative_integer.rs"]
mod nonnegative_integer;
#[path = "conversion/object_integer.rs"]
mod object_integer;
#[path = "conversion/object_json.rs"]
mod object_json;
#[path = "conversion/original_size_cases.rs"]
mod original_size_cases;
#[path = "conversion/original_size_endpoint.rs"]
mod original_size_endpoint;
#[path = "conversion/original_size_event_rest.rs"]
mod original_size_event_rest;
#[path = "conversion/original_size_identity.rs"]
mod original_size_identity;
#[path = "conversion/original_size_network.rs"]
mod original_size_network;
#[path = "conversion/original_size_special.rs"]
mod original_size_special;
#[path = "conversion/original_size_states.rs"]
mod original_size_states;
#[path = "conversion/remediation_enumeration.rs"]
mod remediation_enumeration;
#[path = "conversion/scalar_text.rs"]
mod scalar_text;
#[path = "conversion/signed_integer.rs"]
mod signed_integer;
#[path = "conversion/singleton_integer.rs"]
mod singleton_integer;
#[path = "conversion/status_enumeration.rs"]
mod status_enumeration;
#[path = "conversion/temporal.rs"]
mod temporal;
#[path = "conversion/temporal_aggregate.rs"]
mod temporal_aggregate;
#[path = "conversion/temporal_authentication.rs"]
mod temporal_authentication;
#[path = "conversion/temporal_composition.rs"]
mod temporal_composition;
#[path = "conversion/temporal_family.rs"]
mod temporal_family;
#[path = "conversion/temporal_scan.rs"]
mod temporal_scan;
#[path = "conversion/temporal_window.rs"]
mod temporal_window;
#[path = "conversion/timezone.rs"]
mod timezone;
#[path = "conversion/unmapped_family.rs"]
mod unmapped_family;
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn maintained_size_root() -> Result<PathBuf, Error> {
    let root = env::var_os("ECSPECT_SIZE_ROOT")
        .ok_or_else(|| Error::Invalid("explicit original-size catalogue root required".into()))?;
    Ok(PathBuf::from(root).canonicalize()?)
}

const FLAGS: [(&str, &str); 4] = [
    ("is_mfa", "mfa_used"),
    ("is_remote", "is_remote"),
    ("is_cleartext", "credentials_cleartext"),
    ("is_new_logon", "is_new_logon"),
];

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
impl Fixture {
    fn new() -> Result<Self, Error> {
        let parent = env::var_os("ECSPECT_TEST_RUN")
            .ok_or_else(|| Error::Invalid("test run required".into()))?;
        let root = PathBuf::from(parent).join(format!(
            "conversion-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        for area in [
            "catalogue",
            "correspondences",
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
        let entries = json!([
            {"id":"events/auth","kind":"event","module":"auth.ncl"},
            {"id":"events/session","kind":"event","module":"session.ncl"},
            {"id":"profiles/flags","kind":"profile","module":"flags.ncl"},
            {"id":"objects/flags","kind":"extension_object","module":"object.ncl"},
            {"id":"records/raw","kind":"record","module":"raw.ncl"}
        ]);
        fs::write(
            root.join("catalogue/manifest.ncl"),
            nickel(&json!({"format_version":1,"ecs_version":"9.5.0","entries":entries}))?,
        )?;
        let fields: serde_json::Map<_, _> = FLAGS
            .iter()
            .map(|(_, target)| {
                (
                    format!("event.ecspect.authentication.{target}"),
                    json!({"cardinality":"scalar"}),
                )
            })
            .collect();
        fs::write(
            root.join("catalogue/object.ncl"),
            nickel(
                &json!({"name":"flags","instantiated_as":"authentication","roles":["target"],"fields":FLAGS.iter().map(|(_,target)|json!({"path":format!("event.ecspect.authentication.{target}"),"type":"boolean"})).collect::<Vec<_>>()}),
            )?,
        )?;
        fs::write(
            root.join("catalogue/flags.ncl"),
            nickel(
                &json!({"name":"flags","classes":["authentication","session"],"requirements":{"format_version":1,"domain":"identity"},"schema":{"format_version":1,"fields":fields}}),
            )?,
        )?;
        for (file, class, activities) in [
            (
                "auth.ncl",
                "authentication",
                vec![
                    "logon",
                    "ticket_request",
                    "ticket_renewal",
                    "preauth",
                    "account_switch",
                ],
            ),
            ("session.ncl", "session", vec!["end"]),
        ] {
            fs::write(
                root.join("catalogue").join(file),
                nickel(
                    &json!({"class":class,"domain":"identity","compatible_event_category":["authentication"],"activities":activities.iter().map(|name|json!({"name":name})).collect::<Vec<_>>(),"schema":{"format_version":1,"fields":{"user.name":{"required":true,"cardinality":"scalar"},"service.name":{"required":true,"cardinality":"scalar"}}}}),
                )?,
            )?;
        }
        fs::write(
            root.join("catalogue/raw.ncl"),
            nickel(
                &json!({"record":"unclassified","schema":{"format_version":1,"fields":fields}}),
            )?,
        )?;
        Ok(Self(root))
    }
    fn spec(&self) -> Result<Value, Error> {
        let routes:Vec<_> = [(vec![1],"events/auth","logon"),(vec![2],"events/session","end"),(vec![3,4],"events/auth","ticket_request"),(vec![5],"events/auth","ticket_renewal"),(vec![6],"events/auth","preauth"),(vec![7],"events/auth","account_switch")].into_iter().map(|(ids,definition,activity)|json!({"source_activities":ids,"target":{"kind":"event","definition":definition,"activity":activity,"profiles":["profiles/flags"]}})).chain([json!({"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}})]).collect();
        Ok(
            json!({"format_version":1,"id":"ocsf.authentication.flags","source":{"version":"1.9.0","nickel_sha256":Sha256::digest(fs::read(self.0.join("reference/ocsf/1.9.0.ncl"))?).iter().map(|b|format!("{b:02x}")).collect::<String>(),"class":"authentication","class_uid":3002},"routes":routes,"rules":FLAGS.iter().map(|(source,target)|json!({"source_field":source,"target_path":format!("event.ecspect.authentication.{target}"),"target_object":"objects/flags","operation":"identity_boolean","meaning":"Observed source authentication flag; no outcome or session creation inferred"})).collect::<Vec<_>>()}),
        )
    }
    fn compile(&self, spec: &Value) -> Result<ConversionPlan, Error> {
        ConversionPlan::compile(&Catalogue::load(&self.0)?, nickel(spec)?.as_bytes())
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn context(activity: u64) -> Value {
    let mut value = json!({"user":{"name":"independently-qualified-user"},"service":{"name":"independently-qualified-service"}});
    if !matches!(activity, 0 | 99) {
        let (class, action) = match activity {
            1 => ("authentication", "logon"),
            2 => ("session", "end"),
            3 | 4 => ("authentication", "ticket_request"),
            5 => ("authentication", "ticket_renewal"),
            6 => ("authentication", "preauth"),
            _ => ("authentication", "account_switch"),
        };
        value["ecspect"] = json!({"class":class,"activity":action});
    }
    value
}

#[test]
fn all_flag_presence_values_and_routes_preserve_facts_without_inventing_outcome()
-> Result<(), Error> {
    let f = Fixture::new()?;
    let plan = f.compile(&f.spec()?)?;
    // The oracle table and target context are authored here, never read from rules.
    for activity in [0, 1, 2, 3, 4, 5, 6, 7, 99] {
        for pattern in 0..81 {
            let mut source = json!({"class_uid":3002,"activity_id":activity,"user":{"name":"unconverted-source-user"}});
            let mut expected = context(activity);
            let mut remaining = pattern;
            for (field, target) in FLAGS {
                let state = remaining % 3;
                remaining /= 3;
                if state > 0 {
                    source[field] = json!(state == 2);
                    expected["event"]["ecspect"]["authentication"][target] = json!(state == 2);
                }
            }
            let source_bytes = serde_json::to_vec(&source)?;
            let context_bytes = serde_json::to_vec(&context(activity))?;
            let result = plan.project(&source_bytes, &context_bytes)?;
            let candidate = result.candidate.as_ref().ok_or_else(|| {
                Error::Invalid(format!("unexpected refusal: {:?}", result.report))
            })?;
            assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
            assert_eq!(result.original, source_bytes);
            assert_eq!(result.context, context_bytes);
            assert!(!result.report.complete_source_conversion);
            assert!(
                result
                    .report
                    .unconverted_source_attributes
                    .iter()
                    .any(|name| name == "user")
            );
        }
    }
    Ok(())
}

#[test]
fn wrong_flags_headers_context_and_conflicts_refuse_atomically() -> Result<(), Error> {
    let f = Fixture::new()?;
    let plan = f.compile(&f.spec()?)?;
    let base = context(1);
    for value in [Value::Null, json!("true"), json!(1), json!([]), json!({})] {
        let source = json!({"class_uid":3002,"activity_id":1,"is_mfa":true,"is_remote":value});
        let raw = serde_json::to_vec(&source)?;
        let ctx = serde_json::to_vec(&base)?;
        assert!(plan.project(&raw, &ctx)?.candidate.is_none());
    }
    for source in [
        json!({"class_uid":9999,"activity_id":1,"is_mfa":true}),
        json!({"class_uid":3002,"activity_id":88,"is_mfa":true}),
        json!({"class_uid":3002,"activity_id":1,"metadata":{"version":"1.8.0"}}),
    ] {
        assert!(
            plan.project(&serde_json::to_vec(&source)?, &serde_json::to_vec(&base)?)?
                .candidate
                .is_none()
        );
    }
    let raw = br#"{"class_uid":3002,"activity_id":1,"is_mfa":true}"#;
    for event in [
        json!([]),
        json!([{"ecspect":{"authentication":{"mfa_used":true}}}, {}]),
        json!({"ecspect.authentication.mfa_used":true,"ecspect":{"authentication":{"mfa_used":true}}}),
    ] {
        let mut blocked = base.clone();
        blocked["event"] = event;
        let context = serde_json::to_vec(&blocked)?;
        let result = plan.project(raw, &context)?;
        assert!(result.candidate.is_none());
        assert_eq!(
            serde_json::to_value(result.report.refusal)?,
            "representation"
        );
    }
    for ctx in [
        json!({}),
        json!({"event":"blocked"}),
        json!({"event.ecspect.authentication.mfa_used":true}),
    ] {
        assert!(
            plan.project(raw, &serde_json::to_vec(&ctx)?)?
                .candidate
                .is_none()
        );
    }
    let mut conflict = base.clone();
    conflict["event"]["ecspect"]["authentication"]["mfa_used"] = json!(false);
    assert!(
        plan.project(raw, &serde_json::to_vec(&conflict)?)?
            .candidate
            .is_none()
    );
    conflict["event"]["ecspect"]["authentication"]["mfa_used"] = json!(true);
    assert!(
        plan.project(raw, &serde_json::to_vec(&conflict)?)?
            .candidate
            .is_some()
    );
    assert!(
        plan.project(
            br#"{"class_uid":3002,"activity_id":1}"#,
            &serde_json::to_vec(&conflict)?
        )?
        .candidate
        .is_none()
    );
    Ok(())
}

#[test]
fn raw_context_numbers_survive_and_validation_does_not_need_source_files() -> Result<(), Error> {
    let f = Fixture::new()?;
    let plan = f.compile(&f.spec()?)?;
    fs::remove_dir_all(&f.0)?;
    let source = br#"{"class_uid":3002,"activity_id":1,"is_mfa":false}"#;
    let context=br#"{"ecspect":{"class":"authentication","activity":"logon"},"user":{"name":"actor"},"service":{"name":"auth"},"opaque":{"big":9007199254740993,"decimal":1.0000000000000001}}"#;
    let result = plan.project(source, context)?;
    let candidate = result
        .candidate
        .ok_or_else(|| Error::Invalid("candidate missing".into()))?;
    assert!(candidate.contains("9007199254740993"));
    assert!(candidate.contains("1.0000000000000001"));
    assert_eq!(result.original, source);
    assert_eq!(result.context, context);
    Ok(())
}

#[test]
fn registry_loads_stable_ids_and_refuses_duplicate_or_escaping_entries() -> Result<(), Error> {
    let f = Fixture::new()?;
    let directory = f.0.join("correspondences/native");
    fs::create_dir(&directory)?;
    fs::write(directory.join("flags.ncl"), nickel(&f.spec()?)?)?;
    let entry = json!({"id":"ocsf.authentication.flags","file":"flags.ncl"});
    fs::write(
        directory.join("manifest.ncl"),
        nickel(&json!({"format_version":1,"entries":[entry]}))?,
    )?;
    let catalogue = Catalogue::load(&f.0)?;
    assert_eq!(
        ConversionPlan::load(&catalogue, "ocsf.authentication.flags")?
            .identity()
            .id,
        "ocsf.authentication.flags"
    );
    assert!(ConversionPlan::load(&catalogue, "unknown").is_err());
    for entries in [
        json!([entry, entry]),
        json!([{"id":"ocsf.authentication.flags","file":"../flags.ncl"}]),
        json!([{"id":"different","file":"flags.ncl"}]),
    ] {
        fs::write(
            directory.join("manifest.ncl"),
            nickel(&json!({"format_version":1,"entries":entries}))?,
        )?;
        assert!(ConversionPlan::load(&catalogue, "ocsf.authentication.flags").is_err());
    }
    Ok(())
}

#[test]
fn malformed_context_has_its_own_refusal_without_misdiagnosing_source() -> Result<(), Error> {
    let f = Fixture::new()?;
    let plan = f.compile(&f.spec()?)?;
    for context in [b"null".as_slice(), b"[]", b"false", b"42"] {
        let result = plan.project(br#"{"class_uid":3002,"activity_id":1}"#, context)?;
        assert!(result.candidate.is_none());
        assert_eq!(
            serde_json::to_value(result.report.refusal)?,
            "context_shape"
        );
    }
    Ok(())
}

#[test]
fn registry_rejects_aliases_bounds_symlinks_and_selected_identity_drift() -> Result<(), Error> {
    let f = Fixture::new()?;
    let directory = f.0.join("correspondences/native");
    fs::create_dir(&directory)?;
    fs::write(directory.join("flags.ncl"), nickel(&f.spec()?)?)?;
    let catalogue = Catalogue::load(&f.0)?;
    let id = "ocsf.authentication.flags";
    for file in [
        "./flags.ncl",
        "sub/../flags.ncl",
        "/flags.ncl",
        "flags.json",
        "manifest.ncl",
        "sub//flags.ncl",
    ] {
        fs::write(
            directory.join("manifest.ncl"),
            nickel(&json!({"format_version":1,"entries":[{"id":id,"file":file}]}))?,
        )?;
        assert!(ConversionPlan::load(&catalogue, id).is_err(), "{file}");
    }
    let manifest = nickel(&json!({"format_version":1,"entries":[{"id":id,"file":"flags.ncl"}]}))?;
    fs::write(directory.join("manifest.ncl"), &manifest)?;
    let mut drift = f.spec()?;
    drift["id"] = json!("other.identity");
    fs::write(directory.join("flags.ncl"), nickel(&drift)?)?;
    assert!(ConversionPlan::load(&catalogue, id).is_err());
    fs::write(directory.join("flags.ncl"), vec![b' '; 256 * 1024 + 1])?;
    assert!(ConversionPlan::load(&catalogue, id).is_err());
    fs::write(directory.join("manifest.ncl"), vec![b' '; 256 * 1024 + 1])?;
    assert!(ConversionPlan::load(&catalogue, id).is_err());
    #[cfg(unix)]
    {
        fs::write(directory.join("manifest.ncl"), manifest)?;
        fs::remove_file(directory.join("flags.ncl"))?;
        std::os::unix::fs::symlink(f.0.join("catalogue/flags.ncl"), directory.join("flags.ncl"))?;
        assert!(ConversionPlan::load(&catalogue, id).is_err());
    }
    Ok(())
}

#[test]
fn admission_refuses_source_type_pin_route_and_rule_drift() -> Result<(), Error> {
    let f = Fixture::new()?;
    let original = f.spec()?;
    let changes = [
        ("/source/class_uid", json!(3003)),
        ("/source/nickel_sha256", json!("0".repeat(64))),
        ("/source/version", json!("1.8.0")),
        ("/rules/0/source_field", json!("status_id")),
        ("/rules/0/target_path", json!("event.outcome")),
        ("/rules/0/meaning", json!("")),
        ("/rules/0/operation", json!("coerce_boolean")),
        ("/rules/0/operation", json!({"identity_boolean":null})),
        ("/routes/0/source_activities", json!([1, 1])),
        ("/routes/0/source_activities", json!([0])),
        ("/routes/0/source_activities", json!([88])),
        ("/rules/1/source_field", json!("is_mfa")),
        (
            "/rules/1/target_path",
            json!("event.ecspect.authentication.mfa_used"),
        ),
        ("/format_version", json!(2)),
    ];
    for (path, value) in changes {
        let mut spec = original.clone();
        *spec
            .pointer_mut(path)
            .ok_or_else(|| Error::Invalid("missing test pointer".into()))? = value;
        assert!(f.compile(&spec).is_err(), "drift accepted at {path}");
    }
    let catalogue = Catalogue::load(&f.0)?;
    assert!(ConversionPlan::compile(&catalogue, &vec![b' '; 256 * 1024 + 1]).is_err());
    assert!(ConversionPlan::compile(&catalogue, b"import \"flags.ncl\"").is_err());
    fs::write(f.0.join("reference/ocsf/1.9.0.ncl"), b"{}")?;
    assert!(f.compile(&original).is_err());
    Ok(())
}

#[test]
#[ignore = "explicit maintained catalogue campaign; reuses the active run"]
fn maintained_authentication_routes_and_full_expected_candidates() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plan = ConversionPlan::load(
        &Catalogue::load(&root)?,
        "ocsf.authentication.observation_flags",
    )?;
    let mut witnesses = Vec::new();
    for activity in [0, 1, 2, 3, 4, 5, 6, 7, 99] {
        let mut base = context(activity);
        base["@timestamp"] = json!("2026-11-20T12:00:00Z");
        base["event"] = json!({"kind":"event","dataset":"qualification.authentication","category":["authentication"]});
        if activity == 2 {
            let raw = br#"{"class_uid":3002,"activity_id":2}"#;
            let context = serde_json::to_vec(&base)?;
            let missing = plan.project(raw, &context)?;
            assert_eq!(
                serde_json::to_value(missing.report.refusal)?,
                "target_invalid"
            );
            // The session base class requires a target principal, independently
            // supplied by the caller; the projection must not invent/duplicate it.
            base["user"] = json!({"target":{"name":"independently-qualified-session-subject"}});
        }
        if matches!(activity, 0 | 99) {
            let raw = serde_json::to_vec(&json!({"class_uid":3002,"activity_id":activity}))?;
            let context = serde_json::to_vec(&base)?;
            let missing = plan.project(&raw, &context)?;
            assert_eq!(
                serde_json::to_value(missing.report.refusal)?,
                "target_invalid"
            );
            base["ecspect"]["normalization"]["unmapped"] = json!([{
                "source_field":"activity_id",
                "reason":if activity == 0 {"unknown_value"} else {"unsupported"}
            }]);
        }
        for pattern in 0..81_u32 {
            let mut digits = pattern;
            let mut source = json!({"class_uid":3002,"activity_id":activity});
            let mut expected = base.clone();
            for (field, target) in FLAGS {
                let state = digits % 3;
                digits /= 3;
                if state > 0 {
                    source[field] = json!(state == 2);
                    expected["event"]["ecspect"]["authentication"][target] = json!(state == 2);
                }
            }
            let raw = serde_json::to_vec(&source)?;
            let context = serde_json::to_vec(&base)?;
            let result = plan.project(&raw, &context)?;
            let candidate = result.candidate.as_ref().ok_or_else(|| {
                Error::Invalid(format!(
                    "activity {activity}, pattern {pattern}: {:?}",
                    result.report
                ))
            })?;
            assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
            if matches!(pattern, 0 | 40 | 80) {
                witnesses.push(json!({"source":source,"context":base,"expected":expected,"candidate":serde_json::from_str::<Value>(candidate)?,"report":result.report}));
            }
        }
        for field in FLAGS.map(|(field, _)| field) {
            for invalid in [Value::Null, json!("true"), json!(1), json!([])] {
                let mut source = json!({"class_uid":3002,"activity_id":activity});
                source[field] = invalid;
                let raw = serde_json::to_vec(&source)?;
                let context = serde_json::to_vec(&base)?;
                let result = plan.project(&raw, &context)?;
                assert!(result.candidate.is_none());
                assert_eq!(serde_json::to_value(result.report.refusal)?, "source_value");
            }
        }
    }
    let output = env::var_os("ECSPECT_CONVERSION_WITNESS")
        .ok_or_else(|| Error::Invalid("witness output required for explicit campaign".into()))?;
    fs::write(
        output,
        serde_json::to_vec(
            &json!({"identity":plan.identity(),"accepted_cases":729,"refused_flag_cases":144,"witnesses":witnesses}),
        )?,
    )?;
    Ok(())
}

#[test]
fn review_rejects_stale_target_ownership_from_a_cached_catalogue() -> Result<(), Error> {
    let f = Fixture::new()?;
    let spec = nickel(&f.spec()?)?;
    let cached = Catalogue::load(&f.0)?;
    let path = f.0.join("catalogue/manifest.ncl");
    let original = fs::read_to_string(&path)?;
    assert!(original.contains("objects/flags"));
    fs::write(
        &path,
        original.replace("objects/flags", "objects/renamed_flags"),
    )?;
    assert!(ConversionPlan::compile(&cached, spec.as_bytes()).is_err());
    Ok(())
}

#[test]
fn review_refuses_dotted_version_aliases_even_when_equal() -> Result<(), Error> {
    let f = Fixture::new()?;
    let plan = f.compile(&f.spec()?)?;
    let context = serde_json::to_vec(&context(1))?;
    for source in [
        json!({"class_uid":3002,"activity_id":1,"metadata.version":"1.8.0"}),
        json!({"class_uid":3002,"activity_id":1,"metadata.version":"1.8.0","metadata":{"version":"1.9.0"}}),
        json!({"class_uid":3002,"activity_id":1,"metadata.version":"1.9.0","metadata":{"version":"1.9.0"}}),
    ] {
        let raw = serde_json::to_vec(&source)?;
        let result = plan.project(&raw, &context)?;
        assert!(result.candidate.is_none());
        assert_eq!(
            serde_json::to_value(result.report.refusal)?,
            "source_header"
        );
    }
    Ok(())
}

#[test]
fn review_reports_source_inventory_before_context_refusal_or_marks_it_unavailable()
-> Result<(), Error> {
    let f = Fixture::new()?;
    let plan = f.compile(&f.spec()?)?;
    let raw = br#"{"class_uid":3002,"activity_id":1,"user":{"name":"source-user"},"not_a_known_attribute":"payload"}"#;
    let result = plan.project(raw, b"[]")?;
    assert!(result.candidate.is_none());
    assert_eq!(result.report.unconverted_source_attributes, ["user"]);
    assert_eq!(result.report.unrecognized_source_key_count, 1);
    assert_eq!(
        serde_json::to_value(result.report)?["source_inventory_available"],
        true
    );
    let result = plan.project(br#"{"class_uid":9999,"activity_id":1,"user":{}}"#, b"{}")?;
    assert_eq!(
        serde_json::to_value(result.report)?["source_inventory_available"],
        false
    );
    Ok(())
}

#[path = "conversion/raw_fingerprint.rs"]
mod raw_fingerprint;

#[path = "conversion/reported_status_code.rs"]
mod reported_status_code;

#[path = "conversion/compliance_code.rs"]
mod compliance_code;

#[path = "conversion/span_code.rs"]
mod span_code;

#[path = "conversion/uid_pair.rs"]
mod uid_pair;

#[path = "conversion/uid_array.rs"]
mod uid_array;

#[path = "conversion/object_stage_composition.rs"]
mod object_stage_composition;

#[path = "conversion/osint_enriched_associations.rs"]
mod osint_enriched_associations;

#[path = "conversion/object_text.rs"]
mod object_text;

#[path = "conversion/known_zero.rs"]
mod known_zero;

#[path = "conversion/known_zero_associated.rs"]
mod known_zero_associated;

#[path = "conversion/root_reference_text.rs"]
mod root_reference_text;

#[path = "conversion/geographic.rs"]
mod geographic;

#[path = "conversion/geographic_singleton.rs"]
mod geographic_singleton;
