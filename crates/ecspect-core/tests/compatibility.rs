use ecspect_core::{Error, compatibility::Compatibility};
use std::collections::BTreeMap;
fn fields(values: &[(&str, &str)]) -> BTreeMap<String, String> {
    values
        .iter()
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect()
}
#[test]
fn native_types_namespaces_and_scalar_parents_are_protected() -> Result<(), Error> {
    let checker = Compatibility::load()?;
    for valid in [
        fields(&[
            ("source.ip", "ip"),
            ("source", "object"),
            ("process.name.text", "match_only_text"),
        ]),
        fields(&[
            ("ecspect.target.audit.flag", "boolean"),
            ("user.ecspect.context.id", "keyword"),
        ]),
        fields(&[
            ("file.hash.sha3_256", "keyword"),
            ("k8s.pod.uid", "keyword"),
        ]),
        fields(&[
            ("ecspect.normalization", "nested"),
            ("ecspect.normalization.unmapped.note", "text"),
        ]),
    ] {
        assert!(checker.check_types(&valid).is_empty(), "{valid:?}");
    }
    for (candidate, code) in [
        (fields(&[("source.ip", "keyword")]), "I2"),
        (fields(&[("source", "nested")]), "I2"),
        (fields(&[("vendor.id", "keyword")]), "I1"),
        (fields(&[("source.fake", "keyword")]), "I2"),
        (fields(&[("user.ecspectual.id", "keyword")]), "I2"),
        (fields(&[("file.hash.sha3_256", "long")]), "T1"),
        (fields(&[("k8s.pod.uid", "long")]), "T1"),
        (fields(&[("ecspect.x", "unsigned_magic")]), "T1"),
        (
            fields(&[("ecspect.x", "keyword"), ("ecspect.x.child", "long")]),
            "I2",
        ),
        (fields(&[("source.ip.child", "keyword")]), "I2"),
        (fields(&[("ecspect..x", "keyword")]), "I1"),
        (fields(&[]), "T1"),
    ] {
        let findings = checker.check_types(&candidate);
        assert!(
            findings.iter().any(|f| f.code == code),
            "missing {code} for {candidate:?}: {findings:?}"
        );
    }
    Ok(())
}

#[test]
fn class_and_object_metadata_have_localized_diagnostics() -> Result<(), Error> {
    use ecspect_core::{catalogue::Kind, model};
    use serde_json::json;
    let checker = Compatibility::load()?;
    let event = json!({"class":"authentication","domain":"identity","compatible_event_category":["authentication"],"activities":[{"name":"logon"}]});
    assert!(
        checker
            .check_definition(
                "events/authentication",
                &model::decode(Kind::Event, event.clone())?
            )?
            .is_empty()
    );
    for (key, value, code) in [
        ("class", json!("BadName"), "V2"),
        ("domain", json!("magic"), "D1"),
        ("compatible_event_category", json!([]), "I4"),
        ("compatible_event_category", json!(["not_ecs"]), "I4"),
        (
            "activities",
            json!([{"name":"logon"},{"name":"logon"}]),
            "V1",
        ),
    ] {
        let mut candidate = event.clone();
        candidate[key] = value;
        let findings = checker.check_definition(
            "events/authentication",
            &model::decode(Kind::Event, candidate)?,
        )?;
        assert!(findings.iter().any(|f|f.code==code && f.definition.as_deref()==Some("events/authentication")),"{key}: {findings:?}");
    }
    let object = json!({"name":"ecs_user","instantiated_as":"user","roles":["actor"],"state_graph":true,"identity_fields":{"actor":"user.id"},"ecs_fields":{"actor":["user.id","user.name"]}});
    assert!(
        checker
            .check_definition(
                "objects/native/user",
                &model::decode(Kind::NativeObject, object.clone())?
            )?
            .is_empty()
    );
    for (key, value, code) in [
        ("roles", json!(["unknown"]), "I5"),
        ("identity_fields", json!({}), "I6"),
        ("ecs_fields", json!({"actor":["user.nonexistent"]}), "I2"),
        ("name", json!("BadName"), "O1"),
    ] {
        let mut candidate = object.clone();
        candidate[key] = value;
        assert!(
            checker
                .check_definition(
                    "objects/native/user",
                    &model::decode(Kind::NativeObject, candidate)?
                )?
                .iter()
                .any(|f| f.code == code)
        );
    }
    let extension = json!({"name":"context","instantiated_as":"context","roles":["target"],"fields":[{"path":"ecspect.target.context.note","type":"wildcard","substring_searchable":true}]});
    assert!(
        checker
            .check_definition(
                "objects/extensions/context",
                &model::decode(Kind::ExtensionObject, extension.clone())?
            )?
            .is_empty()
    );
    for (key, value, code) in [
        ("type", json!("keyword"), "I7"),
        ("allowed_values", json!(["a"]), "T2"),
        ("path", json!("user.name"), "I1"),
    ] {
        let mut candidate = extension.clone();
        candidate["fields"][0][key] = value;
        assert!(
            checker
                .check_definition(
                    "objects/extensions/context",
                    &model::decode(Kind::ExtensionObject, candidate)?
                )?
                .iter()
                .any(|f| f.code == code)
        );
    }
    let record = model::decode(
        Kind::Record,
        json!({"record":"r","schema":{"format_version":1}}),
    )?;
    assert!(checker.check_definition("records/r", &record).is_err());
    Ok(())
}
