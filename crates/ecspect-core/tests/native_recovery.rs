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

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn input() -> &'static [u8] {
    br#"{"event":{"dataset":"test.raw","action":"seen"},"process":{"pid":9.007199254740993e15},"extra":{"large":1e400,"literal.key":[{"n":1},{"n":2}]}}"#
}
fn checkpoint(mapping: &NativeMapping, dataset: &DatasetPlan) -> Result<Vec<u8>, Error> {
    mapping
        .prepare_dataset_create(
            dataset,
            "raw",
            "logs-recovery",
            "id",
            &RawDocument::parse(input())?,
        )?
        .checkpoint()
}
#[test]
fn recovery_survives_owner_loss_and_preserves_exact_readback() -> Result<(), Error> {
    let f = Fixture::new()?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    let saved = checkpoint(&mapping, &dataset)?;
    let receipt: Value = serde_json::from_slice(&saved)?;
    assert_ne!(
        receipt["receipt"]["input_document_sha256"],
        receipt["receipt"]["document_sha256"]
    );
    fs::write(f.0.join("checkpoint.json"), &saved)?;
    drop(mapping);
    drop(dataset);
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    let recovered =
        mapping.restore_dataset_create(&dataset, &fs::read(f.0.join("checkpoint.json"))?)?;
    assert_eq!(recovered.receipt(), &receipt["receipt"]);
    assert_eq!(recovered.assess(None)["status"], "unknown");
    let original = std::str::from_utf8(input()).map_err(|e| Error::Invalid(e.to_string()))?;
    let readback =
        format!(r#"{{"_index":"logs-recovery","_id":"id","found":true,"_source":{original}}}"#);
    assert_eq!(
        recovered.reconcile(Some((200, readback.as_bytes())))?["status"],
        "reconciled"
    );
    for response in [
        None,
        Some((404, br#"{"found":false}"#.as_slice())),
        Some((
            200,
            br#"{"_index":"elsewhere","_id":"id","found":true,"_source":{}}"#.as_slice(),
        )),
    ] {
        assert_ne!(recovered.reconcile(response)?["status"], "reconciled");
    }
    let changed = readback.replace("9.007199254740993e15", "9007199254740992");
    assert_ne!(
        recovered.reconcile(Some((200, changed.as_bytes())))?["status"],
        "reconciled"
    );
    Ok(())
}
#[test]
fn recovery_refuses_corruption_and_foreign_identity() -> Result<(), Error> {
    let f = Fixture::new()?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    let saved = checkpoint(&mapping, &dataset)?;
    let original: Value = serde_json::from_slice(&saved)?;
    for field in [
        "status",
        "format",
        "index",
        "id",
        "dataset",
        "selection",
        "dataset_source_sha256",
        "catalogue_sha256",
        "catalogue_version",
        "ecs_version",
        "document_sha256",
        "request_sha256",
        "destination_mapping_sha256",
        "integer_encoding",
        "native_validation",
        "destination_preflight",
        "index_precision",
        "backend_acceptance",
        "input_document_sha256",
    ] {
        let mut altered = original.clone();
        altered["receipt"][field] = json!("wrong");
        assert!(
            mapping
                .restore_dataset_create(&dataset, &serde_json::to_vec(&altered)?)
                .is_err(),
            "{field}"
        );
    }
    for key in ["receipt", "request", "format"] {
        let mut altered = original.clone();
        altered
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("object".into()))?
            .remove(key);
        assert!(
            mapping
                .restore_dataset_create(&dataset, &serde_json::to_vec(&altered)?)
                .is_err()
        );
    }
    let mut altered = original.clone();
    altered["unrecognized"] = json!(true);
    assert!(
        mapping
            .restore_dataset_create(&dataset, &serde_json::to_vec(&altered)?)
            .is_err()
    );
    let mut altered = original.clone();
    altered["receipt"]["unrecognized"] = json!(true);
    assert!(
        mapping
            .restore_dataset_create(&dataset, &serde_json::to_vec(&altered)?)
            .is_err()
    );
    let mut altered = original.clone();
    altered["format"] = json!("future-version");
    assert!(
        mapping
            .restore_dataset_create(&dataset, &serde_json::to_vec(&altered)?)
            .is_err()
    );
    for raw in [
        b"{".as_slice(),
        b"null".as_slice(),
        br#"{"format":"a","format":"b"}"#.as_slice(),
    ] {
        assert!(mapping.restore_dataset_create(&dataset, raw).is_err());
    }
    let duplicate = String::from_utf8(saved.clone())
        .map_err(|e| Error::Invalid(e.to_string()))?
        .replacen(
            "\"status\":\"prepared\"",
            "\"status\":\"prepared\",\"status\":\"prepared\"",
            1,
        );
    assert!(
        mapping
            .restore_dataset_create(&dataset, duplicate.as_bytes())
            .is_err()
    );
    fs::write(
        f.0.join("catalogue/record.ncl"),
        r#"{record="raw",schema={format_version=1,fields={"event.action"={required=true,cardinality="scalar"},"process.pid"={required=true,cardinality="scalar",minimum=1}}}}"#,
    )?;
    let other = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    assert!(mapping.restore_dataset_create(&other, &saved).is_err());
    assert!(
        NativeMapping::from_dataset(&other)?
            .restore_dataset_create(&other, &saved)
            .is_err()
    );
    Ok(())
}
#[test]
fn recovery_revalidates_payload_even_if_hashes_are_recomputed() -> Result<(), Error> {
    let f = Fixture::new()?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    let original: Value = serde_json::from_slice(&checkpoint(&mapping, &dataset)?)?;
    let request = original["request"]
        .as_str()
        .ok_or_else(|| Error::Invalid("request".into()))?;
    for bad in [
        request.replace("9007199254740993", "-1"),
        request.replace("9007199254740993", "9.007199254740993e15"),
        request.replace(
            "\"pid\":9007199254740993",
            "\"pid\":9007199254740993,\"pid\":9007199254740993",
        ),
        request.replace("\"create\"", "\"index\""),
        format!("{request}{request}"),
        request.trim_end().to_owned(),
    ] {
        let mut altered = original.clone();
        altered["receipt"]["request_sha256"] = json!(digest(bad.as_bytes()));
        if let Some((_, tail)) = bad.split_once('\n') {
            altered["receipt"]["document_sha256"] =
                json!(digest(tail.strip_suffix('\n').unwrap_or(tail).as_bytes()));
        }
        altered["request"] = json!(bad);
        assert!(
            mapping
                .restore_dataset_create(&dataset, &serde_json::to_vec(&altered)?)
                .is_err()
        );
    }
    Ok(())
}
#[test]
fn recovery_bounds_envelope_and_decoded_request() -> Result<(), Error> {
    let f = Fixture::new()?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    let original: Value = serde_json::from_slice(&checkpoint(&mapping, &dataset)?)?;
    let mut wide = original.clone();
    wide["request"] = json!(" ".repeat(1024 * 1024 + 4097));
    assert!(
        mapping
            .restore_dataset_create(&dataset, &serde_json::to_vec(&wide)?)
            .is_err()
    );
    assert!(
        mapping
            .restore_dataset_create(&dataset, &vec![b' '; 8 * 1024 * 1024 + 1])
            .is_err()
    );
    let deep = format!("{}0{}", "[".repeat(10), "]".repeat(10));
    assert!(
        mapping
            .restore_dataset_create(&dataset, deep.as_bytes())
            .is_err()
    );
    // Envelope escaping can legitimately exceed the ordinary document byte budget.
    let payload = format!(
        r#"{{"event":{{"dataset":"test.raw","action":"seen"}},"process":{{"pid":42}},"extra":"{}"}}"#,
        "\\\"".repeat(280_000)
    );
    let prepared = mapping.prepare_dataset_create(
        &dataset,
        "raw",
        "logs-recovery",
        "id",
        &RawDocument::parse(payload.as_bytes())?,
    )?;
    let checkpoint = prepared.checkpoint()?;
    assert!(checkpoint.len() > 1024 * 1024);
    assert_eq!(
        mapping
            .restore_dataset_create(&dataset, &checkpoint)?
            .receipt(),
        prepared.receipt()
    );
    Ok(())
}

#[test]
fn review_recovered_create_keeps_contradictory_receipts_unknown() -> Result<(), Error> {
    let f = Fixture::new()?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    let saved = checkpoint(&mapping, &dataset)?;
    let recovered = mapping.restore_dataset_create(&dataset, &saved)?;
    let original = std::str::from_utf8(input()).map_err(|e| Error::Invalid(e.to_string()))?;
    let readback = format!(
        r#"{{"error":{{"type":"broken"}},"_index":"logs-recovery","_id":"id","found":true,"_source":{original}}}"#
    );
    assert_eq!(
        recovered.reconcile(Some((200, readback.as_bytes())))?["status"],
        "unknown"
    );
    for response in [
        br#"{"errors":false,"items":[{"create":{"_index":"logs-recovery","_id":"id","status":201,"result":"created","_seq_no":0,"_primary_term":1,"_shards":{"total":1,"successful":0,"failed":0}}}]}"#.as_slice(),
        br#"{"errors":true,"items":[{"create":{"_index":"logs-recovery","_id":"id","status":429,"result":"created","error":{"type":"busy"}}}]}"#.as_slice(),
    ] {
        assert_eq!(recovered.assess(Some((200,response)))["status"],"unknown");
    }
    Ok(())
}
