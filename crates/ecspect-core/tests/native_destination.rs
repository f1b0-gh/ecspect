use ecspect_core::{
    Error, catalogue::Catalogue, dataset::DatasetPlan, elastic::NativeMapping,
    raw_document::RawDocument,
};
use std::{
    env, fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Result<Self, Error> {
        let root = PathBuf::from(
            env::var_os("ECSPECT_TEST_RUN")
                .ok_or_else(|| Error::Invalid("test root required".into()))?,
        )
        .join(format!(
            "mapping-composition-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root)?;
        fs::create_dir(root.join("catalogue"))?;
        fs::create_dir_all(root.join("reference/ecs"))?;
        fs::create_dir(root.join("correspondences"))?;
        let core = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        fs::copy(
            core.join("reference/ecs/9.5.0.ncl"),
            root.join("reference/ecs/9.5.0.ncl"),
        )?;
        fs::copy(
            core.join("reference/compatibility-policy.ncl"),
            root.join("reference/compatibility-policy.ncl"),
        )?;
        fs::write(
            root.join("catalogue/manifest.ncl"),
            r#"{format_version=1,ecs_version="9.5.0",entries=[{id="release",kind="release",module="release.ncl"},{id="datasets/test",kind="dataset_config",module="config.ncl"},{id="records/raw",kind="record",module="record.ncl"}]}"#,
        )?;
        // Release identity fixture retained from the existing SDK dataset tests.
        fs::write(
            root.join("catalogue/release.ncl"),
            r#"{format_version=2,version="V20261111",stage="candidate",predecessor="V20261031.1",ecs={version="9.5.0",sha256="bc671f69376d43cf82fce42396ee6b5eb0237830022d2dd78584e7a9940066e4"},ocsf={version="1.9.0",sha256="b124383abb10ae01eaceae29e3ef19b94a032283506302c5360397192bc011ed"},alignment="in_progress",notes={summary="fixture",scope=["selected structure"],changes=["native plans"],compatibility={status="unassessed",detail="no semantic claim"},migration=[],exceptions=[{scope="OCSF",disposition="pending",reason="not qualified",impact="no equivalence claim"}]}}"#,
        )?;
        fs::write(
            root.join("catalogue/config.ncl"),
            r#"{format_version=1,dataset="test.raw",catalogue_version="V20261111",ecs_version="9.5.0",roles_populated=[],selections=[{kind="record",id="raw",name="raw"}]}"#,
        )?;
        fs::write(
            root.join("catalogue/record.ncl"),
            r#"{record="raw",schema={format_version=1,fields={"event.action"={required=true,cardinality="scalar"},"process.pid"={required=true,cardinality="scalar",minimum=0}}}}"#,
        )?;
        Ok(Self(root))
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn native_preparation_uses_dataset_mapping_and_exact_source() -> Result<(), Error> {
    let f = Fixture::new()?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    let raw=br#"{"event":{"dataset":"test.raw","action":"seen"},"process":{"pid":9007199254740993},"extra":{"opaque":1e400}}"#;
    let doc = RawDocument::parse(raw)?;
    let prepared = mapping.prepare_dataset_create(&dataset, "raw", "logs-native", "id", &doc)?;
    assert_eq!(
        prepared.request().lines().nth(1),
        Some(doc.write_compact()?.as_str())
    );
    assert_eq!(prepared.receipt()["status"], "prepared");
    assert_eq!(
        prepared.receipt()["destination_mapping_sha256"],
        mapping.fingerprint()
    );
    assert_eq!(
        prepared.receipt()["dataset_source_sha256"],
        dataset.source_fingerprint()
    );
    assert_eq!(prepared.assess(None)["status"], "unknown");
    assert_eq!(prepared.assess(Some((200,br#"{"errors":false,"items":[{"create":{"_index":"logs-native","_id":"id","status":201,"result":"created","_seq_no":0,"_primary_term":1,"_shards":{"failed":0}}}]}"#)))["status"],"published");
    let response = format!(
        r#"{{"_index":"logs-native","_id":"id","found":true,"_source":{}}}"#,
        doc.write_compact()?
    );
    assert_eq!(
        prepared.reconcile(Some((200, response.as_bytes())))?["status"],
        "reconciled"
    );
    let wrong = RawDocument::parse(
        br#"{"event":{"dataset":"wrong","action":"seen"},"process":{"pid":42}}"#,
    )?;
    assert!(
        mapping
            .prepare_dataset_create(&dataset, "raw", "logs-native", "id", &wrong)
            .is_err()
    );
    assert!(
        mapping
            .prepare_dataset_create(&dataset, "missing", "logs-native", "id", &doc)
            .is_err()
    );
    assert!(
        mapping
            .prepare_dataset_create(&dataset, "raw", "INVALID", "id", &doc)
            .is_err()
    );
    let base = NativeMapping::from_selection(
        dataset
            .base_plan("raw")
            .ok_or_else(|| Error::Invalid("base required".into()))?,
    )?;
    assert!(
        base.prepare_dataset_create(&dataset, "raw", "logs-native", "id", &doc)
            .is_err()
    );
    Ok(())
}
#[test]
fn native_preparation_checks_union_fields_outside_selected_contract() -> Result<(), Error> {
    let f = Fixture::new()?;
    // An inactive branch does not exempt a present ECS field from its domain.
    // Wrong JSON types/flat keys refuse during admission; destination float
    // representability remains a separate gate for numeric values such as 1e100.
    fs::write(
        f.0.join("catalogue/record.ncl"),
        r#"{record="raw",schema={format_version=1,fields={"event.action"={required=true,cardinality="scalar",allowed_values=["a","b"]}},variant={field="event.action",cases={a={fields={"event.risk_score"={cardinality="scalar"}}},b={fields={"process.name"={cardinality="scalar"}}}}}}}"#,
    )?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    for (raw, native_accepted) in [
        (
            r#"{"event":{"dataset":"test.raw","action":"b","risk_score":1e100}}"#,
            true,
        ),
        (
            r#"{"event":{"dataset":"test.raw","action":"b","risk_score":"4"}}"#,
            false,
        ),
        (
            r#"{"event":{"dataset":"test.raw","action":"b"},"event.risk_score":4}"#,
            false,
        ),
    ] {
        let doc = RawDocument::parse(raw.as_bytes())?;
        assert_eq!(
            dataset.validate("raw", &doc)?.structure_valid(),
            native_accepted,
            "{raw}"
        );
        assert!(
            mapping
                .prepare_dataset_create(&dataset, "raw", "logs-native", "id", &doc)
                .is_err(),
            "{raw}"
        );
    }
    let doc =
        RawDocument::parse(br#"{"event":{"dataset":"test.raw","action":"b","risk_score":0.125}}"#)?;
    assert!(
        mapping
            .prepare_dataset_create(&dataset, "raw", "logs-native", "id", &doc)
            .is_ok()
    );
    Ok(())
}

#[test]
fn native_integer_wire_keeps_exact_value_instead_of_binary64_rounding() -> Result<(), Error> {
    let f = Fixture::new()?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    for (token, integer) in [
        ("9.007199254740993e15", "9007199254740993"),
        ("9.223372036854775807e18", "9223372036854775807"),
        ("1e1", "10"),
    ] {
        let source = format!(
            r#"{{"event":{{"dataset":"test.raw","action":"seen"}},"process":{{"pid":{token}}},"extra":{{"original":{token}}}}}"#
        );
        let doc = RawDocument::parse(source.as_bytes())?;
        let prepared =
            mapping.prepare_dataset_create(&dataset, "raw", "logs-native", "id", &doc)?;
        let wire = prepared
            .request()
            .lines()
            .nth(1)
            .ok_or_else(|| Error::Invalid("wire absent".into()))?;
        assert!(wire.contains(&format!(r#""pid":{integer}"#)), "{wire}");
        assert!(wire.contains(&format!(r#""original":{token}"#)), "{wire}");
        assert_ne!(
            prepared.receipt()["input_document_sha256"],
            prepared.receipt()["document_sha256"]
        );
        let response =
            format!(r#"{{"_index":"logs-native","_id":"id","found":true,"_source":{source}}}"#);
        assert_eq!(
            prepared.reconcile(Some((200, response.as_bytes())))?["status"],
            "reconciled"
        );
    }
    Ok(())
}

#[test]
fn native_destination_preserves_literal_data_and_object_array_associations() -> Result<(), Error> {
    let f = Fixture::new()?;
    fs::write(
        f.0.join("catalogue/record.ncl"),
        r#"{record="raw",schema={format_version=1,fields={
        "container.labels"={cardinality="scalar",dictionary_values="string"},
        "entity.raw.evidence"={raw_type="json",cardinality="scalar"},
        "dns.answers"={fields={"name"={cardinality="scalar"},"data"={cardinality="scalar"}}},
        "dll.pe.sections"={fields={"name"={cardinality="scalar"}}}
    }}}"#,
    )?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    let raw=br#"{"event":{"dataset":"test.raw"},"container":{"labels":{"a.b":["x","x"]}},"entity":{"raw":{"evidence":{"process.pid":9.007199254740993e15}}},"dns":{"answers":[{"name":"a","data":"1"},{"name":"b","data":"2"}]},"dll":{"pe":{"sections":[{"name":"first"},{"name":"second"}]}}}"#;
    let document = RawDocument::parse(raw)?;
    let prepared =
        mapping.prepare_dataset_create(&dataset, "raw", "logs-native", "id", &document)?;
    assert_eq!(
        prepared.request().lines().nth(1),
        Some(document.write_compact()?.as_str())
    );
    let collision = br#"{"event":{"dataset":"test.raw"},"container.labels":{"a.b":"x"}}"#;
    let doc = RawDocument::parse(collision)?;
    assert!(!dataset.validate("raw", &doc)?.structure_valid());
    assert!(
        mapping
            .prepare_dataset_create(&dataset, "raw", "logs-native", "id", &doc)
            .is_err()
    );
    Ok(())
}
#[test]
fn native_destination_refuses_saturation_and_backend_invalid_dates() -> Result<(), Error> {
    let f = Fixture::new()?;
    fs::write(
        f.0.join("catalogue/record.ncl"),
        r#"{record="raw",schema={format_version=1,fields={"container.cpu.usage"={},"@timestamp"={},"gen_ai.request.frequency_penalty"={}}}}"#,
    )?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    for (raw, accepted) in [
        (
            r#"{"event":{"dataset":"test.raw"},"container":{"cpu":{"usage":0.1234}},"@timestamp":"2026-11-22T00:00:00.123456789Z"}"#,
            true,
        ),
        (
            r#"{"event":{"dataset":"test.raw"},"container":{"cpu":{"usage":1e30}}}"#,
            false,
        ),
        (
            r#"{"event":{"dataset":"test.raw"},"gen_ai":{"request":{"frequency_penalty":1e400}}}"#,
            false,
        ),
        (
            r#"{"event":{"dataset":"test.raw"},"@timestamp":"2026-11-22t00:00:00Z"}"#,
            false,
        ),
        (
            r#"{"event":{"dataset":"test.raw"},"@timestamp":"2016-12-31T23:59:60Z"}"#,
            false,
        ),
        (r#"{"event":{"dataset":"test.raw"},"@timestamp":1e1}"#, true),
    ] {
        let doc = RawDocument::parse(raw.as_bytes())?;
        assert!(dataset.validate("raw", &doc)?.structure_valid(), "{raw}");
        assert_eq!(
            mapping
                .prepare_dataset_create(&dataset, "raw", "logs-native", "id", &doc)
                .is_ok(),
            accepted,
            "{raw}"
        );
    }
    Ok(())
}
#[test]
fn native_preparation_rejects_wide_limits_and_different_dataset_identity() -> Result<(), Error> {
    use ecspect_core::raw_document::Limits;
    let f = Fixture::new()?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    let raw = format!(
        r#"{{"event":{{"dataset":"test.raw","action":"seen"}},"process":{{"pid":42}},"extra":"{}"}}"#,
        "x".repeat(1_048_576)
    );
    let doc = RawDocument::parse_with_limits(
        raw.as_bytes(),
        Limits {
            max_bytes: 2 * 1024 * 1024,
            ..Default::default()
        },
    )?;
    assert!(
        mapping
            .prepare_dataset_create(&dataset, "raw", "logs-native", "id", &doc)
            .is_err()
    );
    let mut raw = String::from("0");
    for _ in 0..65 {
        raw = format!("[{raw}]");
    }
    let raw = format!(
        r#"{{"event":{{"dataset":"test.raw","action":"seen"}},"process":{{"pid":42}},"extra":{raw}}}"#
    );
    let doc = RawDocument::parse_with_limits(
        raw.as_bytes(),
        Limits {
            max_depth: 100,
            ..Default::default()
        },
    )?;
    assert!(
        mapping
            .prepare_dataset_create(&dataset, "raw", "logs-native", "id", &doc)
            .is_err()
    );
    let config = f.0.join("catalogue/config.ncl");
    fs::write(
        &config,
        fs::read_to_string(&config)?.replace("test.raw", "test.other"),
    )?;
    let other = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let doc = RawDocument::parse(
        br#"{"event":{"dataset":"test.other","action":"seen"},"process":{"pid":42}}"#,
    )?;
    assert!(other.validate("raw", &doc)?.structure_valid());
    assert!(
        mapping
            .prepare_dataset_create(&other, "raw", "logs-native", "id", &doc)
            .is_err()
    );
    Ok(())
}

#[test]
fn destination_refuses_scalar_at_flattened_mapping_even_outside_selected_branch()
-> Result<(), Error> {
    let f = Fixture::new()?;
    fs::write(
        f.0.join("catalogue/record.ncl"),
        r#"{record="raw",schema={format_version=1,fields={"event.action"={cardinality="scalar",allowed_values=["a","b"]}},variant={field="event.action",cases={a={fields={"dll.pe.go_imports"={}}},b={fields={"process.name"={}}}}}}}"#,
    )?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    for (value, accepted) in [
        (r#"{"a.b":"x"}"#, true),
        (r#""unexpected""#, false),
        ("42", false),
    ] {
        let raw = format!(
            r#"{{"event":{{"dataset":"test.raw","action":"b"}},"dll":{{"pe":{{"go_imports":{value}}}}}}}"#
        );
        let doc = RawDocument::parse(raw.as_bytes())?;
        assert_eq!(
            dataset.validate("raw", &doc)?.structure_valid(),
            accepted,
            "{raw}"
        );
        assert_eq!(
            mapping
                .prepare_dataset_create(&dataset, "raw", "logs-native", "id", &doc)
                .is_ok(),
            accepted,
            "{raw}"
        );
    }
    Ok(())
}

#[test]
fn review_unindexed_original_accepts_large_raw_log() -> Result<(), Error> {
    let f = Fixture::new()?;
    fs::write(
        f.0.join("catalogue/record.ncl"),
        r#"{record="raw",schema={format_version=1,fields={"event.action"={required=true,cardinality="scalar"},"event.original"={cardinality="scalar"}}}}"#,
    )?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    let raw = format!(
        r#"{{"event":{{"dataset":"test.raw","action":"seen","original":"{}"}}}}"#,
        "x".repeat(40_000)
    );
    let doc = RawDocument::parse(raw.as_bytes())?;
    assert!(dataset.validate("raw", &doc)?.structure_valid());
    let prepared = mapping.prepare_dataset_create(&dataset, "raw", "logs-native", "id", &doc)?;
    assert_eq!(
        prepared.request().lines().nth(1),
        Some(doc.write_compact()?.as_str())
    );
    Ok(())
}

#[test]
fn review_scaled_float_negative_overflow_is_not_hidden_by_binary_rounding() -> Result<(), Error> {
    let f = Fixture::new()?;
    fs::write(
        f.0.join("catalogue/record.ncl"),
        r#"{record="raw",schema={format_version=1,fields={"event.action"={required=true,cardinality="scalar"},"container.cpu.usage"={cardinality="scalar"}}}}"#,
    )?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    for (token, accepted) in [
        ("-9223372036854776", false),
        ("9223372036854776", false),
        ("-9223372036854775", true),
        ("9223372036854775", false),
        ("9223372036854774", true),
        ("-0.125", true),
    ] {
        let raw = format!(
            r#"{{"event":{{"dataset":"test.raw","action":"seen"}},"container":{{"cpu":{{"usage":{token}}}}}}}"#
        );
        let doc = RawDocument::parse(raw.as_bytes())?;
        assert!(dataset.validate("raw", &doc)?.structure_valid());
        assert_eq!(
            mapping
                .prepare_dataset_create(&dataset, "raw", "logs-native", "id", &doc)
                .is_ok(),
            accepted,
            "{token}"
        );
    }
    Ok(())
}

#[test]
fn review_node_budget_precedes_compact_encoding_of_wide_document() -> Result<(), Error> {
    use ecspect_core::raw_document::Limits;
    let f = Fixture::new()?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    let raw = format!(
        r#"{{"a":"{}","event":{{"dataset":"test.raw","action":"seen"}},"process":{{"pid":1}},"z":[{}]}}"#,
        "x".repeat(1_048_577),
        vec!["null"; 65_536].join(",")
    );
    let doc = RawDocument::parse_with_limits(
        raw.as_bytes(),
        Limits {
            max_bytes: 2_000_000,
            max_depth: 64,
            max_nodes: 70_000,
        },
    )?;
    let result = mapping.prepare_dataset_create(&dataset, "raw", "logs-native", "id", &doc);
    assert!(
        matches!(result,Err(Error::Invalid(ref reason)) if reason.contains("node limit")),
        "node budget must be checked before encoding"
    );
    Ok(())
}

#[test]
fn review_inactive_geo_branch_refuses_deep_coordinate_arrays() -> Result<(), Error> {
    let f = Fixture::new()?;
    fs::write(
        f.0.join("catalogue/record.ncl"),
        r#"{record="raw",schema={format_version=1,fields={"event.action"={required=true,cardinality="scalar",allowed_values=["a","b"]}},variant={field="event.action",cases={a={fields={"client.geo.location"={cardinality="scalar"}}},b={fields={"process.name"={cardinality="scalar"}}}}}}}"#,
    )?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    for (point, accepted) in [
        ("[[[1,2]]]", false),
        ("[[1,2],[3,4]]", true),
        ("[1,2]", true),
        // Native domains refuse null even when the backend would skip it.
        ("[null,[1,2]]", false),
    ] {
        let raw = format!(
            r#"{{"event":{{"dataset":"test.raw","action":"b"}},"client":{{"geo":{{"location":{point}}}}}}}"#
        );
        let doc = RawDocument::parse(raw.as_bytes())?;
        assert_eq!(
            dataset.validate("raw", &doc)?.structure_valid(),
            accepted,
            "{point}"
        );
        assert_eq!(
            mapping
                .prepare_dataset_create(&dataset, "raw", "logs-native", "id", &doc)
                .is_ok(),
            accepted,
            "{point}"
        );
    }
    Ok(())
}

#[test]
fn review_readback_with_error_cannot_confirm_publication() -> Result<(), Error> {
    use ecspect_core::publication::reconcile_raw;
    let doc = RawDocument::parse(br#"{"n":42}"#)?;
    let good = br#"{"_index":"i","_id":"id","found":true,"_source":{"n":42}}"#;
    assert_eq!(
        reconcile_raw("i", "id", &doc, Some((200, good)))["status"],
        "reconciled"
    );
    let bad =
        br#"{"error":{"type":"broken"},"_index":"i","_id":"id","found":true,"_source":{"n":42}}"#;
    assert_eq!(
        reconcile_raw("i", "id", &doc, Some((200, bad)))["status"],
        "unknown"
    );
    Ok(())
}

#[test]
fn review_zero_successful_shards_cannot_confirm_publication() {
    use ecspect_core::publication::assess_bulk_raw;
    let good=br#"{"errors":false,"items":[{"create":{"_index":"i","_id":"id","status":201,"result":"created","_seq_no":0,"_primary_term":1,"_shards":{"total":1,"successful":1,"failed":0}}}]}"#;
    assert_eq!(
        assess_bulk_raw(&[("i", "id")], Some((200, good)))[0]["status"],
        "published"
    );
    let bad=br#"{"errors":false,"items":[{"create":{"_index":"i","_id":"id","status":201,"result":"created","_seq_no":0,"_primary_term":1,"_shards":{"total":1,"successful":0,"failed":0}}}]}"#;
    assert_eq!(
        assess_bulk_raw(&[("i", "id")], Some((200, bad)))[0]["status"],
        "unknown"
    );
}

#[test]
fn review_rejection_with_created_result_cannot_authorize_retry() {
    use ecspect_core::publication::assess_bulk_raw;
    let good=br#"{"errors":true,"items":[{"create":{"_index":"i","_id":"id","status":429,"error":{"type":"busy"}}}]}"#;
    assert_eq!(
        assess_bulk_raw(&[("i", "id")], Some((200, good)))[0]["status"],
        "retryable"
    );
    let bad=br#"{"errors":true,"items":[{"create":{"_index":"i","_id":"id","status":429,"result":"created","error":{"type":"busy"}}}]}"#;
    assert_eq!(
        assess_bulk_raw(&[("i", "id")], Some((200, bad)))[0]["status"],
        "unknown"
    );
}

#[test]
fn review_literal_dictionary_names_refuse_empty_and_whitespace() -> Result<(), Error> {
    let f = Fixture::new()?;
    fs::write(
        f.0.join("catalogue/record.ncl"),
        r#"{record="raw",schema={format_version=1,fields={"event.action"={required=true,cardinality="scalar"},"container.labels"={cardinality="scalar",dictionary_values="string"}}}}"#,
    )?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    for (key, accepted) in [
        ("", false),
        ("   ", false),
        ("\n\t", false),
        ("request\nid", true),
        ("a.b", true),
        ("\u{a0}", true),
        ("\u{1c}", false),
    ] {
        let raw=serde_json::json!({"event":{"dataset":"test.raw","action":"seen"},"container":{"labels":{key:"value"}}}).to_string();
        let doc = RawDocument::parse(raw.as_bytes())?;
        assert!(dataset.validate("raw", &doc)?.structure_valid());
        assert_eq!(
            mapping
                .prepare_dataset_create(&dataset, "raw", "logs-native", "id", &doc)
                .is_ok(),
            accepted,
            "{key:?}"
        );
    }
    Ok(())
}

#[test]
fn review_dictionary_template_covers_line_breaks_without_catching_other_fields() -> Result<(), Error>
{
    let f = Fixture::new()?;
    fs::write(
        f.0.join("catalogue/record.ncl"),
        r#"{record="raw",schema={format_version=1,fields={"event.action"={required=true,cardinality="scalar"},"container.labels"={cardinality="scalar",dictionary_values="string"}}}}"#,
    )?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    let templates = mapping.index_body()["mappings"]["dynamic_templates"]
        .as_array()
        .ok_or_else(|| Error::Invalid("templates absent".into()))?;
    let mut covered = false;
    for template in templates {
        for value in template
            .as_object()
            .ok_or_else(|| Error::Invalid("template absent".into()))?
            .values()
        {
            let pattern = value["path_match"]
                .as_str()
                .ok_or_else(|| Error::Invalid("pattern absent".into()))?;
            let re = regex::Regex::new(pattern).map_err(|e| Error::Invalid(e.to_string()))?;
            assert!(!re.is_match("container.other.request\nid"));
            covered |= re.is_match("container.labels.request\nid");
        }
    }
    assert!(
        covered,
        "literal newline key must match its keyword template"
    );
    Ok(())
}

#[test]
fn native_refusal_keeps_literal_key_pointer_and_array_occurrence() -> Result<(), Error> {
    let f = Fixture::new()?;
    fs::write(
        f.0.join("catalogue/record.ncl"),
        r#"{record="raw",schema={format_version=1,fields={"event.action"={required=true,cardinality="scalar",allowed_values=["a","b"]}},variant={field="event.action",cases={a={fields={"container.labels"={cardinality="scalar",dictionary_values="string"}}},b={fields={"process.name"={cardinality="scalar"}}}}}}}"#,
    )?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    let raw=br#"{"event":{"dataset":"test.raw","action":"b"},"container":{"labels":{"a/b~c":["ok",42]}}}"#;
    let doc = RawDocument::parse(raw)?;
    let report = dataset.validate("raw", &doc)?;
    assert!(!report.structure_valid());
    assert!(
        report
            .diagnostics
            .iter()
            .any(
                |finding| finding.diagnostic.path == "/container/labels/a~1b~0c/1"
                    && finding.source.embedded_authority.is_some()
            )
    );
    let result = mapping.prepare_dataset_create(&dataset, "raw", "logs-native", "id", &doc);
    assert!(
        matches!(result,Err(Error::Invalid(ref reason)) if reason == "native dataset admission refused the document")
    );
    Ok(())
}
