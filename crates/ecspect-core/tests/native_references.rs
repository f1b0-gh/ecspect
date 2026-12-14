use ecspect_core::{
    Error,
    model::fields::FieldSchema,
    raw_document::RawDocument,
    validation::{SchemaCompiler, SchemaPlan},
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
fn plan(compiler: &SchemaCompiler, value: Value) -> Result<SchemaPlan, Error> {
    let schema: FieldSchema = serde_json::from_value(value)?;
    compiler.compile(schema)
}
fn check(plan: &SchemaPlan, value: Value, accepted: bool) -> Result<(), Error> {
    let bytes = serde_json::to_vec(&value)?;
    let issues = plan.validate(&RawDocument::parse(&bytes)?);
    assert_eq!(issues.is_empty(), accepted, "{value}: {issues:?}");
    Ok(())
}
#[test]
fn inline_references_distinguish_native_primitive_target_domains() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    for (field, kind, valid, invalid) in [
        ("user.id", "string", json!("u"), json!(1)),
        ("network.bytes", "number", json!(42), json!("42")),
        ("process.interactive", "boolean", json!(true), json!("true")),
        (
            "@timestamp",
            "date_text",
            json!("2026-11-19T12:00:00Z"),
            json!(0),
        ),
        (
            "@timestamp",
            "number",
            json!(0),
            json!("2026-11-19T12:00:00Z"),
        ),
    ] {
        let schema = json!({"format_version":1,"fields":{"message":{"cardinality":"scalar"},field:{"cardinality":"scalar"}},"record_references":{"value":{"source":"message","target":{"root":field,"value_type":kind}}}});
        let plan = plan(&compiler, schema)?;
        let event = |value: Value| {
            let mut event = json!({"message":format!("/{}",field.replace('.',"/"))});
            let mut node = &mut event;
            let parts: Vec<_> = field.split('.').collect();
            for part in &parts[..parts.len() - 1] {
                node[*part] = json!({});
                node = &mut node[*part];
            }
            node[parts[parts.len() - 1]] = value;
            event
        };
        check(&plan, event(valid), true)?;
        check(&plan, event(invalid), false)?;
        check(&plan, json!({}), true)?;
    }
    Ok(())
}
#[test]
fn inline_object_requires_qualify_only_referenced_occurrences() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let plan = plan(
        &compiler,
        json!({"format_version":1,"fields":{"message":{"cardinality":"scalar"},"user":{"cardinality":"array","fields":{"name":{}}}},"record_references":{"user":{"source":"message","target":"user","requires":["name"]}}}),
    )?;
    check(
        &plan,
        json!({"user":[{"name":"u"},{"name":["v"]}],"message":"/user/0"}),
        true,
    )?;
    check(
        &plan,
        json!({"user":[{"name":"u"},{"name":["v"]}],"message":"/user/1"}),
        false,
    )?;
    check(&plan, json!({"user":[{"name":["v"]}]}), true)?;
    check(&plan, json!({"user":[{}],"message":"/user/0"}), false)?;
    check(
        &plan,
        json!({"user":[{"name":"u"}],"message":"/user/00"}),
        false,
    )?;
    Ok(())
}
#[test]
fn inline_numeric_predicate_uses_exact_input_integer_for_binary32() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let plan = plan(
        &compiler,
        json!({"format_version":1,"fields":{"message":{"cardinality":"scalar"},"event.risk_score":{"cardinality":"scalar"}},"record_references":{"value":{"source":"message","target":{"root":"event.risk_score","value_type":"number","predicates":{"numeric":"exact_float32_integer"}}}}}),
    )?;
    for (raw, accepted) in [
        ("16777216", true),
        ("16777217", false),
        ("16777218", true),
        ("-16777218", true),
        ("16777216.0000000000000001", false),
        ("0.5", false),
    ] {
        let bytes = format!(r#"{{"message":"/event/risk_score","event":{{"risk_score":{raw}}}}}"#);
        assert_eq!(
            plan.validate(&RawDocument::parse(bytes.as_bytes())?)
                .is_empty(),
            accepted,
            "{raw}"
        );
    }
    Ok(())
}

#[test]
fn inline_date_text_route_refuses_reachable_epoch_branches_only() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let schema = json!({"format_version":1,"fields":{"message":{"cardinality":"scalar"},"@timestamp":{"cardinality":"scalar"},"event.outcome":{"cardinality":"scalar"}},"variant":{"field":"event.outcome","cases":{"success":{"fields":{"@timestamp":{"cardinality":"scalar","date_encoding":"epoch_millis"}}},"failure":{}}},"record_references":{"date":{"source":"message","target":{"root":"@timestamp","value_type":"date_text"}}}});
    assert!(
        plan(&compiler, schema).is_err(),
        "unconstrained route reaches an epoch branch"
    );
    for (selected, accepted) in [
        (json!("dir"), true),
        (json!("file"), false),
        (json!({"cases":["file","dir"]}), false),
    ] {
        let schema = json!({"format_version":1,"fields":{"message":{"cardinality":"scalar"},"file":{"cardinality":"array","fields":{"type":{"cardinality":"scalar"},"mtime":{"cardinality":"scalar"}},"variant":{"field":"type","cases":{"file":{"fields":{"mtime":{"cardinality":"scalar","date_encoding":"epoch_millis"}}},"dir":{}}}}},"record_references":{"date":{"source":"message","target":{"root":"file","variant":selected,"descend":[{"field":"mtime"}],"value_type":"date_text"}}}});
        assert_eq!(plan(&compiler, schema).is_ok(), accepted, "{selected}");
    }
    Ok(())
}

#[test]
fn whole_json_target_is_one_exact_native_owned_raw_slot() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let schema = json!({"format_version":1,"fields":{
        "dns":{"cardinality":"array","fields":{"answers":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"},"data":{"cardinality":"scalar"}}}}},
        "entity.target":{"cardinality":"scalar","fields":{"raw.payload":{"raw_type":"json","cardinality":"scalar"}}}
    },"record_references":{"raw":{
        "source":{"root":"dns","descend":[{"field":"answers"},{"field":"data"}]},
        "target":{"root":"entity.target","descend":[{"field":"raw.payload"}],"value_type":"json"},
        "within":{"kind":"source_ancestor_reference","field":"name","depth":1,"target_field":"raw.payload"}
    }}});
    let compiled = plan(&compiler, schema.clone())?;
    for payload in [
        json!(null),
        json!([1,null,{"x":true}]),
        json!({"x":true}),
        json!("text"),
    ] {
        for (owner, target, accepted) in [
            ("/entity/target", "/entity/target/raw/payload", true),
            ("/entity", "/entity/target/raw/payload", false),
            ("/entity/target", "/entity/target/raw/payload/0", false),
        ] {
            check(
                &compiled,
                json!({"dns":[{"answers":[{"name":owner,"data":target}]}],"entity":{"target":{"raw":{"payload":payload}}}}),
                accepted,
            )?;
        }
    }
    for within in [
        json!({"kind":"source_reference","field":"name"}),
        json!({"kind":"source_ancestor_reference","field":"name","depth":1,"target_field":"raw"}),
        json!({"kind":"source_ancestor_reference_fields","field":"name","depth":1,"target_fields":["raw.payload"]}),
    ] {
        let mut bad = schema.clone();
        bad["record_references"]["raw"]["within"] = within;
        assert!(plan(&compiler, bad).is_err());
    }
    let raw=br#"{"dns":[{"answers":[{"name":"/entity/target","data":"/entity/target/raw/payload"}]}],"entity":{"target":{"raw":{"payload":[1e400]}}}}"#;
    assert!(compiled.validate(&RawDocument::parse(raw)?).is_empty());
    Ok(())
}

#[test]
fn geo_references_preserve_representation_and_reject_hidden_branch_changes() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    for (representation, accepted) in [
        ("coordinates_2", [true, false, false, false]),
        ("numeric_point", [true, true, true, false]),
        ("geohash", [false, false, false, true]),
    ] {
        let schema = json!({"format_version":1,"fields":{"message":{"cardinality":"scalar"},"source.geo":{"cardinality":"array","fields":{"location":{"cardinality":"scalar"}}}},"record_references":{"point":{"source":"message","target":"source.geo","target_geo_point":representation}}});
        let compiled = plan(&compiler, schema)?;
        for (i, point) in [
            json!([2, 48]),
            json!([2, 48, 100]),
            json!({"lon":2,"lat":48}),
            json!("u09"),
        ]
        .into_iter()
        .enumerate()
        {
            check(
                &compiled,
                json!({"message":"/source/geo/0","source":{"geo":[{"location":point}]}}),
                accepted[i],
            )?;
        }
        check(
            &compiled,
            json!({"message":"/source/geo/0","source":{"geo":[{}]}}),
            false,
        )?;
    }
    let mut schema = json!({"format_version":1,"fields":{"message":{"cardinality":"scalar"},"source.geo":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"},"location":{"cardinality":"scalar"}},"variant":{"field":"name","cases":{"good":{},"bad":{"forbidden":["location"]}}}}},"record_references":{"point":{"source":"message","target":"source.geo","target_geo_point":"numeric_point"}}});
    assert!(plan(&compiler, schema.clone()).is_err());
    schema["record_references"]["point"]["target"] = json!({"root":"source.geo","variant":"good"});
    let compiled = plan(&compiler, schema)?;
    check(
        &compiled,
        json!({"message":"/source/geo/0","source":{"geo":[{"name":"good","location":[2,48]}]}}),
        true,
    )?;
    Ok(())
}

#[test]
fn native_value_reference_roots_resolve_declared_nested_leaves_without_flat_schema_duplicates()
-> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    for cardinality in ["scalar", "array"] {
        let schema = json!({"format_version":1,"fields":{
            "message":{"cardinality":"scalar"},
            "user":{"cardinality":cardinality,"fields":{"name":{"cardinality":"scalar"}}}
        },"record_references":{"name":{"source":"message","target":{"root":"user.name","value_type":"string"}}}});
        let compiled = plan(&compiler, schema.clone())?;
        let (user, good, bad) = if cardinality == "array" {
            (
                json!([{"name":"same"},{"name":"same"}]),
                "/user/1/name",
                "/user/01/name",
            )
        } else {
            (json!({"name":"same"}), "/user/name", "/user/id")
        };
        check(&compiled, json!({"user":user,"message":good}), true)?;
        check(&compiled, json!({"user":user,"message":bad}), false)?;
        let mut missing = schema.clone();
        missing["record_references"]["name"]["target"]["root"] = json!("user.id");
        assert!(plan(&compiler, missing).is_err());
        let mut wrong = schema;
        wrong["record_references"]["name"]["target"]["value_type"] = json!("number");
        assert!(plan(&compiler, wrong).is_err());
    }
    let conditional = json!({"format_version":1,"fields":{"message":{"cardinality":"scalar"},"user":{"cardinality":"scalar","fields":{"domain":{"cardinality":"scalar"}},"variant":{"field":"domain","cases":{"example":{"fields":{"name":{"cardinality":"scalar"}}},"other":{}}}}},"record_references":{"name":{"source":"message","target":{"root":"user.name","value_type":"string"}}}});
    assert!(
        plan(&compiler, conditional).is_err(),
        "implicit route must not choose a favorable conditional branch"
    );
    Ok(())
}

#[test]
fn nested_reference_owners_preserve_variant_selection_and_array_coordinates() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let schema = json!({"format_version":1,"fields":{"message":{"cardinality":"scalar"},"user":{"cardinality":"array","fields":{"target":{"cardinality":"array","fields":{"domain":{"cardinality":"scalar"},"name":{"cardinality":"scalar"}},"variant":{"field":"domain","cases":{"good":{},"bad":{}}}}}}},"record_references":{"name":{"source":"message","target":{"root":"user.target","variant":"good","descend":[{"field":"name"}],"value_type":"string"}}}});
    let compiled = plan(&compiler, schema.clone())?;
    let value =
        json!([{"target":[{"domain":"good","name":"same"},{"domain":"bad","name":"same"}]}]);
    check(
        &compiled,
        json!({"user":value,"message":"/user/0/target/0/name"}),
        true,
    )?;
    check(
        &compiled,
        json!({"user":value,"message":"/user/0/target/1/name"}),
        false,
    )?;
    let mut missing = schema.clone();
    missing["record_references"]["name"]["target"]["root"] = json!("user.missing");
    assert!(plan(&compiler, missing).is_err());
    let mut wrong = schema;
    wrong["record_references"]["name"]["target"]["variant"] = json!("undeclared");
    assert!(plan(&compiler, wrong).is_err());
    Ok(())
}
