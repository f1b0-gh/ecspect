use super::*;
use serde_json::json;
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

const ENTRY: &str = "correspondences/native/example.ncl";
const SEED: &str = "correspondences/native/seed.ncl";
const LITERAL: &str = r#"{ source = { version = "1.9.0" },
    rules = [{ operation = "lowercase_string", verify_guarded_target = true }],
    routes = [{ context = [{ predicate = "nonempty_text", path = "network.protocol" }] }] }"#;

struct Fixture(PathBuf);

impl Fixture {
    fn new(entry: &str) -> Result<Self, Error> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let parent = std::env::var_os("ECSPECT_TEST_RUN")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        let path = parent.join(format!(
            "audit-declaration-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path)?;
        let fixture = Self(path);
        for name in [
            "catalogue",
            "reference",
            "correspondences/native",
            "correspondences/library",
        ] {
            fs::create_dir_all(fixture.0.join(name))?;
        }
        fs::write(fixture.0.join(ENTRY), entry)?;
        fs::write(fixture.0.join(SEED), LITERAL)?;
        fs::write(
            fixture.0.join("correspondences/library/f.ncl"),
            "fun x => x",
        )?;
        Ok(fixture)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn expected() -> Value {
    json!({"source":{"version":"1.9.0"},
        "rules":[{"operation":"lowercase_string","verify_guarded_target":true}],
        "routes":[{"context":[{"predicate":"nonempty_text","path":"network.protocol"}]}]})
}

#[test]
fn audit_preserves_the_same_authored_values_for_composed_and_literal_declarations()
-> Result<(), Error> {
    for entry in [
        LITERAL,
        "(import \"../library/f.ncl\") (import \"seed.ncl\")",
    ] {
        let fixture = Fixture::new(entry)?;
        let snapshot = crate::snapshot::capture(&fixture.0)?;
        assert_eq!(read_declaration(&fixture.0, &snapshot, ENTRY)?, expected());
        assert_eq!(crate::snapshot::capture(&fixture.0)?, snapshot);
    }
    Ok(())
}

#[test]
fn audit_refuses_hidden_imports_outside_the_snapshot_even_when_not_exported() -> Result<(), Error> {
    for entry in [
        "{ ignored | not_exported = import \"missing.ncl\", answer = 42 }",
        "if true then { answer = 42 } else import \"../../../outside.ncl\"",
    ] {
        let fixture = Fixture::new(entry)?;
        let snapshot = crate::snapshot::capture(&fixture.0)?;
        assert!(read_declaration(&fixture.0, &snapshot, ENTRY).is_err());
    }
    Ok(())
}

#[test]
fn audit_refuses_entry_bytes_changed_after_capture() -> Result<(), Error> {
    let fixture = Fixture::new(LITERAL)?;
    let snapshot = crate::snapshot::capture(&fixture.0)?;
    assert_eq!(read_declaration(&fixture.0, &snapshot, ENTRY)?, expected());
    fs::write(
        fixture.0.join(ENTRY),
        "{ source = { version = \"replacement\" } }",
    )?;
    assert!(read_declaration(&fixture.0, &snapshot, ENTRY).is_err());
    Ok(())
}

#[test]
fn audit_refuses_transitive_bytes_changed_after_capture() -> Result<(), Error> {
    let fixture = Fixture::new("import \"seed.ncl\"")?;
    let snapshot = crate::snapshot::capture(&fixture.0)?;
    assert_eq!(read_declaration(&fixture.0, &snapshot, ENTRY)?, expected());
    fs::write(
        fixture.0.join(SEED),
        "{ source = { version = \"replacement\" } }",
    )?;
    assert!(read_declaration(&fixture.0, &snapshot, ENTRY).is_err());
    Ok(())
}
