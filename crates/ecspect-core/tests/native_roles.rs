use ecspect_core::{Error, catalogue::Kind, compatibility::Compatibility, model};
use serde_json::json;

#[test]
fn native_reuse_must_match_entity_and_role() -> Result<(), Error> {
    let checker = Compatibility::load()?;
    for (entity, role, path, permitted) in [
        ("user", "actor", "user.name", true),
        ("user", "actor", "user.target.name", false),
        ("user", "target", "user.name", false),
        ("user", "effective", "user.effective.id", true),
        ("process", "actor", "process.parent.pid", false),
        ("process", "parent", "process.parent.pid", true),
        ("host", "actor", "host.target.id", false),
        ("host", "target", "host.target.id", true),
        ("contextual_user", "target", "source.user.name", true),
        (
            "contextual_user",
            "target",
            "user.changes.risk.static_score",
            true,
        ),
        ("contextual_user", "target", "user.target.name", false),
        ("inventory_process", "target", "process.parent.pid", true),
        ("inventory_process", "target", "process.parent.args", false),
        ("api", "target", "error.message", true),
        ("container", "actor", "container.id", true),
        ("container", "target", "container.id", true),
        ("invented_entity", "target", "user.name", false),
        ("user", "actor", "user.nonexistent", false),
        ("user", "actor", "user.group", false),
        ("process", "actor", "process.name.text", false),
    ] {
        let value = json!({"name":"candidate","instantiated_as":entity,"roles":[role],"ecs_fields":{role:[path]}});
        let definition = model::decode(Kind::NativeObject, value)?;
        let findings = checker.check_definition("objects/native/candidate", &definition)?;
        assert_eq!(
            findings.is_empty(),
            permitted,
            "{entity}/{role}/{path}: {findings:?}"
        );
        if !permitted {
            assert!(findings.iter().any(|f| f.code == "I2"
                && f.subject == path
                && f.definition.as_deref() == Some("objects/native/candidate")));
        }
    }
    Ok(())
}
