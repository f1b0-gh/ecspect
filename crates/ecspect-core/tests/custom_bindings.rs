use ecspect_core::{Error, compatibility::Compatibility, model::definitions::ObjectDef};
use serde_json::json;
use std::collections::BTreeMap;

#[test]
fn custom_paths_bind_the_declared_role_and_entity_without_copying_native_facts() -> Result<(), Error>
{
    let checker = Compatibility::load()?;
    for (entity, role, path, code) in [
        ("context", "target", "ecspect.target.context.note", None),
        (
            "context",
            "target",
            "ecspect.actor.context.note",
            Some("I5"),
        ),
        ("context", "target", "ecspect.target.other.note", Some("I5")),
        ("user", "actor", "ecspect.actor.user.name", Some("I2")),
        ("user", "target", "ecspect.target.user.id", Some("I2")),
        ("account", "target", "user.ecspect.account.risk", Some("I2")),
        ("agent", "target", "gen_ai.agent.version", None),
        (
            "observation",
            "target",
            "gen_ai.agent.ecspect.observation.version",
            Some("I2"),
        ),
        (
            "identity",
            "target",
            "source.ecspect.identity.native_ref",
            None,
        ),
        (
            "other",
            "target",
            "source.ecspect.identity.native_ref",
            Some("I5"),
        ),
        (
            "unmapped",
            "target",
            "ecspect.normalization.unmapped.note",
            None,
        ),
    ] {
        let object: ObjectDef = serde_json::from_value(
            json!({"name":"candidate","instantiated_as":entity,"roles":[role],"fields":[{"path":path,"type":"keyword"}]}),
        )?;
        let findings =
            checker.check_objects(&BTreeMap::from([("objects/candidate".into(), object)]));
        if let Some(code) = code {
            assert!(
                findings.iter().any(|f| f.code == code
                    && f.subject == path
                    && f.definition.as_deref() == Some("objects/candidate")),
                "{path}: {findings:?}"
            );
        } else {
            assert!(findings.is_empty(), "{path}: {findings:?}");
        }
    }
    Ok(())
}
