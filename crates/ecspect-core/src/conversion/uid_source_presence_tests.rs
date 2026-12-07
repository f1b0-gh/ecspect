//! Tests for the source presence compiler used by UID pair projections.
use super::*;
use serde_json::json;

#[test]
fn projection_checks_decimal_arrays_inside_recursive_user_objects() -> Result<(), Error> {
    let reference = json!({"objects":{
        "user":{
            "attributes":{
                "uid":{"type":"string_t","requirement":"optional"},
                "ldap_person":{"type":"object_t","object_type":"ldap_person","requirement":"optional"}
            },
            "constraints":{"at_least_one":["uid"]}
        },
        "ldap_person":{"attributes":{
            "user":{"type":"object_t","object_type":"user","requirement":"optional"},
            "coordinates":{"type":"float_t","is_array":true,"requirement":"optional"}
        }}
    }});
    let plan = Plan::compile_projection(&reference, "user", &[])?;
    let valid = RawDocument::parse(
        br#"{"uid":"root","ldap_person":{"coordinates":[-73.983,40.719],"user":{"uid":"nested"}}}"#,
    )?;
    plan.validate(valid.root())?;
    for bytes in [
        br#"{"uid":"root","ldap_person":{"coordinates":[-73.983,"40.719"]}}"#.as_slice(),
        br#"{"uid":"root","ldap_person":{"coordinates":[null]}}"#,
        br#"{"uid":"root","ldap_person":{"user":{}}}"#,
    ] {
        let unknown = RawDocument::parse(bytes)?;
        assert!(plan.validate(unknown.root()).is_err());
    }
    let mut nested = json!({"uid":"leaf"});
    for _ in 0..(OBJECT_DEPTH_LIMIT / 2) {
        nested = json!({"uid":"parent","ldap_person":{"user":nested}});
    }
    let bytes = serde_json::to_vec(&nested)?;
    let beyond_limit = RawDocument::parse(&bytes)?;
    assert!(plan.validate(beyond_limit.root()).is_err());
    Ok(())
}

fn objects() -> Value {
    json!({
        "message_context":{"attributes":{
            "uid":{"type":"string_t","requirement":"recommended"},
            "uid_numeric":{"type":"long_t","requirement":"optional"},
            "application":{"type":"object_t","object_type":"application","requirement":"recommended"},
            "service":{"type":"object_t","object_type":"service","requirement":"recommended"}
        },"constraints":{"at_least_one":["application","service"]}},
        "application":{"attributes":{
            "name":{"type":"string_t","requirement":"recommended"},
            "uid":{"type":"string_t","requirement":"recommended"}
        },"constraints":{"at_least_one":["uid","name"]}},
        "service":{"attributes":{
            "name":{"type":"string_t","requirement":"recommended"},
            "uid":{"type":"string_t","requirement":"recommended"}
        },"constraints":{"at_least_one":["name","uid"]}}
    })
}

#[test]
fn object_presence_requires_the_companions_own_constraints() -> Result<(), Error> {
    let plan = Plan::compile(&objects(), "message_context", &["uid", "uid_numeric"])?;
    for input in [
        r#"{"application":{"name":"agent"}}"#,
        r#"{"service":{"uid":"svc-1"}}"#,
        r#"{"application":{"uid":""},"service":{"name":""}}"#,
    ] {
        let doc = RawDocument::parse(input.as_bytes())?;
        assert!(plan.validate(doc.root()).is_ok());
    }
    for input in [
        r#"{}"#,
        r#"{"application":{}}"#,
        r#"{"application":null}"#,
        r#"{"application":[]}"#,
        r#"{"application":{"name":4}}"#,
        r#"{"application":{"name":"a"},"service":{}}"#,
        r#"{"application":{"name":"a","uid":null}}"#,
    ] {
        let doc = RawDocument::parse(input.as_bytes())?;
        assert!(plan.validate(doc.root()).is_err(), "{input}");
    }
    Ok(())
}

#[test]
fn required_fields_do_not_require_unrelated_optional_members() -> Result<(), Error> {
    let source = json!({"extension":{"attributes":{
        "uid":{"type":"string_t","requirement":"recommended"},"uid_numeric":{"type":"long_t","requirement":"optional"},
        "name":{"type":"string_t","requirement":"recommended"},"version":{"type":"string_t","requirement":"required"},
        "unrelated":{"type":"long_t","requirement":"optional"}
    },"constraints":{"at_least_one":["name","uid"]}}});
    let plan = Plan::compile(&source, "extension", &["uid", "uid_numeric"])?;
    for input in [
        r#"{"name":"n","version":""}"#,
        r#"{"uid":"u","version":"1","unrelated":"not validated by this plan"}"#,
    ] {
        let doc = RawDocument::parse(input.as_bytes())?;
        assert!(plan.validate(doc.root()).is_ok());
    }
    for input in [
        r#"{"name":"n"}"#,
        r#"{"name":"n","version":null}"#,
        r#"{"version":"1"}"#,
    ] {
        let doc = RawDocument::parse(input.as_bytes())?;
        assert!(plan.validate(doc.root()).is_err());
    }
    let contract = plan.describe();
    assert_eq!(
        contract["scope"],
        "required_and_presence_constraint_members_only"
    );
    assert_eq!(contract["fields"]["version"]["required"], true);
    assert!(contract["fields"].get("unrelated").is_none());
    Ok(())
}

#[test]
fn unsupported_constraints_domains_arrays_and_recursive_definitions_are_refused()
-> Result<(), Error> {
    for constraints in [
        json!({"at_least_one":[]}),
        json!({"at_least_one":["application","application"]}),
        json!({"at_least_one":["missing"]}),
        json!({"just_one":[]}),
        json!({"just_one":["application","application"]}),
        json!({"just_one":["missing"]}),
        json!({"unsupported":["application","service"]}),
        json!(null),
    ] {
        let mut source = objects();
        source["message_context"]["constraints"] = constraints;
        assert!(Plan::compile(&source, "message_context", &[]).is_err());
    }
    let mut source = objects();
    source["message_context"]["constraints"] = json!({"just_one":["application","service"]});
    let plan = Plan::compile(&source, "message_context", &[])?;
    for (input, valid) in [
        (r#"{}"#, false),
        (r#"{"application":{"uid":"app"}}"#, true),
        (r#"{"service":{"uid":"svc"}}"#, true),
        (
            r#"{"application":{"uid":"app"},"service":{"uid":"svc"}}"#,
            false,
        ),
    ] {
        let doc = RawDocument::parse(input.as_bytes())?;
        assert_eq!(plan.validate(doc.root()).is_ok(), valid, "{input}");
    }
    for attr in [
        json!({"type":"object_t","object_type":"missing","requirement":"required"}),
        json!({"type":"string_t","requirement":"required","is_array":true}),
        json!({"type":"string_t","requirement":"required","enum":{"1":{}}}),
        json!({"type":"long_t","requirement":"required"}),
    ] {
        let mut source = objects();
        source["message_context"]["attributes"]["application"] = attr;
        assert!(Plan::compile(&source, "message_context", &[]).is_err());
    }
    let mut source = objects();
    source["application"]["attributes"]["loop"] =
        json!({"type":"object_t","object_type":"message_context","requirement":"required"});
    assert!(Plan::compile(&source, "message_context", &[]).is_err());
    Ok(())
}

#[test]
fn compiled_depth_and_total_field_budgets_are_inclusive() -> Result<(), Error> {
    let chain = |depth: usize| {
        let mut source = json!({});
        for index in 0..depth {
            source[format!("node_{index}")] = if index + 1 == depth {
                json!({"attributes":{"value":{"type":"string_t","requirement":"required"}}})
            } else {
                json!({"attributes":{"child":{"type":"object_t","object_type":format!("node_{}",index+1),"requirement":"required"}}})
            };
        }
        source
    };
    assert!(Plan::compile(&chain(32), "node_0", &[]).is_ok());
    assert!(Plan::compile(&chain(33), "node_0", &[]).is_err());
    let tree = |extra: bool| {
        let mut source = json!({"root":{"attributes":{}},"leaf":{"attributes":{}}});
        for i in 0..63 {
            source["leaf"]["attributes"][format!("f_{i}")] =
                json!({"type":"string_t","requirement":"required"});
        }
        for i in 0..4 {
            source["root"]["attributes"][format!("child_{i}")] =
                json!({"type":"object_t","object_type":"leaf","requirement":"required"});
        }
        if extra {
            source["root"]["attributes"]["extra"] =
                json!({"type":"string_t","requirement":"required"});
        }
        source
    };
    assert!(Plan::compile(&tree(false), "root", &[]).is_ok()); // 4 + 4 * 63 = 256
    assert!(Plan::compile(&tree(true), "root", &[]).is_err());
    Ok(())
}

#[test]
fn required_boolean_preserves_false_and_refuses_missing_or_coerced_values() -> Result<(), Error> {
    let objects =
        json!({"config":{"attributes":{"enabled":{"type":"boolean_t","requirement":"required"}}}});
    let plan = Plan::compile(&objects, "config", &[])?;
    for input in [r#"{"enabled":true}"#, r#"{"enabled":false}"#] {
        assert!(
            plan.validate(RawDocument::parse(input.as_bytes())?.root())
                .is_ok()
        );
    }
    for input in [
        r#"{}"#,
        r#"{"enabled":null}"#,
        r#"{"enabled":0}"#,
        r#"{"enabled":"false"}"#,
        r#"{"enabled":[]}"#,
        r#"{"enabled":{}}"#,
    ] {
        assert!(
            plan.validate(RawDocument::parse(input.as_bytes())?.root())
                .is_err()
        );
    }
    assert_eq!(
        plan.describe()["fields"]["enabled"]["type"],
        json!("boolean")
    );
    Ok(())
}
#[test]
fn optional_boolean_presence_counts_false_and_refuses_invalid_companions() -> Result<(), Error> {
    let objects = json!({"config":{"attributes":{
        "users":{"type":"boolean_t","requirement":"optional"},"groups":{"type":"boolean_t","requirement":"optional"}
    },"constraints":{"at_least_one":["users","groups"]}}});
    let plan = Plan::compile(&objects, "config", &[])?;
    for input in [
        r#"{"users":false}"#,
        r#"{"groups":false}"#,
        r#"{"users":true,"groups":false}"#,
    ] {
        assert!(
            plan.validate(RawDocument::parse(input.as_bytes())?.root())
                .is_ok()
        );
    }
    for input in [
        r#"{}"#,
        r#"{"users":null,"groups":true}"#,
        r#"{"users":"false"}"#,
        r#"{"groups":[false]}"#,
    ] {
        assert!(
            plan.validate(RawDocument::parse(input.as_bytes())?.root())
                .is_err()
        );
    }
    for delta in [
        json!({"is_array":true}),
        json!({"enum":{"0":{"caption":"No"}}}),
    ] {
        let mut changed = objects.clone();
        changed["config"]["attributes"]["users"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("fixture attribute missing".into()))?
            .extend(
                delta
                    .as_object()
                    .ok_or_else(|| Error::Invalid("fixture delta missing".into()))?
                    .clone(),
            );
        assert!(Plan::compile(&changed, "config", &[]).is_err());
    }
    Ok(())
}

#[test]
fn explicit_text_collections_resolve_aliases_and_check_every_element() -> Result<(), Error> {
    let reference = json!({
        "objects":{"email":{"attributes":{
            "from":{"type":"email_t","requirement":"recommended"},
            "to":{"type":"email_t","requirement":"recommended","is_array":true}
        },"constraints":{"at_least_one":["from","to"]}}},
        "dictionary":{"types":{"attributes":{"email_t":{"type":"string_t"}}}}
    });
    assert!(Plan::compile(&reference["objects"], "email", &[]).is_err());
    let plan = Plan::compile_with_text_collections(&reference, "email")?;
    for raw in [
        r#"{"from":"alice@example.test"}"#,
        r#"{"to":["bob@example.test",""]}"#,
        r#"{"to":[]}"#,
    ] {
        let doc = RawDocument::parse(raw.as_bytes())?;
        assert!(plan.validate(doc.root()).is_ok(), "{raw}");
    }
    for raw in [
        r#"{}"#,
        r#"{"from":null}"#,
        r#"{"from":[]}"#,
        r#"{"to":"x"}"#,
        r#"{"to":["x",null]}"#,
        r#"{"from":"x","to":[42]}"#,
    ] {
        let doc = RawDocument::parse(raw.as_bytes())?;
        assert!(plan.validate(doc.root()).is_err(), "{raw}");
    }
    assert_eq!(plan.describe()["fields"]["to"]["type"], "string_array");
    let mut cycle = reference.clone();
    cycle["dictionary"]["types"]["attributes"]["email_t"]["type"] = json!("email_t");
    assert!(Plan::compile_with_text_collections(&cycle, "email").is_err());
    Ok(())
}

fn classification_reference() -> Result<Value, Error> {
    Ok(serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/email-classification/source-presence.json"
    ))?)
}

#[test]
fn record_presence_admits_pinned_classification_codes_without_weakening_legacy_modes()
-> Result<(), Error> {
    let reference = classification_reference()?;
    assert!(Plan::compile(&reference["objects"], "data_classification", &[]).is_err());
    assert!(Plan::compile_with_text_collections(&reference, "data_classification").is_err());
    let plan = Plan::compile_with_record_domains(&reference, "data_classification")?;
    for input in [
        r#"{"category_id":0}"#,
        r#"{"confidentiality_id":99}"#,
        r#"{"category_id":1.0,"confidentiality_id":6e0}"#,
        r#"{"category_id":2,"uid":"example","unknown_member":null}"#,
    ] {
        assert!(
            plan.validate(RawDocument::parse(input.as_bytes())?.root())
                .is_ok(),
            "{input}"
        );
    }
    for input in [
        r#"{}"#,
        r#"{"category":"Personal"}"#,
        r#"{"category_id":7}"#,
        r#"{"category_id":null,"confidentiality_id":1}"#,
        r#"{"category_id":"1"}"#,
        r#"{"category_id":[1]}"#,
        r#"{"category_id":1.0000000000000000000001}"#,
        r#"{"category_id":-1}"#,
        r#"{"category_id":1e999999999999999999}"#,
    ] {
        assert!(
            plan.validate(RawDocument::parse(input.as_bytes())?.root())
                .is_err(),
            "{input}"
        );
    }
    let description = plan.describe();
    assert_eq!(
        description["fields"]["category_id"]["enum_codes"],
        json!([0, 1, 2, 3, 4, 5, 6, 99])
    );
    assert_eq!(description["fields"]["category_id"]["type"], "integer");
    assert!(description["fields"].get("uid").is_none());
    Ok(())
}

#[test]
fn record_presence_checks_exact_occurrence_numbers_and_long_bounds() -> Result<(), Error> {
    let mut reference = classification_reference()?;
    let occurrence = Plan::compile_with_record_domains(&reference, "occurrence_details")?;
    for input in [
        r#"{"start_line":0}"#,
        r#"{"end_line":9007199254740993}"#,
        r#"{"row_number":1e30}"#,
        r#"{"column_number":-1}"#,
        r#"{"cell_name":""}"#,
    ] {
        assert!(
            occurrence
                .validate(RawDocument::parse(input.as_bytes())?.root())
                .is_ok(),
            "{input}"
        );
    }
    for input in [
        r#"{}"#,
        r#"{"start_line":null}"#,
        r#"{"start_line":0.1}"#,
        r#"{"cell_name":"A1","row_number":true}"#,
        r#"{"row_number":"2"}"#,
    ] {
        assert!(
            occurrence
                .validate(RawDocument::parse(input.as_bytes())?.root())
                .is_err(),
            "{input}"
        );
    }
    reference["objects"]["counter"] = json!({"attributes":{
        "value":{"type":"long_t","requirement":"required"}}});
    let counter = Plan::compile_with_record_domains(&reference, "counter")?;
    for input in [
        r#"{"value":-9223372036854775808}"#,
        r#"{"value":9223372036854775807}"#,
        r#"{"value":9.007199254740993e15}"#,
        r#"{"value":-0.00}"#,
    ] {
        assert!(
            counter
                .validate(RawDocument::parse(input.as_bytes())?.root())
                .is_ok(),
            "{input}"
        );
    }
    for input in [
        r#"{}"#,
        r#"{"value":9223372036854775808}"#,
        r#"{"value":-9223372036854775809}"#,
        r#"{"value":1e100000000000000000000}"#,
        r#"{"value":1.00000000000000001}"#,
    ] {
        assert!(
            counter
                .validate(RawDocument::parse(input.as_bytes())?.root())
                .is_err(),
            "{input}"
        );
    }
    assert_eq!(
        counter.describe()["fields"]["value"]["range"],
        "signed_64_bit"
    );
    Ok(())
}

#[test]
fn record_presence_keeps_nested_required_fields_and_refuses_invalid_domains() -> Result<(), Error> {
    let mut reference = classification_reference()?;
    reference["objects"]["root"] = json!({"attributes":{
        "classification":{"type":"object_t","object_type":"data_classification","requirement":"required"},
        "classifier":{"type":"object_t","object_type":"classifier_details","requirement":"required"}
    }});
    let plan = Plan::compile_with_record_domains(&reference, "root")?;
    for input in [
        r#"{"classification":{"category_id":1},"classifier":{"type":"custom"}}"#,
        r#"{"classification":{"confidentiality_id":0},"classifier":{"type":""}}"#,
    ] {
        assert!(
            plan.validate(RawDocument::parse(input.as_bytes())?.root())
                .is_ok(),
            "{input}"
        );
    }
    for input in [
        r#"{"classification":{"category_id":1},"classifier":{}}"#,
        r#"{"classification":{"category_id":1},"classifier":{"type":1}}"#,
        r#"{"classification":{"category_id":1},"classifier":[]}"#,
        r#"{"classification":{},"classifier":{"type":"known"}}"#,
    ] {
        assert!(
            plan.validate(RawDocument::parse(input.as_bytes())?.root())
                .is_err(),
            "{input}"
        );
    }
    for replacement in [
        json!({"type":"integer_t","requirement":"required","enum":{}}),
        json!({"type":"integer_t","requirement":"required","enum":{"01":{"caption":"one"}}}),
        json!({"type":"integer_t","requirement":"required","enum":{"-1":{"caption":"negative"}}}),
        json!({"type":"integer_t","requirement":"required","enum":{"1":null}}),
        json!({"type":"integer_t","requirement":"required","enum":{"1":{"caption":""}}}),
        json!({"type":"integer_t","requirement":"required","enum":{"18446744073709551616":{"caption":"huge"}}}),
        json!({"type":"long_t","requirement":"required","enum":{"1":{"caption":"one"}}}),
        json!({"type":"integer_t","requirement":"required","is_array":true}),
        json!({"type":"integer_t","requirement":"required","is_array":"false"}),
        json!({"type":"string_t","requirement":"required","enum":{"1":{"caption":"one"}}}),
    ] {
        let mut changed = reference.clone();
        changed["objects"]["classifier_details"]["attributes"]["type"] = replacement;
        assert!(Plan::compile_with_record_domains(&changed, "root").is_err());
    }
    Ok(())
}

#[test]
fn record_presence_bounds_enum_tables_and_nested_expansion() -> Result<(), Error> {
    let mut reference = classification_reference()?;
    let mut codes = serde_json::Map::new();
    for code in 0..256 {
        codes.insert(code.to_string(), json!({"caption":format!("Code {code}")}));
    }
    reference["objects"]["data_classification"]["attributes"]["category_id"]["enum"] = json!(codes);
    assert!(Plan::compile_with_record_domains(&reference, "data_classification").is_ok());
    reference["objects"]["data_classification"]["attributes"]["category_id"]["enum"]["256"] =
        json!({"caption":"One too many"});
    assert!(Plan::compile_with_record_domains(&reference, "data_classification").is_err());
    reference["objects"]["loop"] = json!({"attributes":{
        "self":{"type":"object_t","object_type":"loop","requirement":"required"}}});
    assert!(Plan::compile_with_record_domains(&reference, "loop").is_err());
    reference["objects"]["root"] = json!({"attributes":{}});
    reference["objects"]["leaf"] = json!({"attributes":{}});
    for i in 0..63 {
        reference["objects"]["leaf"]["attributes"][format!("f_{i}")] =
            json!({"type":"integer_t","requirement":"required"});
    }
    for i in 0..4 {
        reference["objects"]["root"]["attributes"][format!("child_{i}")] =
            json!({"type":"object_t","object_type":"leaf","requirement":"required"});
    }
    assert!(Plan::compile_with_record_domains(&reference, "root").is_ok());
    reference["objects"]["root"]["attributes"]["extra"] =
        json!({"type":"integer_t","requirement":"required"});
    assert!(Plan::compile_with_record_domains(&reference, "root").is_err());
    Ok(())
}

#[test]
fn required_record_timestamps_keep_exact_long_presence_without_widening_legacy_mode()
-> Result<(), Error> {
    let mut reference = json!({"objects":{"record":{"attributes":{
        "time":{"type":"timestamp_t","requirement":"required","is_array":false}
    }}}});
    let plan = Plan::compile_with_record_domains(&reference, "record")?;
    for raw in [
        r#"{"time":0}"#,
        r#"{"time":-1}"#,
        r#"{"time":1e3}"#,
        r#"{"time":9223372036854775807}"#,
    ] {
        plan.validate(RawDocument::parse(raw.as_bytes())?.root())?;
    }
    for raw in [
        r#"{}"#,
        r#"{"time":null}"#,
        r#"{"time":"1"}"#,
        r#"{"time":true}"#,
        r#"{"time":1.5}"#,
        r#"{"time":9223372036854775808}"#,
        r#"{"time":[1]}"#,
    ] {
        assert!(
            plan.validate(RawDocument::parse(raw.as_bytes())?.root())
                .is_err(),
            "{raw}"
        );
    }
    assert_eq!(plan.describe()["fields"]["time"]["range"], "signed_64_bit");
    assert!(Plan::compile(&reference["objects"], "record", &[]).is_err());
    assert!(Plan::compile_with_text_collections(&reference, "record").is_err());
    for (key, value) in [
        ("is_array", json!(true)),
        ("is_array", json!("false")),
        ("enum", json!({"0":{"caption":"zero"}})),
    ] {
        let mut bad = reference.clone();
        bad["objects"]["record"]["attributes"]["time"][key] = value;
        assert!(Plan::compile_with_record_domains(&bad, "record").is_err());
    }
    reference["objects"]["record"]["attributes"]["time"]["requirement"] = json!("optional");
    reference["objects"]["record"]["constraints"] = json!({"at_least_one":["time"]});
    let alternatives = Plan::compile_with_record_domains(&reference, "record")?;
    assert!(
        alternatives
            .validate(RawDocument::parse(b"{}")?.root())
            .is_err()
    );
    alternatives.validate(RawDocument::parse(br#"{"time":0}"#)?.root())?;
    Ok(())
}

#[test]
fn registered_file_projection_counts_repeated_children_at_the_release_boundary() {
    use crate::conversion::OcsfRelease::{V1_9_0, V1_10_0};
    let scalar = json!({"type":"string_t","requirement":"optional"});
    let child = json!({"type":"object_t","object_type":"leaf","requirement":"optional"});
    let root_fields: serde_json::Map<_, _> = (0..16)
        .map(|i| (format!("child_{i}"), child.clone()))
        .collect();
    let leaf_fields: serde_json::Map<_, _> = (0..63)
        .map(|i| (format!("item_{i}"), scalar.clone()))
        .collect();
    let mut reference = json!({"version":"1.10.0","objects":{
        "file":{"attributes":root_fields},"other":{"attributes":root_fields},"leaf":{"attributes":leaf_fields}
    }});
    let compile = |source: &Value, owner, release| {
        Plan::compile_projection_omitting(source, owner, &[], &BTreeMap::new(), release)
    };
    // Sixteen links, each with 63 leaf members, occupy exactly 1,024 fields.
    for release in [None, Some(V1_9_0), Some(V1_10_0)] {
        assert!(compile(&reference, "file", release).is_ok());
    }
    reference["objects"]["file"]["attributes"]["extra"] = scalar.clone();
    reference["objects"]["other"]["attributes"]["extra"] = scalar.clone();
    assert!(compile(&reference, "file", None).is_err());
    assert!(compile(&reference, "file", Some(V1_9_0)).is_err());
    assert!(compile(&reference, "other", Some(V1_10_0)).is_err());
    assert!(Plan::compile_projection(&reference, "file", &[]).is_err());

    // One more leaf member is allocated under every link, for 1,040 in total.
    reference["objects"]["file"]["attributes"] = json!(root_fields);
    reference["objects"]["leaf"]["attributes"]["item_63"] = scalar.clone();
    assert!(compile(&reference, "file", Some(V1_10_0)).is_ok());
    reference["objects"]["file"]["attributes"]["extra"] = scalar.clone();
    assert!(compile(&reference, "file", Some(V1_10_0)).is_err());

    // A single 65-field child still exceeds the per-object width even when
    // the total number of fields is well within the registered file budget.
    reference["objects"]["file"]["attributes"] = json!({"one":child});
    reference["objects"]["leaf"]["attributes"]["item_64"] = scalar;
    assert!(compile(&reference, "file", Some(V1_10_0)).is_err());
    let mut previous = "file".to_owned();
    for depth in 1..OBJECT_DEPTH_LIMIT {
        let next = format!("node_{depth}");
        reference["objects"][&previous]["attributes"] = json!({"next":{
            "type":"object_t","requirement":"optional","object_type":next
        }});
        reference["objects"][&next] = json!({"attributes":{}});
        previous = next;
    }
    assert!(compile(&reference, "file", Some(V1_10_0)).is_ok());
    reference["objects"][&previous]["attributes"] = json!({"next":{
        "type":"object_t","requirement":"optional","object_type":"beyond"
    }});
    reference["objects"]["beyond"] = json!({"attributes":{}});
    assert!(compile(&reference, "file", Some(V1_10_0)).is_err());
}
