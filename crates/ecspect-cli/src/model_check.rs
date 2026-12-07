//! Recycle Nickel compiler processes: its global identifier interner outlives Context.
use ecspect_core::{Error, catalogue::Catalogue, model, snapshot};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    path::Path,
    process::Command,
};
const BATCH_SIZE: usize = 8;
fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}

pub fn batch(root: &Path, ids: &[String]) -> Result<Value, Error> {
    if !(1..=BATCH_SIZE).contains(&ids.len()) {
        return Err(invalid("model batch must contain 1..8 IDs"));
    }
    if ids.iter().collect::<BTreeSet<_>>().len() != ids.len() {
        return Err(invalid("duplicate model batch ID"));
    }
    let catalogue = Catalogue::load(root)?;
    let mut rows = Vec::new();
    for id in ids {
        let entry = catalogue
            .entries()
            .find(|entry| entry.id == *id)
            .ok_or_else(|| invalid(format!("unknown catalogue id: {id}")))?;
        let definition = catalogue.typed_definition(id)?;
        rows.push(json!({"id":id,"kind":entry.kind,"has_schema":definition.schema().is_some()}));
    }
    Ok(json!(rows))
}

pub fn check(root: &Path) -> Result<Value, Error> {
    let before = snapshot::capture(root)?;
    let catalogue = Catalogue::load(root)?;
    let (supported, unsupported): (Vec<_>, Vec<_>) = catalogue
        .entries()
        .partition(|entry| model::supported(entry.kind));
    let executable = env::current_exe()?;
    let mut kinds = BTreeMap::<_, usize>::new();
    let mut with_schema = 0_usize;
    let mut batches = 0_usize;
    for chunk in supported.chunks(BATCH_SIZE) {
        let output = Command::new(&executable)
            .arg("catalogue-model-batch")
            .arg(root)
            .args(chunk.iter().map(|entry| entry.id.as_str()))
            .output()?;
        if !output.status.success() {
            return Err(invalid(format!(
                "model batch failed ({}): {}",
                output.status,
                String::from_utf8_lossy(&output.stderr)
            )));
        }
        let value: Value = serde_json::from_slice(&output.stdout)?;
        let rows = value
            .as_array()
            .filter(|rows| rows.len() == chunk.len())
            .ok_or_else(|| invalid("model batch receipt count mismatch"))?;
        for (row, entry) in rows.iter().zip(chunk) {
            if row.as_object().is_none_or(|row| row.len() != 3)
                || row["id"] != entry.id
                || row["kind"] != json!(entry.kind)
            {
                return Err(invalid("model batch receipt identity mismatch"));
            }
            let has_schema = row["has_schema"]
                .as_bool()
                .ok_or_else(|| invalid("model batch receipt schema flag missing"))?;
            with_schema += usize::from(has_schema);
            *kinds.entry(entry.kind).or_default() += 1;
        }
        batches += 1;
    }
    if before != snapshot::capture(root)? {
        return Err(invalid("Nickel inputs changed during model check"));
    }
    Ok(
        json!({"decoded":supported.len(),"with_schema":with_schema,"by_kind":kinds,"unsupported":unsupported,
        "semantic_admission":false,"event_validation":false,"scope":"strict typed declaration grammar",
        "source_sha256":before.sha256,"worker_batches":batches,"max_definitions_per_worker":BATCH_SIZE}),
    )
}
