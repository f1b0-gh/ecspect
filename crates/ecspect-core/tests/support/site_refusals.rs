use ecspect_core::{Error, site_export};
use serde_json::{Value, json};
use std::{fs, path::Path};

pub fn check(root: &Path, audit: &Path) -> Result<(), Error> {
    let source_index: Value =
        serde_json::from_slice(&fs::read(audit.join("source_inventory.json"))?)?;
    let source_row = source_index
        .as_array()
        .and_then(|rows| {
            rows.iter()
                .position(|row| row["canonical"] == "objects.user.attributes.name")
        })
        .ok_or_else(|| Error::Invalid("fixture source row missing".into()))?;
    for (name, pointer, replacement) in [
        ("nickel_inventory.json", String::new(), json!([])),
        ("nickel_inventory.json", "/0/mapping_rows".into(), json!([])),
        (
            "nickel_inventory.json",
            "/0/mapping_rows".into(),
            json!([0, 0]),
        ),
        ("summary.json", "/linked_attributes".into(), json!(2)),
        (
            "source_inventory.json",
            format!("/{source_row}/mapping_rows"),
            json!([999]),
        ),
        (
            "fields.json",
            "/0/nickel_definitions".into(),
            json!(["missing.ncl"]),
        ),
    ] {
        let path = audit.join(name);
        let original = fs::read(&path)?;
        let mut changed: Value = serde_json::from_slice(&original)?;
        let member = changed
            .pointer_mut(&pointer)
            .ok_or_else(|| Error::Invalid(format!("missing fixture member {name}{pointer}")))?;
        *member = replacement;
        fs::write(&path, serde_json::to_vec(&changed)?)?;
        let output = root.join("bad-export");
        let result = site_export::export(root, audit, &output);
        fs::write(path, original)?;
        assert!(
            result.is_err(),
            "accepted invalid audit member {name}{pointer}"
        );
        assert!(!output.exists());
    }
    Ok(())
}
