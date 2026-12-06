use super::*;
use crate::packages::{compose, staging::Stage};
use serde_json::{Value, json};
use std::{fs, path::Path};

fn fixture(sources: &[(&str, &str)]) -> Result<Stage, Error> {
    let stage = Stage::temporary(&[])?;
    for name in ["catalogue", "reference", "correspondences"] {
        fs::create_dir(stage.root.join(name))?;
    }
    for (name, text) in sources {
        compose::write(&stage.root, name, text.as_bytes())?;
    }
    Ok(stage)
}

const ENTRY: &str = "correspondences/native/example.ncl";

fn value(root: &Path) -> Result<Value, Error> {
    let before = crate::snapshot::capture(root)?;
    decode(root, &before, ENTRY, &fs::read(root.join(ENTRY))?)
}

#[test]
fn composed_values_equal_literal_metadata_and_keep_import_text() -> Result<(), Error> {
    let stage = fixture(&[
        (ENTRY, "(import \"../library/f.ncl\") (import \"seed.ncl\")"),
        (
            "correspondences/library/f.ncl",
            "fun x => { answer = x + 1, text = \"import is ordinary text\" }",
        ),
        ("correspondences/native/seed.ncl", "41"),
    ])?;
    assert_eq!(
        value(&stage.root)?,
        json!({"answer":42,"text":"import is ordinary text"})
    );
    compose::write(
        &stage.root,
        ENTRY,
        b"{answer = 42, text = \"import is ordinary text\"}",
    )?;
    assert_eq!(
        value(&stage.root)?,
        json!({"answer":42,"text":"import is ordinary text"})
    );
    Ok(())
}

#[test]
fn standalone_metadata_still_refuses_imports() {
    assert!(crate::packages::capture::metadata::<Value>(b"import \"seed.ncl\"").is_err());
}

#[test]
fn hidden_imports_cannot_escape_capture_or_choose_another_format() -> Result<(), Error> {
    for source in [
        "if true then {} else import \"missing.ncl\"",
        "if true then {} else import \"../../../outside.ncl\"",
        "if true then {} else import \"/etc/passwd\"",
        "if true then {} else import \"data.json\" as 'Json",
        "if true then {} else import \"https://example.invalid/a.ncl\"",
        "{ ignored | not_exported = import \"missing.ncl\", answer = 42 }",
    ] {
        let stage = fixture(&[(ENTRY, source)])?;
        assert!(
            value(&stage.root).is_err(),
            "accepted hidden import: {source}"
        );
    }
    Ok(())
}

#[test]
fn cycles_and_missing_snapshot_members_refuse() -> Result<(), Error> {
    let stage = fixture(&[
        (ENTRY, "import \"a.ncl\""),
        ("correspondences/native/a.ncl", "import \"example.ncl\""),
    ])?;
    assert!(value(&stage.root).is_err());
    compose::write(&stage.root, "correspondences/native/a.ncl", b"42")?;
    let mut before = crate::snapshot::capture(&stage.root)?;
    before.files.remove("correspondences/native/a.ncl");
    assert!(
        decode::<Value>(
            &stage.root,
            &before,
            ENTRY,
            &fs::read(stage.root.join(ENTRY))?
        )
        .is_err()
    );
    assert_eq!(value(&stage.root)?, json!(42));
    Ok(())
}

#[test]
fn stale_entry_and_transitive_sources_are_rejected() -> Result<(), Error> {
    let stage = fixture(&[
        (ENTRY, "import \"a.ncl\""),
        ("correspondences/native/a.ncl", "42"),
    ])?;
    let before = crate::snapshot::capture(&stage.root)?;
    let entry = fs::read(stage.root.join(ENTRY))?;
    compose::write(&stage.root, "correspondences/native/a.ncl", b"43")?;
    assert!(decode::<Value>(&stage.root, &before, ENTRY, &entry).is_err());
    compose::write(&stage.root, "correspondences/native/a.ncl", b"42")?;
    assert!(decode::<Value>(&stage.root, &before, ENTRY, b"44").is_err());
    assert_eq!(value(&stage.root)?, json!(42));
    Ok(())
}

#[cfg(unix)]
#[test]
fn symlink_created_after_snapshot_is_rejected() -> Result<(), Error> {
    let stage = fixture(&[
        (ENTRY, "import \"a.ncl\""),
        ("correspondences/native/a.ncl", "42"),
    ])?;
    let before = crate::snapshot::capture(&stage.root)?;
    let entry = fs::read(stage.root.join(ENTRY))?;
    let target = stage.root.join("correspondences/native/a.ncl");
    fs::rename(&target, stage.root.join("original.ncl"))?;
    std::os::unix::fs::symlink(stage.root.join("original.ncl"), &target)?;
    assert!(decode::<Value>(&stage.root, &before, ENTRY, &entry).is_err());
    Ok(())
}

#[test]
fn file_count_and_total_capture_bytes_are_bounded() -> Result<(), Error> {
    let stage = fixture(&[(ENTRY, "import \"0.ncl\"")])?;
    for index in 0..63 {
        let source = if index == 62 {
            "42".to_owned()
        } else {
            format!("import \"{}.ncl\"", index + 1)
        };
        compose::write(
            &stage.root,
            &format!("correspondences/native/{index}.ncl"),
            source.as_bytes(),
        )?;
    }
    assert_eq!(value(&stage.root)?, json!(42));
    compose::write(
        &stage.root,
        "correspondences/native/62.ncl",
        b"import \"63.ncl\"",
    )?;
    compose::write(&stage.root, "correspondences/native/63.ncl", b"42")?;
    assert!(value(&stage.root).is_err());
    // Five individually admissible files, but their closure exceeds one MiB.
    let large = fixture(&[(ENTRY, "import \"0.ncl\"")])?;
    for index in 0..5 {
        let expression = if index == 4 {
            "42".to_owned()
        } else {
            format!("import \"{}.ncl\"", index + 1)
        };
        let source = format!("# {}\n{expression}", "x".repeat(220_000));
        compose::write(
            &large.root,
            &format!("correspondences/native/{index}.ncl"),
            source.as_bytes(),
        )?;
    }
    assert!(value(&large.root).is_err());
    compose::write(
        &large.root,
        "correspondences/native/0.ncl",
        format!("# {}\n42", "x".repeat(256 * 1024)).as_bytes(),
    )?;
    assert!(value(&large.root).is_err());
    Ok(())
}

#[test]
fn composed_numeric_export_keeps_exactness_checks() -> Result<(), Error> {
    let stage = fixture(&[
        (ENTRY, "import \"a.ncl\""),
        ("correspondences/native/a.ncl", "1 / 3"),
    ])?;
    assert!(value(&stage.root).is_err());
    compose::write(&stage.root, "correspondences/native/a.ncl", b"42")?;
    assert_eq!(value(&stage.root)?, json!(42));
    Ok(())
}
