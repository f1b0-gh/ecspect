#![cfg(feature = "analytics")]
#[path = "support/native_parquet.rs"]
mod fixture;
use ecspect_core::Error;
use ecspect_core::raw_document::RawDocument;
use ecspect_sdk_core::parquet_native::layout;
use ecspect_sdk_core::parquet_native::numbers;
use ecspect_sdk_core::parquet_native::records;
use ecspect_sdk_core::parquet_native::rows;
use fixture::{Fixture, compiled, registry};
use records::{BatchLimits, RecordCodec};
use rows::{Cell, RowLimits, Rows};
use std::fs;

const VALID: &[u8] = br#"{"event":{"action":"a","dataset":"test.raw"},"process":{"pid":42}}"#;
fn at_mut<'a>(
    layout: &layout::Layout,
    cell: &'a mut Cell,
    path: &str,
) -> Result<&'a mut Cell, Error> {
    let mut node = &layout.root;
    let mut value = cell;
    for part in path.split('.') {
        let index = node
            .children
            .keys()
            .position(|key| key == part)
            .ok_or_else(|| Error::Invalid("missing test path".into()))?;
        node = node
            .children
            .get(part)
            .ok_or_else(|| Error::Invalid("missing test node".into()))?;
        let Cell::Struct(children) = value else {
            return Err(Error::Invalid("expected test struct".into()));
        };
        value = children
            .get_mut(index)
            .ok_or_else(|| Error::Invalid("missing test slot".into()))?;
    }
    Ok(value)
}

#[test]
fn admitted_batches_share_descriptor_without_publishing_during_preparation() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    let plan = compiled(&fixture)?;
    assert!(plan.validate_raw("raw", VALID)?.structure_valid());
    let codec = RecordCodec::compile(&plan, BatchLimits::default())?;
    let (root, registry) = registry(&fixture)?;
    let precise =
        br#"{"event":{"action":"a","dataset":"test.raw"},"process":{"pid":9.007199254740993e15}}"#;
    let batch = codec.prepare("raw", &[VALID, precise])?;
    assert_eq!(batch.selection(), "raw");
    assert_eq!(batch.cells().len(), 2);
    assert_eq!(fs::read_dir(&root)?.count(), 0);
    registry.publish(codec.descriptor())?;
    let expected = [VALID, precise]
        .into_iter()
        .map(|b| RawDocument::parse(b)?.write_compact())
        .collect::<Result<Vec<_>, Error>>()?;
    assert_eq!(
        codec.restore(
            &registry,
            codec.descriptor().fingerprint(),
            batch.selection(),
            batch.cells()
        )?,
        expected
    );
    assert_eq!(fs::read_dir(root)?.count(), 1);
    Ok(())
}

#[test]
fn dataset_identity_and_native_constraints_are_checked_in_both_directions() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    let plan = compiled(&fixture)?;
    let wrong = br#"{"event":{"action":"a","dataset":"foreign"},"process":{"pid":42}}"#;
    let document = RawDocument::parse(wrong)?;
    assert!(
        plan.base_plan("raw")
            .ok_or_else(|| Error::Invalid("missing test plan".into()))?
            .validate(&document)
            .structure_valid()
    );
    assert!(!plan.validate("raw", &document)?.structure_valid());
    let codec = RecordCodec::compile(&plan, BatchLimits::default())?;
    assert!(codec.prepare("raw", &[wrong]).is_err());
    let invalid = br#"{"event":{"action":"a","dataset":"test.raw"},"process":{"pid":-1}}"#;
    assert!(codec.prepare("raw", &[invalid]).is_err());
    let (_, registry) = registry(&fixture)?;
    registry.publish(codec.descriptor())?;
    let batch = codec.prepare("raw", &[VALID])?;
    for path in ["process.pid", "event.dataset"] {
        let mut cells = batch.cells().to_vec();
        let row = cells
            .first_mut()
            .ok_or_else(|| Error::Invalid("missing test row".into()))?;
        *at_mut(codec.layout(), row, path)? = if path == "process.pid" {
            Cell::Number(numbers::NumberKind::Long.encode(RawDocument::parse(b"-1")?.root())?)
        } else {
            Cell::Text("foreign".into())
        };
        // These remain valid typed storage cells, so native admission is essential.
        Rows::new(codec.layout(), RowLimits::default())?.decode(row)?;
        assert!(
            codec
                .restore(&registry, codec.descriptor().fingerprint(), "raw", &cells)
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn failure_in_a_batch_returns_no_partial_result_and_retry_is_clean() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    let plan = compiled(&fixture)?;
    let codec = RecordCodec::compile(&plan, BatchLimits::default())?;
    let (root, registry) = registry(&fixture)?;
    assert!(codec.prepare("raw", &[VALID, b"{}", VALID]).is_err());
    assert_eq!(fs::read_dir(&root)?.count(), 0);
    let batch = codec.prepare("raw", &[VALID, VALID])?;
    registry.publish(codec.descriptor())?;
    let mut corrupted = batch.cells().to_vec();
    *corrupted
        .last_mut()
        .ok_or_else(|| Error::Invalid("missing test row".into()))? = Cell::Missing;
    assert!(
        codec
            .restore(
                &registry,
                codec.descriptor().fingerprint(),
                "raw",
                &corrupted
            )
            .is_err()
    );
    assert_eq!(
        codec
            .restore(
                &registry,
                codec.descriptor().fingerprint(),
                "raw",
                batch.cells()
            )?
            .len(),
        2
    );
    Ok(())
}

#[test]
fn aggregate_row_byte_and_expanded_cell_limits_apply_before_return() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    let plan = compiled(&fixture)?;
    let exact = BatchLimits {
        max_rows: 2,
        max_bytes: VALID.len() * 2,
        max_cells: 12,
        row: RowLimits::default(),
    };
    let codec = RecordCodec::compile(&plan, exact)?;
    let batch = codec.prepare("raw", &[VALID, VALID])?;
    let (_, registry) = registry(&fixture)?;
    registry.publish(codec.descriptor())?;
    assert_eq!(
        codec
            .restore(
                &registry,
                codec.descriptor().fingerprint(),
                "raw",
                batch.cells()
            )?
            .len(),
        2
    );
    for limits in [
        BatchLimits {
            max_rows: 1,
            ..exact
        },
        BatchLimits {
            max_bytes: VALID.len() * 2 - 1,
            ..exact
        },
        BatchLimits {
            max_cells: 11,
            ..exact
        },
    ] {
        let bounded = RecordCodec::compile(&plan, limits)?;
        assert!(bounded.prepare("raw", &[VALID, VALID]).is_err());
        assert!(
            bounded
                .restore(
                    &registry,
                    codec.descriptor().fingerprint(),
                    "raw",
                    batch.cells()
                )
                .is_err()
        );
    }
    assert!(
        RecordCodec::compile(
            &plan,
            BatchLimits {
                max_cells: 0,
                ..exact
            }
        )
        .is_err()
    );
    assert!(
        RecordCodec::compile(
            &plan,
            BatchLimits {
                max_rows: 4097,
                ..exact
            }
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn unknown_selections_and_missing_foreign_or_corrupt_descriptors_are_refused() -> Result<(), Error>
{
    let fixture = Fixture::new()?;
    let plan = compiled(&fixture)?;
    let codec = RecordCodec::compile(&plan, BatchLimits::default())?;
    let (root, registry) = registry(&fixture)?;
    let batch = codec.prepare("raw", &[VALID])?;
    assert!(
        codec
            .restore(
                &registry,
                codec.descriptor().fingerprint(),
                "raw",
                batch.cells()
            )
            .is_err()
    );
    registry.publish(codec.descriptor())?;
    assert!(codec.prepare("unknown", &[]).is_err());
    assert!(
        codec
            .restore(&registry, codec.descriptor().fingerprint(), "unknown", &[])
            .is_err()
    );
    assert!(
        codec
            .restore(&registry, &"0".repeat(64), "raw", batch.cells())
            .is_err()
    );
    assert!(codec.prepare("raw", &[])?.cells().is_empty());
    assert!(
        codec
            .restore(&registry, codec.descriptor().fingerprint(), "raw", &[])?
            .is_empty()
    );
    let path = root.join(format!("{}.json", codec.descriptor().fingerprint()));
    fs::write(&path, b"corrupt")?;
    assert!(
        codec
            .restore(
                &registry,
                codec.descriptor().fingerprint(),
                "raw",
                batch.cells()
            )
            .is_err()
    );
    fs::write(&path, codec.descriptor().bytes())?;
    assert_eq!(
        codec
            .restore(
                &registry,
                codec.descriptor().fingerprint(),
                "raw",
                batch.cells()
            )?
            .len(),
        1
    );
    Ok(())
}

#[test]
fn changing_to_another_declared_selection_does_not_bypass_its_constraints() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    let manifest = fixture.0.join("catalogue/manifest.ncl");
    fs::write(
        &manifest,
        fs::read_to_string(&manifest)?.replace(
            "entries=[",
            "entries=[{id=\"records/other\",kind=\"record\",module=\"other.ncl\"},",
        ),
    )?;
    let config = fixture.0.join("catalogue/config.ncl");
    fs::write(
        &config,
        fs::read_to_string(&config)?.replace(
            "selections=[",
            "selections=[{kind=\"record\",id=\"other\",name=\"other\"},",
        ),
    )?;
    fs::write(
        fixture.0.join("catalogue/other.ncl"),
        r#"{record="other",schema={format_version=1,fields={"event.action"={required=true,cardinality="scalar"},"process.pid"={required=true,cardinality="scalar",maximum=5}}}}"#,
    )?;
    let plan = compiled(&fixture)?;
    assert!(plan.validate_raw("raw", VALID)?.structure_valid());
    assert!(!plan.validate_raw("other", VALID)?.structure_valid());
    let codec = RecordCodec::compile(&plan, BatchLimits::default())?;
    let (_, registry) = registry(&fixture)?;
    registry.publish(codec.descriptor())?;
    let batch = codec.prepare("raw", &[VALID])?;
    assert!(codec.prepare("other", &[VALID]).is_err());
    assert!(
        codec
            .restore(
                &registry,
                codec.descriptor().fingerprint(),
                "other",
                batch.cells()
            )
            .is_err()
    );
    assert_eq!(
        codec
            .restore(
                &registry,
                codec.descriptor().fingerprint(),
                "raw",
                batch.cells()
            )?
            .len(),
        1
    );
    Ok(())
}

#[test]
fn opaque_json_nodes_do_not_consume_unrelated_retained_batch_cell_slots() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    let path = fixture.0.join("catalogue/record.ncl");
    fs::write(
        &path,
        fs::read_to_string(&path)?.replace(
            "fields={",
            "fields={\"entity.raw.evidence\"={raw_type=\"json\",cardinality=\"scalar\"},",
        ),
    )?;
    let plan = compiled(&fixture)?;
    let payload = (0..60).map(|i| i.to_string()).collect::<Vec<_>>().join(",");
    let text = format!(
        "{{\"event\":{{\"action\":\"a\",\"dataset\":\"test.raw\"}},\"process\":{{\"pid\":42}},\"entity\":{{\"raw\":{{\"evidence\":[{payload}]}}}}}}"
    );
    assert!(plan.validate_raw("raw", text.as_bytes())?.structure_valid());
    // Nine typed cells per row; the 60 raw payload values are one opaque cell.
    // Raw JSON still has its independent, unchanged per-row node ceiling.
    let limits = BatchLimits {
        max_cells: 18,
        ..BatchLimits::default()
    };
    let codec = RecordCodec::compile(&plan, limits)?;
    let standalone =
        Rows::new(codec.layout(), limits.row)?.encode(&RawDocument::parse(text.as_bytes())?)?;
    let (_, registry) = registry(&fixture)?;
    registry.publish(codec.descriptor())?;
    assert_eq!(
        codec
            .restore(
                &registry,
                codec.descriptor().fingerprint(),
                "raw",
                &[standalone.clone(), standalone]
            )?
            .len(),
        2
    );
    let batch = codec.prepare("raw", &[text.as_bytes(), text.as_bytes()])?;
    assert_eq!(batch.cells().len(), 2);
    let smaller = RecordCodec::compile(
        &plan,
        BatchLimits {
            max_cells: 17,
            ..limits
        },
    )?;
    assert!(
        smaller
            .prepare("raw", &[text.as_bytes(), text.as_bytes()])
            .is_err()
    );
    assert!(
        smaller
            .restore(
                &registry,
                codec.descriptor().fingerprint(),
                "raw",
                batch.cells()
            )
            .is_err()
    );
    Ok(())
}
