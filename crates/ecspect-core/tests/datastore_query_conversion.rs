use std::path::PathBuf;

fn catalogue_root() -> PathBuf {
    std::env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
}

mod cases {
    use ecspect_core::{
        Error,
        catalogue::Catalogue,
        conversion::{AssociationDeclaration, ConversionPlan, OccurrencePair},
    };
    use serde_json::{Value, json};
    use sha2::{Digest, Sha256};

    fn hash(bytes: &[u8]) -> String {
        Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    const QUERY: &str = "/ecspect/target/query";

    fn datastore_context() -> Result<Value, Error> {
        // Independent baseline context, retained with the test package.
        let mut ctx: Value =
            serde_json::from_slice(include_bytes!("fixtures/datastore-query-context.json"))?;
        ctx["entity"]["id"] = json!("9007199254740993");
        ctx["entity"]["name"] = json!("query");
        ctx["entity"]["raw"] = json!({"uid_numeric":9007199254740993_i64});
        ctx["ecspect"]["target"]["query"] = json!({
            "uid_ref":"/entity/id", "name_ref":"/entity/name", "uid_numeric_ref":"/entity/raw/uid_numeric"
        });
        Ok(ctx)
    }

    fn project_datastore(
        plan: &ConversionPlan,
        raw: &[u8],
        ctx: &Value,
    ) -> Result<Option<Value>, Error> {
        let bytes = serde_json::to_vec(ctx)?;
        let declarations = ["statement", "data_json", "executed_at", "result_bytes"]
            .into_iter()
            .map(|id| {
                (
                    id.into(),
                    AssociationDeclaration {
                        source_sha256: hash(raw),
                        context_sha256: hash(&bytes),
                        pairs: vec![OccurrencePair {
                            source: "/query_info".into(),
                            target: QUERY.into(),
                        }],
                    },
                )
            })
            .collect();
        let output = plan.project_with_associations(raw, &bytes, &declarations)?;
        assert_eq!(output.original, raw);
        assert_eq!(output.context, bytes);
        assert!(!output.report.complete_source_conversion);
        if output.candidate.is_none() {
            println!("refusal: {:?}", output.report);
        }
        output
            .candidate
            .as_deref()
            .map(serde_json::from_str)
            .transpose()
            .map_err(Error::from)
    }

    #[test]
    fn datastore_projection_preserves_native_identity_exact_facts_and_atomic_refusals()
    -> Result<(), Error> {
        let plan = ConversionPlan::load(
            &Catalogue::load(&super::catalogue_root())?,
            "ocsf.datastore_activity.query_info",
        )?;
        assert_eq!(plan.routes().len(), 11);
        assert_eq!(plan.rules().len(), 4);
        let raw = r#"{"class_uid":6005,"activity_id":4,"query_info":{"bytes":9007199254740993,"name":"query","uid":"9007199254740993","uid_numeric":9007199254740993,"query_string":"select 1","data":{"a.b":1e400,"nullable":null},"query_time":1000,"query_time_dt":"1970-01-01T01:00:01+01:00"}}"#;
        let ctx = datastore_context()?;
        let output = project_datastore(&plan, raw.as_bytes(), &ctx)?
            .ok_or_else(|| Error::Invalid("native datastore projection refused".into()))?;
        assert_eq!(output["entity"], ctx["entity"]);
        assert_eq!(
            output.pointer(&format!("{QUERY}/statement")),
            Some(&json!("select 1"))
        );
        assert_eq!(
            output.pointer(&format!("{QUERY}/data_json")),
            Some(&json!(r#"{"a.b":1e400,"nullable":null}"#))
        );
        assert_eq!(
            output.pointer(&format!("{QUERY}/executed_at")),
            Some(&json!("1970-01-01T00:00:01.000Z"))
        );
        assert_eq!(
            output.pointer(&format!("{QUERY}/result_bytes")),
            Some(&json!(9_007_199_254_740_993_i64))
        );
        assert_eq!(
            project_datastore(&plan, raw.as_bytes(), &output)?,
            Some(output)
        );
        for (activity_id, activity) in [
            (1, "read"),
            (2, "update"),
            (3, "connect"),
            (4, "query"),
            (5, "write"),
            (6, "create"),
            (7, "delete"),
            (8, "list"),
            (9, "encrypt"),
            (10, "decrypt"),
        ] {
            let source = raw.replace(
                "\"activity_id\":4",
                &format!("\"activity_id\":{activity_id}"),
            );
            let mut independently_classified = ctx.clone();
            independently_classified["ecspect"]["activity"] = json!(activity);
            let out = project_datastore(&plan, source.as_bytes(), &independently_classified)?
                .ok_or_else(|| {
                    Error::Invalid(format!("known datastore activity refused: {activity}"))
                })?;
            assert_eq!(out["ecspect"]["activity"], activity);
            assert_eq!(out["entity"], independently_classified["entity"]);
            assert_eq!(
                out.pointer(&format!("{QUERY}/statement")),
                Some(&json!("select 1"))
            );
        }
        // Unknown/other activities require the dedicated source-record context;
        // they cannot borrow this independently classified query-event context.
        for activity_id in [0, 99] {
            let source = raw.replace(
                "\"activity_id\":4",
                &format!("\"activity_id\":{activity_id}"),
            );
            assert!(project_datastore(&plan, source.as_bytes(), &ctx)?.is_none());
            let mut record = ctx.clone();
            let classification = record["ecspect"]
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("classification object required".into()))?;
            classification.remove("class");
            classification.remove("activity");
            record["event"]["action"] = json!("vendor.explicit_action");
            record["user"] = json!({"id":"independently-observed-actor"});
            record["event"]["ecspect"] = json!({
                "source_schema":{"classification":{"schema_class":"datastore_activity"}},
                "actor_observation":[{"user":{"binding":"native_user","user_ref":"/user","uid_ref":"/user/id"}}]
            });
            record["ecspect"]["normalization"]["unmapped"] = json!([
                {"reason":"unknown_value","source_field":"activity_id","source_value":activity_id.to_string()}
            ]);
            record["ecspect"]["target"]["endpoint_observation"] = json!([
                {"source_kind":"network_endpoint","native_scope":"source","native_ref":"/source","ip_ref":"/source/ip"}
            ]);
            record["ecspect"]["target"]["event"] = json!({
                "actor_observation_ref":"/event/ecspect/actor_observation/0",
                "src_endpoint_ref":"/ecspect/target/endpoint_observation/0"
            });
            let out = project_datastore(&plan, source.as_bytes(), &record)?.ok_or_else(|| {
                Error::Invalid(format!(
                    "dedicated source-record context refused: {activity_id}"
                ))
            })?;
            assert!(out["ecspect"].get("class").is_none());
            assert!(out["ecspect"].get("activity").is_none());
            assert_eq!(out["event"]["action"], "vendor.explicit_action");
            assert_eq!(out["entity"], record["entity"]);
            assert_eq!(
                out.pointer(&format!("{QUERY}/statement")),
                Some(&json!("select 1"))
            );
            for key in ["actor_observation_ref", "src_endpoint_ref"] {
                let mut incomplete = record.clone();
                incomplete["ecspect"]["target"]["event"]
                    .as_object_mut()
                    .ok_or_else(|| Error::Invalid("source event context required".into()))?
                    .remove(key);
                assert!(
                    project_datastore(&plan, source.as_bytes(), &incomplete)?.is_none(),
                    "{activity_id}/{key}"
                );
            }
            let mut wrong = record.clone();
            wrong["event"]["ecspect"]["source_schema"]["classification"]["schema_class"] =
                json!("process_activity");
            assert!(project_datastore(&plan, source.as_bytes(), &wrong)?.is_none());
        }
        for (old, new) in [
            ("\"name\":\"query\"", "\"name\":\"different\""),
            (
                "\"uid_numeric\":9007199254740993",
                "\"uid_numeric\":9007199254740993.5",
            ),
            ("\"query_time\":1000", "\"query_time\":1001"),
            ("\"bytes\":9007199254740993", "\"bytes\":-1"),
            (
                "\"bytes\":9007199254740993",
                "\"bytes\":9223372036854775808",
            ),
            ("\"query_string\":\"select 1\",", ""),
        ] {
            assert!(
                project_datastore(&plan, raw.replace(old, new).as_bytes(), &ctx)?.is_none(),
                "{old} -> {new}"
            );
        }
        for field in ["uid_ref", "name_ref", "uid_numeric_ref"] {
            let mut wrong = ctx.clone();
            wrong["ecspect"]["target"]["query"][field] = json!("/entity/target/0/name");
            assert!(
                project_datastore(&plan, raw.as_bytes(), &wrong)?.is_none(),
                "{field}"
            );
        }
        Ok(())
    }
}
