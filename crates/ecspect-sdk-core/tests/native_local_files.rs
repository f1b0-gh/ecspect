#![cfg(feature = "analytics")]
use ecspect_core::Error;
use ecspect_sdk_core::parquet_native::local_files;
use local_files::LocalFiles;
use std::{
    env, fs,
    io::{Read, Write},
    path::PathBuf,
    process::Command,
    sync::{
        Arc, Barrier,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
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
            "files-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root)?;
        Ok(Self(root))
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn content(store: &LocalFiles, name: &str) -> Result<Vec<u8>, Error> {
    let mut bytes = Vec::new();
    store.read(name)?.read_to_end(&mut bytes)?;
    Ok(bytes)
}
const BYTES: &[u8] = b"typed payload fixture; not a Parquet qualification";
#[test]
fn complete_files_reopen_in_a_new_process_without_overwrite() -> Result<(), Error> {
    if let Some(root) = env::var_os("ECSPECT_FILES_REOPEN") {
        let store = LocalFiles::open(&PathBuf::from(root), 512)?;
        assert_eq!(content(&store, "one.parquet")?, BYTES);
        let called = AtomicBool::new(false);
        let conflict = store.publish("one.parquet", |_| {
            called.store(true, Ordering::Relaxed);
            Ok(())
        });
        assert!(
            matches!(conflict, Err(Error::Io(ref error)) if error.kind() == std::io::ErrorKind::AlreadyExists),
            "unexpected conflict: {conflict:?}"
        );
        assert!(!called.load(Ordering::Relaxed));
        return Ok(());
    }
    let root = Fixture::new()?;
    let store = LocalFiles::open(&root.0, 512)?;
    let receipt = store.publish("one.parquet", |out| {
        out.write_all(BYTES)?;
        Ok(())
    })?;
    assert_eq!(receipt.bytes, BYTES.len() as u64);
    assert_eq!(content(&store, "one.parquet")?, BYTES);
    assert_eq!(fs::read_dir(&root.0)?.count(), 1);
    let output = Command::new(env::current_exe()?)
        .args([
            "--exact",
            "complete_files_reopen_in_a_new_process_without_overwrite",
            "--nocapture",
        ])
        .env("ECSPECT_FILES_REOPEN", &root.0)
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed; 0 failed"));
    Ok(())
}
#[test]
fn encoder_errors_and_ignored_overflow_never_publish_a_partial_file() -> Result<(), Error> {
    let root = Fixture::new()?;
    let store = LocalFiles::open(&root.0, 8)?;
    assert!(
        store
            .publish("error.parquet", |out| {
                out.write_all(b"prefix")?;
                Err(Error::Invalid("encoder failed".into()))
            })
            .is_err()
    );
    assert!(
        store
            .publish("ignored.parquet", |out| {
                out.write_all(b"prefix")?;
                let _ = out.write_all(b"too long");
                let _ = out.flush();
                Ok(())
            })
            .is_err()
    );
    assert!(store.publish("empty.parquet", |_| Ok(())).is_err());
    assert_eq!(fs::read_dir(&root.0)?.count(), 0);
    assert_eq!(
        store
            .publish("ignored.parquet", |out| {
                out.write_all(b"12345678")?;
                Ok(())
            })?
            .bytes,
        8
    );
    assert_eq!(content(&store, "ignored.parquet")?, b"12345678");
    assert!(
        LocalFiles::open(&root.0, 7)?
            .read("ignored.parquet")
            .is_err()
    );
    for limit in [0, LocalFiles::MAX_BYTES + 1] {
        assert!(LocalFiles::open(&root.0, limit).is_err());
    }
    Ok(())
}
#[test]
fn path_escape_links_and_nonregular_files_are_refused() -> Result<(), Error> {
    let root = Fixture::new()?;
    let store = LocalFiles::open(&root.0, 512)?;
    for name in [
        "",
        ".",
        "..",
        "../escape.parquet",
        "dir/file.parquet",
        "/absolute.parquet",
    ] {
        assert!(
            store
                .publish(name, |out| {
                    out.write_all(BYTES)?;
                    Ok(())
                })
                .is_err()
        );
        assert!(store.read(name).is_err());
    }
    let long = "x".repeat(256);
    assert!(store.publish(&long, |_| Ok(())).is_err());
    fs::create_dir(root.0.join("directory.parquet"))?;
    assert!(store.read("directory.parquet").is_err());
    fs::write(root.0.join("empty.parquet"), [])?;
    assert!(store.read("empty.parquet").is_err());
    fs::write(root.0.join("ordinary"), BYTES)?;
    assert!(LocalFiles::open(&root.0.join("ordinary"), 512).is_err());
    assert!(LocalFiles::open(&root.0.join("absent"), 512).is_err());
    assert!(LocalFiles::open(&root.0.join(".."), 512).is_err());
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(root.0.join("ordinary"), root.0.join("link.parquet"))?;
        assert!(store.read("link.parquet").is_err());
        assert!(
            store
                .publish("link.parquet", |out| {
                    out.write_all(b"replacement")?;
                    Ok(())
                })
                .is_err()
        );
        fs::create_dir(root.0.join("real"))?;
        std::os::unix::fs::symlink(root.0.join("real"), root.0.join("linked"))?;
        assert!(LocalFiles::open(&root.0.join("linked"), 512).is_err());
        fs::create_dir(root.0.join("real/child"))?;
        assert!(LocalFiles::open(&root.0.join("linked/child"), 512).is_err());
        assert_eq!(fs::read(root.0.join("ordinary"))?, BYTES);
    }
    Ok(())
}
#[test]
fn contention_installs_one_complete_file_without_overwrite() -> Result<(), Error> {
    let root = Fixture::new()?;
    let store = LocalFiles::open(&root.0, 512)?;
    let barrier = Arc::new(Barrier::new(8));
    let results = thread::scope(|scope| {
        let mut handles = Vec::new();
        for index in 0..8 {
            let store = &store;
            let barrier = Arc::clone(&barrier);
            handles.push(scope.spawn(move || {
                let bytes = format!("complete payload {index}");
                let result = store.publish("race.parquet", |out| {
                    out.write_all(bytes.as_bytes())?;
                    barrier.wait();
                    Ok(())
                });
                (bytes, result)
            }));
        }
        handles
            .into_iter()
            .map(|h| {
                h.join()
                    .map_err(|_| Error::Invalid("publisher thread panicked".into()))
            })
            .collect::<Result<Vec<_>, Error>>()
    })?;
    let winners: Vec<_> = results
        .iter()
        .filter(|(_, result)| result.is_ok())
        .collect();
    assert_eq!(winners.len(), 1);
    for (_, result) in &results {
        if let Err(error) = result {
            assert!(
                matches!(error, Error::Io(io) if io.kind() == std::io::ErrorKind::AlreadyExists)
            );
        }
    }
    let (expected, _) = winners
        .first()
        .ok_or_else(|| Error::Invalid("no winning publisher".into()))?;
    assert_eq!(content(&store, "race.parquet")?, expected.as_bytes());
    assert_eq!(fs::read_dir(&root.0)?.count(), 1);
    Ok(())
}
#[test]
fn confirmation_requires_the_expected_content_and_keeps_the_existing_file() -> Result<(), Error> {
    let root = Fixture::new()?;
    let store = LocalFiles::open(&root.0, 512)?;
    store.publish("confirm.parquet", |out| {
        out.write_all(BYTES)?;
        Ok(())
    })?;
    assert!(
        store
            .confirm("confirm.parquet", |_| Err(Error::Invalid(
                "foreign publication".into()
            )))
            .is_err()
    );
    assert_eq!(content(&store, "confirm.parquet")?, BYTES);
    let receipt = store.confirm("confirm.parquet", |file| {
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        if bytes != BYTES {
            return Err(Error::Invalid("publication differs".into()));
        }
        Ok(())
    })?;
    assert_eq!(receipt.bytes, BYTES.len() as u64);
    assert!(store.publish("confirm.parquet", |_| Ok(())).is_err());
    assert_eq!(fs::read_dir(&root.0)?.count(), 1);
    Ok(())
}
