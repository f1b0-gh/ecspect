use ecspect_core::{Error, catalogue::Kind, model};
use serde_json::{Value, json};

fn event() -> Value {
    json!({"class":"authentication","domain":"identity","activities":[{"name":"logon"}],
        "schema":{"format_version":1,"fields":{
            "user.name":{"required":true,"cardinality":"scalar","min_length":1},
            "related.user":{"cardinality":"array","min_items":1,"max_items":8}},
        "dependent_any_of":{"user.name":[["host.id"],["host.name"]]},
        "variant":{"field":"event.outcome","cases":{"success":{"fields":{"source.ip":{"required":true}}},"failure":{"forbidden":["session.id"]}}}}})
}
#[test]
fn decodes_native_schema_without_losing_nested_rules() -> Result<(), Error> {
    let definition = model::decode(Kind::Event, event())?;
    let schema = definition
        .schema()
        .ok_or_else(|| Error::Invalid("missing schema".into()))?;
    assert_eq!(
        schema.fields.get("user.name").and_then(|r| r.min_length),
        Some(1)
    );
    assert_eq!(
        schema.dependent_any_of.get("user.name").map(Vec::len),
        Some(2)
    );
    assert!(
        schema
            .variant
            .as_ref()
            .is_some_and(|v| v.cases.contains_key("success"))
    );
    model::decode(
        Kind::Record,
        json!({"record":"sample","schema":{"format_version":1,"fields":{"user.id":{"required":true}},"record_references":{"actor":{"source":"ecspect.actor.user.reference","target":"user"}}}}),
    )?;
    model::decode(
        Kind::NativeObject,
        json!({"name":"ecs_user","instantiated_as":"user","roles":["actor"],"ecs_fields":{"actor":["user.id"]}}),
    )?;
    Ok(())
}
#[test]
fn refuses_unknown_rules_and_explicit_nulls_at_each_level() -> Result<(), Error> {
    for (pointer, value) in [
        ("/schema/fields/user.name", json!({"requried":true})),
        ("/schema/variant/cases/success", json!({"fieldz":{}})),
        ("/schema/variant", Value::Null),
        ("/schema/record_references", Value::Null),
        ("/schema/fields/user.name", json!({"cardinality":"unknown"})),
        ("/schema/fields/user.name", json!({"minimum":null})),
    ] {
        let mut bad = event();
        if pointer == "/schema/record_references" {
            bad["schema"]["record_references"] = value;
        } else if let Some(slot) = bad.pointer_mut(pointer) {
            *slot = value;
        } else {
            return Err(Error::Invalid(format!("invalid test pointer {pointer}")));
        }
        assert!(
            model::decode(Kind::Event, bad).is_err(),
            "accepted {pointer}"
        );
    }
    let mut bad = event();
    bad["misspelled"] = json!(true);
    assert!(model::decode(Kind::Event, bad).is_err());
    assert!(model::decode(Kind::Record, event()).is_err());
    Ok(())
}

#[test]
fn tree_descent_and_reference_options_are_strict() -> Result<(), Error> {
    let base = json!({"class":"tree","domain":"test","schema":{"format_version":1,
        "record_trees":{"tree":{"nodes":{"root":"process","variant":"node"},"roots":["root"],"children":"children"}},
        "record_references":{"ref":{"source":"process.parent","target":"process"}}}});
    model::decode(Kind::Event, base.clone())?;
    for value in [json!([]), Value::Null] {
        let mut bad = base.clone();
        bad["schema"]["record_trees"]["tree"]["nodes"]["descend"] = value;
        assert!(
            model::decode(Kind::Event, bad).is_err(),
            "explicit empty/null descent accepted"
        );
    }
    let mut bad = base;
    bad["schema"]["record_references"]["ref"]["target_geo_point"] = Value::Null;
    assert!(model::decode(Kind::Event, bad).is_err());
    Ok(())
}

#[test]
fn unit_enums_require_strings_instead_of_external_tags() -> Result<(), Error> {
    fn check<T: serde::de::DeserializeOwned>(values: &[&str]) -> Result<(), Error> {
        for value in values {
            let _: T = serde_json::from_value(json!(value))?;
            assert!(
                serde_json::from_value::<T>(json!({*value:null})).is_err(),
                "accepted enum object for {value}"
            );
        }
        Ok(())
    }
    use model::{definitions::*, fields::*, relations::*};
    check::<Cardinality>(&["native", "scalar", "array", "scalar_or_array"])?;
    check::<DateEncoding>(&["epoch_millis"])?;
    check::<RawType>(&["long", "keyword", "object", "json"])?;
    check::<LexicalPattern>(&[
        "uuid",
        "x509_serial",
        "ocsf_email",
        "ocsf_datetime",
        "ocsf_mac",
        "ocsf_ip",
        "ocsf_bytestring",
        "integer_decimal",
        "long_decimal",
        "nonnegative_integer_decimal",
        "json_number",
        "json_object_prefix",
        "environment_binding",
        "data_stream_namespace",
    ])?;
    check::<KeywordKind>(&["string", "uuid", "long_decimal"])?;
    check::<ValueType>(&["string", "number", "date_text", "boolean", "json"])?;
    check::<ValueLexical>(&[
        "uuid",
        "integer_decimal",
        "long_decimal",
        "ocsf_email",
        "canonical_mac48",
        "ipv6_address",
        "algorithm_prefixed_hash",
    ])?;
    check::<NumericPredicate>(&["exact_float32_integer"])?;
    check::<DictionarySelection>(&["keys", "values"])?;
    check::<NativeGeoPointRepresentation>(&["coordinates_2", "numeric_point", "geohash"])?;
    check::<Selection>(&["untagged_field"])?;
    check::<SemanticRole>(&["actor", "target", "subject"])?;
    check::<Nature>(&["request", "succeeded", "failed", "observed_state"])?;
    // This representation is genuinely tagged and must stay supported.
    let _: Within = serde_json::from_value(json!({"kind":"source_root"}))?;
    Ok(())
}

#[test]
fn field_description_preserves_authored_text_without_becoming_a_value_constraint()
-> Result<(), Error> {
    let text = "Code rapporté par la source.\nPreserve 00403; do not infer failure.";
    let field: model::definitions::FieldDef = serde_json::from_value(json!({
        "path":"event.ecspect.result.status_code","type":"keyword","description":text
    }))?;
    let encoded = serde_json::to_value(field)?;
    assert_eq!(encoded["description"], text);
    assert_eq!(encoded["type"], "keyword");
    assert_eq!(encoded["allowed_values"], json!([]));
    assert_eq!(encoded["deprecated"], false);
    Ok(())
}

#[test]
fn field_description_absence_keeps_the_existing_serialized_shape() -> Result<(), Error> {
    let field: model::definitions::FieldDef = serde_json::from_value(json!({
        "path":"event.ecspect.result.status_code","type":"keyword"
    }))?;
    assert_eq!(
        serde_json::to_value(field)?,
        json!({
            "path":"event.ecspect.result.status_code","type":"keyword",
            "deprecated":false,"allowed_values":[],"substring_searchable":false
        })
    );
    Ok(())
}

#[test]
fn field_description_refuses_null_non_text_and_blank_metadata() {
    for description in [
        Value::Null,
        json!(true),
        json!(42),
        json!([]),
        json!({}),
        json!(""),
        json!(" \n\t"),
    ] {
        assert!(
            serde_json::from_value::<model::definitions::FieldDef>(json!({
                "path":"event.ecspect.result.status_code","type":"keyword","description":description
            }))
            .is_err(),
            "accepted invalid description: {description}"
        );
    }
}
