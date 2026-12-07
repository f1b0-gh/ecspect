use crate::{Error, conversion::Refusal, raw_document::RawDocument};
use serde_json::json;

use super::project;

#[test]
fn preserves_graph_metadata_graph_local_edges_and_exact_data() -> Result<(), Error> {
    let input = RawDocument::parse(br#"{
        "uid":"graph-1","uid_numeric":9007199254740993,"name":"Graph",
        "desc":"A chain","type":"finding-graph","is_directed":true,
        "query_language_id":5,"query_language":"G-CORE",
        "nodes":[{"uid":"z","name":"First","desc":"Details","type":"process","data":{"n":2.36000000000000000007}},
                 {"uid":"a","name":"Second"}],
        "edges":[{"uid":"edge-1","uid_numeric":-9223372036854775808,"name":"Link","relation":"parent",
                  "is_directed":false,"source":"a","target":"z","data":[1e400,true]}]
    }"#)?;
    let actual = project(input.root()).map_err(|why| Error::Invalid(format!("{why:?}")))?;
    assert_eq!(
        actual,
        json!({
            "identifier":"graph-1","numeric_identifier":9007199254740993_i64,"label":"Graph",
            "description":"A chain","graph_type":"finding-graph","directed":true,
            "query_language":"g_core","query_language_label":"G-CORE","finding_ref":"/entity",
            "nodes":[{"key":"z","label":"First","description":"Details","node_class":"process",
                       "data_json":r#"{"n":2.36000000000000000007}"#},
                     {"key":"a","label":"Second"}],
            "edges":[{"identifier":"edge-1","numeric_identifier":i64::MIN,"label":"Link",
                      "relation_label":"parent","directed":false,
                      "source_ref":"/event/ecspect/primary_finding_graph/nodes/1",
                      "target_ref":"/event/ecspect/primary_finding_graph/nodes/0","data_json":"[1e400,true]"}]
        })
    );
    Ok(())
}

#[test]
fn preserves_unknown_other_and_unspecified_query_languages() -> Result<(), Error> {
    for (fields, wanted) in [
        (
            r#""query_language_id":0"#,
            json!({"unmapped_query_language_code":0}),
        ),
        (
            r#""query_language_id":99,"query_language":"Producer specific""#,
            json!({"unmapped_query_language_code":99,"query_language_label":"Producer specific"}),
        ),
        (
            r#""query_language_id":99"#,
            json!({"unmapped_query_language_code":99}),
        ),
        (
            r#""query_language":"cypher""#,
            json!({"query_language_label":"cypher"}),
        ),
    ] {
        let input = format!(r#"{{"name":"Graph","nodes":[],"edges":[],{fields}}}"#);
        let source = RawDocument::parse(input.as_bytes())?;
        let actual = project(source.root()).map_err(|why| Error::Invalid(format!("{why:?}")))?;
        assert_eq!(actual["edges"], json!([]));
        assert!(actual.get("query_language").is_none());
        for (field, value) in wanted.as_object().into_iter().flatten() {
            assert_eq!(actual[field], *value);
        }
    }
    Ok(())
}

#[test]
fn refuses_missing_identity_and_malformed_or_conflicting_fields() -> Result<(), Error> {
    for input in [
        r#"{"nodes":[]}"#,
        r#"{"name":"Graph","uid_numeric":37,"nodes":[]}"#,
        r#"{"uid":"Graph","uid_numeric":1.1,"nodes":[]}"#,
        r#"{"name":"Graph","nodes":[],"query_language_id":2,"query_language":"Cypher"}"#,
        r#"{"name":"Graph","nodes":[],"query_language_id":8}"#,
        r#"{"name":"Graph","nodes":[{"uid":"a","name":null}]}"#,
        r#"{"name":"Graph","nodes":[{"uid":"a"}],"edges":[{"source":"a","target":"a"}]}"#,
        r#"{"name":"Graph","nodes":[{"uid":"a"}],"edges":[{"name":"Edge","source":"a","target":"a","uid_numeric":5}]}"#,
    ] {
        let source = RawDocument::parse(input.as_bytes())?;
        assert!(
            matches!(project(source.root()), Err(Refusal::SourceValue)),
            "{input}"
        );
    }
    Ok(())
}
