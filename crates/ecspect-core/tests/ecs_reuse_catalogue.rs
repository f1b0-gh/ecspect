//! Nickel composition remains checked independently by the compiled ECS authority.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    ecs::EcsReference,
    model::{Definition, definitions::ObjectDef},
    validation::SchemaCompiler,
};
use serde_json::json;
use std::{collections::BTreeMap, path::PathBuf};

#[test]
fn nickel_reuse_preserves_native_types_and_validates_event_values() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let ecs = EcsReference::load()?;
    let mut objects = BTreeMap::<String, ObjectDef>::new();
    for (owner, branch, leaves) in [
        ("whois", "as", vec!["number", "organization.name"]),
        (
            "domain_contact",
            "geo",
            vec![
                "city_name",
                "continent_name",
                "country_iso_code",
                "location",
                "postal_code",
                "region_iso_code",
            ],
        ),
    ] {
        let id = format!("objects/extensions/{owner}_metadata");
        let Definition::ExtensionObject(object) = catalogue.typed_definition(&id)? else {
            return Err(Error::Invalid("expected extension object".into()));
        };
        for leaf in leaves {
            let path = format!("entity.target.ecspect.{owner}.{branch}.{leaf}");
            let source = format!("threat.indicator.{branch}.{leaf}");
            let field = object
                .fields
                .iter()
                .find(|field| field.path == path)
                .ok_or_else(|| {
                    Error::Invalid(format!("missing ECS-derived catalogue field: {path}"))
                })?;
            assert_eq!(field.ecs_reuse.as_deref(), Some(source.as_str()));
            assert_eq!(Some(field.kind.as_str()), ecs.field_type(&source));
            assert_eq!(
                ecs.field_type(&path),
                None,
                "extension must not impersonate a native ECS path"
            );
        }
        objects.insert(id, object);
    }
    let compiler = SchemaCompiler::new(objects)?;
    let plan = compiler.compile_event(serde_json::from_value(json!({
        "class":"reuse_probe","domain":"network","compatible_event_category":["network"],
        "activities":[{"name":"observe"}],
        "schema":{"format_version":1,"fields":{
            "entity.target.ecspect.whois.as.number":{"cardinality":"scalar","required":true},
            "entity.target.ecspect.domain_contact.geo.location":{"cardinality":"scalar","required":true}
        }}
    }))?)?;
    for (number, location, accepted) in [
        ("9007199254740993", "[2.000000000000000001,48]", true),
        ("9223372036854775807", "[180,90]", true),
        ("9.007199254740993e15", r#"{"lon":2,"lat":48}"#, true),
        ("9223372036854775808", "[2,48]", false),
        ("1.5", "[2,48]", false),
        (r#""42""#, "[2,48]", false),
        ("42", "[180.000000000000000001,0]", false),
        ("42", "[[2,48]]", false),
        ("42", "null", false),
    ] {
        let raw = r#"{"ecspect":{"class":"reuse_probe","activity":"observe"},"entity":{"target":{"ecspect":{"whois":{"as":{"number":NUMBER}},"domain_contact":{"geo":{"location":LOCATION}}}}}}"#
            .replace("NUMBER", number).replace("LOCATION", location);
        let diagnostics = plan.validate_raw(raw.as_bytes())?;
        assert_eq!(diagnostics.is_empty(), accepted, "{raw}: {diagnostics:?}");
    }
    Ok(())
}
