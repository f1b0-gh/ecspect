use ecspect_core::{
    Error, catalogue::Catalogue, dataset::DatasetPlan, elastic::Plan, raw_document::RawDocument,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Result<Self, Error> {
        let root = env::var_os("ECSPECT_TEST_RUN")
            .map(PathBuf::from)
            .unwrap_or_else(env::temp_dir)
            .join(format!(
                "dataset-publication-{}-{}",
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
fn destination() -> Result<Plan, Error> {
    Plan::from_definition(
        json!({"id":"dataset-publication","ecs_version":"9.5.0","correspondences":{},"fields":[
            {"path":"@timestamp","kind":"date","scope":"ecs","required":true,"many":false},
            {"path":"ecs.version","kind":"keyword","scope":"ecs","required":true,"many":false},
            {"path":"event.dataset","kind":"keyword","scope":"ecs","required":true,"many":false},
            {"path":"event.action","kind":"keyword","scope":"ecs","required":true,"many":false},
            {"path":"process.pid","kind":"long","scope":"ecs","required":true,"many":false},
        {"path":"process.args","kind":"keyword","scope":"ecs","required":false,"many":true}
        ]}),
    )
}
fn event(pid: &str, dataset: &str) -> String {
    format!(
        r#"{{"@timestamp":"2026-11-20T00:00:00.000Z","ecs":{{"version":"9.5.0"}},"event":{{"dataset":"{dataset}","action":"observed"}},"process":{{"pid":{pid}}}}}"#
    )
}

#[test]
fn ecs_extra_domains_are_admitted_before_legacy_elastic_preparation() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&fixture.0)?, "release", "datasets/test")?;
    let target = Plan::from_definition(json!({
        "id":"extra-ecs-publication", "ecs_version":"9.5.0", "correspondences":{},
        "fields":[
            {"path":"@timestamp","kind":"date","scope":"ecs","required":true,"many":false},
            {"path":"ecs.version","kind":"keyword","scope":"ecs","required":true,"many":false},
            {"path":"event.dataset","kind":"keyword","scope":"ecs","required":true,"many":false},
            {"path":"event.action","kind":"keyword","scope":"ecs","required":true,"many":false},
            {"path":"process.pid","kind":"long","scope":"ecs","required":true,"many":false},
            {"path":"network.bytes","kind":"long","scope":"ecs","required":false,"many":false}
        ]
    }))?;
    let mut value: Value = serde_json::from_str(&event("42", "test.raw"))?;
    value["network"] = json!({"bytes":9007199254740993_i64});
    let raw = serde_json::to_vec(&value)?;
    let document = RawDocument::parse(&raw)?;
    let good = target.prepare_dataset_create(&dataset, "raw", "logs-test", "id", &document)?;
    assert_eq!(good.receipt()["status"], "prepared");
    assert_eq!(
        good.request().lines().nth(1),
        Some(document.write_compact()?.as_str())
    );
    assert_eq!(good.assess(None)["status"], "unknown");
    for bad in [json!(1.5), Value::Null, json!("42")] {
        value["network"]["bytes"] = bad;
        let raw = serde_json::to_vec(&value)?;
        let document = RawDocument::parse(&raw)?;
        let report = dataset.validate("raw", &document)?;
        assert!(
            !report.structure_valid(),
            "invalid extra ECS field reached legacy destination admission"
        );
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.diagnostic.path == "/network/bytes")
        );
        let error = target
            .prepare_dataset_create(&dataset, "raw", "logs-test", "id", &document)
            .err()
            .ok_or_else(|| Error::Invalid("invalid document produced a request".into()))?;
        assert!(
            error
                .to_string()
                .contains("native dataset admission refused"),
            "{error}"
        );
        assert_eq!(document.write_compact()?.as_bytes(), raw);
    }
    Ok(())
}

#[test]
fn dataset_publication_retains_admission_content_and_reconciliation_identity() -> Result<(), Error>
{
    let fixture = Fixture::new()?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&fixture.0)?, "release", "datasets/test")?;
    let target = destination()?;
    // Compiled plans must not consult Nickel again per document.
    fs::remove_dir_all(fixture.0.join("catalogue"))?;
    for pid in ["42", "9007199254740993", "1e1"] {
        let bytes = event(pid, "test.raw");
        let document = RawDocument::parse(bytes.as_bytes())?;
        let prepared =
            target.prepare_dataset_create(&dataset, "raw", "logs-test", "id", &document)?;
        assert_eq!(prepared.receipt()["status"], "prepared");
        assert_eq!(
            prepared.receipt()["dataset_source_sha256"],
            dataset.source_fingerprint()
        );
        assert_eq!(
            prepared.receipt()["catalogue_sha256"],
            dataset.catalogue_fingerprint()
        );
        assert_eq!(prepared.receipt()["selection"], "raw");
        assert_eq!(
            prepared.receipt()["destination_definition_sha256"],
            target.compatibility()["definition_sha256"]
        );
        let lines: Vec<_> = prepared.request().lines().collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[1], document.write_compact()?);
        let hash = |bytes: &[u8]| -> String {
            Sha256::digest(bytes)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect()
        };
        assert_eq!(
            prepared.receipt()["document_sha256"],
            hash(lines[1].as_bytes())
        );
        assert_eq!(
            prepared.receipt()["request_sha256"],
            hash(prepared.request().as_bytes())
        );
        assert!(prepared.request().ends_with('\n'));
        assert_eq!(
            serde_json::from_str::<Value>(lines[0])?,
            json!({"create":{"_index":"logs-test","_id":"id"}})
        );
        let readback = format!(
            r#"{{"_index":"logs-test","_id":"id","found":true,"_source":{}}}"#,
            lines[1]
        );
        assert_eq!(
            prepared.reconcile(Some((200, readback.as_bytes())))?["status"],
            "reconciled"
        );
        for wrong in [
            readback.replace("\"logs-test\"", "\"other\""),
            readback.replace("\"_id\":\"id\"", "\"_id\":\"other\""),
            readback.replace("\"observed\"", "\"different\""),
        ] {
            assert_ne!(
                prepared.reconcile(Some((200, wrong.as_bytes())))?["status"],
                "reconciled"
            );
        }
        assert_eq!(prepared.assess(None)["status"], "unknown");
        let response=br#"{"errors":false,"items":[{"create":{"_index":"logs-test","_id":"id","status":201,"result":"created","_seq_no":0,"_primary_term":1,"_shards":{"failed":0}}}]}"#;
        assert_eq!(
            prepared.assess(Some((200, response)))["status"],
            "published"
        );
        // Assessing a reply never mutates preparation into a durable acknowledgement.
        assert_eq!(prepared.receipt()["status"], "prepared");
    }
    // The NDJSON newline is framing, not an extra byte of admitted JSON.
    let small = event("42", "test.raw");
    let boundary = small.replace(
        "observed",
        &"a".repeat(1024 * 1024 - small.len() + "observed".len()),
    );
    assert_eq!(boundary.len(), 1024 * 1024);
    let document = RawDocument::parse(boundary.as_bytes())?;
    let prepared =
        target.prepare_dataset_create(&dataset, "raw", "logs-test", "edge", &document)?;
    assert_eq!(prepared.reconcile(None)?["status"], "unknown");
    let full_readback = format!(
        r#"{{"_index":"logs-test","_id":"edge","found":true,"_source":{}}}"#,
        document.write_compact()?
    );
    assert_eq!(
        prepared.reconcile(Some((200, full_readback.as_bytes())))?["status"],
        "reconciled"
    );
    Ok(())
}

#[test]
fn dataset_publication_refuses_source_or_destination_failures_before_preparation()
-> Result<(), Error> {
    let fixture = Fixture::new()?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&fixture.0)?, "release", "datasets/test")?;
    let target = destination()?;
    for (pid, name) in [
        ("-1", "test.raw"),
        ("42", "other"),
        ("9007199254740993e0", "test.raw"),
    ] {
        let raw = event(pid, name);
        let doc = RawDocument::parse(raw.as_bytes())?;
        assert!(
            target
                .prepare_dataset_create(&dataset, "raw", "logs-test", "id", &doc)
                .is_err(),
            "{pid}/{name}"
        );
    }
    let raw = event("42", "test.raw");
    let doc = RawDocument::parse(raw.as_bytes())?;
    for (selection, index, id) in [
        ("missing", "logs-test", "id"),
        ("raw", "BAD", "id"),
        ("raw", "logs-test", ""),
    ] {
        assert!(
            target
                .prepare_dataset_create(&dataset, selection, index, id, &doc)
                .is_err()
        );
    }
    let ordinary = event("42", "test.raw");
    let oversized_tree = ordinary.replace(
        "\"pid\":42",
        &format!("\"pid\":42,\"args\":[{}]", vec!["\"\""; 65_537].join(",")),
    );
    let doc = RawDocument::parse_with_limits(
        oversized_tree.as_bytes(),
        ecspect_core::raw_document::Limits {
            max_nodes: 100_000,
            ..Default::default()
        },
    )?;
    assert!(dataset.validate("raw", &doc)?.structure_valid());
    assert!(
        target
            .bulk_create("logs-test", "id", &doc.to_value_exact()?)
            .is_ok()
    );
    assert!(
        target
            .prepare_dataset_create(&dataset, "raw", "logs-test", "id", &doc)
            .is_err()
    );
    Ok(())
}
