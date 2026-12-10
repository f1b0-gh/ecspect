#![cfg(all(feature = "analytics", target_os = "linux"))]
#[path = "support/native_parquet.rs"]
mod fixture;

use ecspect_sdk_core::{
    Error,
    parquet_native::{
        ParquetDataset,
        clustering::{BatchOrder, ClusteringPolicy},
    },
};
use fixture::{Fixture, compiled, registry};
use std::fs;

const A: &[u8] = br#"{"event":{"dataset":"test.raw","action":"a"},"process":{"pid":1}}"#;
const B: &[u8] = br#"{"event":{"dataset":"test.raw","action":"b"},"process":{"pid":2}}"#;
const ARRIVAL: BatchOrder<'static> = BatchOrder::Arrival { rows_per_file: 1 };

#[test]
fn invalid_later_part_discards_entire_stage_and_leaves_identity_available() -> Result<(), Error> {
    let f = Fixture::new()?;
    let plan = compiled(&f)?;
    let writer = ParquetDataset::compile(&plan)?;
    let (registry_root, registry) = registry(&f)?;
    let batches = f.0.join("batches");
    fs::create_dir(&batches)?;
    let dest = batches.join("append-1");
    assert!(
        writer
            .write_batch(&dest, &registry, "raw", &[A, b"{}"], ARRIVAL)
            .is_err()
    );
    assert_eq!(fs::read_dir(&batches)?.count(), 0);
    assert_eq!(fs::read_dir(registry_root)?.count(), 0);
    for (docs, order) in [
        (&[][..], ARRIVAL),
        (
            &[A][..],
            BatchOrder::Arrival {
                rows_per_file: 4097,
            },
        ),
        (
            &[A][..],
            BatchOrder::EventTime {
                policy: ClusteringPolicy::new(1, None)?,
                event_micros: &[],
            },
        ),
    ] {
        assert!(
            writer
                .write_batch(&dest, &registry, "raw", docs, order)
                .is_err()
        );
    }
    let parts = writer.write_batch(&dest, &registry, "raw", &[A, B], ARRIVAL)?;
    assert_eq!(parts.len(), 2);
    assert_eq!(writer.read(&parts[0], &registry)?.len(), 1);
    Ok(())
}

#[test]
fn retries_verify_all_immutable_parts_and_refuse_conflicts() -> Result<(), Error> {
    let f = Fixture::new()?;
    let plan = compiled(&f)?;
    let writer = ParquetDataset::compile(&plan)?;
    let (_, registry) = registry(&f)?;
    let batches = f.0.join("batches");
    fs::create_dir(&batches)?;
    let dest = batches.join("append");
    let write = |docs: &[&[u8]]| writer.write_batch(&dest, &registry, "raw", docs, ARRIVAL);
    fs::create_dir(&dest)?;
    assert!(write(&[A, B]).is_err());
    assert_eq!(fs::read_dir(&dest)?.count(), 0);
    fs::remove_dir(&dest)?;
    let paths = write(&[A, B])?;
    assert_eq!(write(&[A, B])?, paths);
    assert!(write(&[A, A]).is_err());
    assert!(write(&[A]).is_err());
    assert_eq!(write(&[A, B])?, paths);
    let original = fs::read(&paths[1])?;
    let mut damaged = original.clone();
    damaged[0] ^= 1;
    fs::write(&paths[1], &damaged)?;
    assert!(write(&[A, B]).is_err());
    assert_eq!(fs::read(&paths[1])?, damaged);
    fs::write(&paths[1], original)?;
    fs::write(dest.join("extra"), b"foreign")?;
    assert!(write(&[A, B]).is_err());
    assert_eq!(fs::read_dir(&batches)?.count(), 1);
    Ok(())
}

#[test]
fn concurrent_conflicting_appends_install_exactly_one_complete_batch() -> Result<(), Error> {
    let f = Fixture::new()?;
    let plan = compiled(&f)?;
    let writer = ParquetDataset::compile(&plan)?;
    let (_, registry) = registry(&f)?;
    let dest = f.0.join("race");
    let start = std::sync::Barrier::new(2);
    let write = |docs: &[&[u8]]| {
        start.wait();
        writer.write_batch(&dest, &registry, "raw", docs, ARRIVAL)
    };
    std::thread::scope(|scope| {
        let other = scope.spawn(|| write(&[B, A]));
        let first = write(&[A, B]);
        let second = other
            .join()
            .map_err(|_| Error::Invalid("writer thread failed".into()))?;
        assert_ne!(first.is_ok(), second.is_ok());
        let expected: [&[u8]; 2] = if first.is_ok() { [A, B] } else { [B, A] };
        let parts = writer.write_batch(&dest, &registry, "raw", &expected, ARRIVAL)?;
        assert_eq!(parts.len(), 2);
        Ok(())
    })
}
