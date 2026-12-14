//! Small mapping fixtures against the authenticated, complete OCSF 1.9 source inventory.
use ecspect_core::{Error, crosswalk, evaluate, snapshot};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path};

const OCSF: &str = "reference/ocsf/1.9.0.ncl";
const SCOPE: &str = "crates/ecspect-core/reference/ocsf-scope.ncl";

pub fn install_sources(root: &Path) -> Result<(), Error> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for name in [OCSF, SCOPE] {
        let target = root.join(name);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(source.join(name), target)?;
    }
    Ok(())
}

pub fn write(root: &Path, audit: &Path, mut rows: Vec<Value>, reverse: Value) -> Result<(), Error> {
    let mut links = BTreeMap::<String, Vec<usize>>::new();
    let mut verified = 0;
    for (id, row) in rows.iter_mut().enumerate() {
        row["in_scope"] = json!(true);
        row["delivery_in_scope"] = json!(true);
        row["exclusion_reason"] = Value::Null;
        if row["path_verified"] == true && row["group_verified"] == true {
            let path = row["canonical"]
                .as_str()
                .ok_or_else(|| Error::Invalid("missing fixture canonical".into()))?;
            links.entry(path.to_owned()).or_default().push(id);
            verified += 1;
        }
    }
    let source = evaluate(&root.join(OCSF), None)?;
    let coverage = crosswalk::inventory_source(&source, &links)?;
    let inventory = coverage["source_inventory"]
        .as_array()
        .ok_or_else(|| Error::Invalid("missing fixture inventory".into()))?;
    let counts = json!({
        "ocsf_version":"1.9.0", "semantic_equivalence":"not_certified", "source_attributes":inventory.len(),
        "in_scope_attributes":coverage["in_scope_attributes"], "linked_attributes":coverage["linked_attributes"],
        "unlinked_attributes":coverage["unlinked_attributes"], "excluded_attributes":coverage["excluded_attributes"],
        "mapping_rows":rows.len(), "in_scope_mapping_rows":rows.len(), "excluded_mapping_rows":0,
        "verified_rows":verified, "review_rows":rows.len()-verified,
    });
    fs::create_dir_all(audit)?;
    for (file, value) in [
        (
            "inputs.json",
            serde_json::to_value(snapshot::capture(root)?)?,
        ),
        ("summary.json", counts),
        ("source_inventory.json", Value::Array(inventory.clone())),
        ("fields.json", Value::Array(rows)),
        ("nickel_inventory.json", reverse),
    ] {
        fs::write(audit.join(file), serde_json::to_vec(&value)?)?;
    }
    Ok(())
}
