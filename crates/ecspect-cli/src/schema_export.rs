//! Optional derived output from one explicit native selection.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    validation::{Selection, ValidationPlan},
};
use std::{
    fs::File,
    io::{self, Read, Write},
    path::Path,
};

const MAX_SELECTION_BYTES: u64 = 65_536;

pub(super) fn export(root: &Path, selection: &Path) -> Result<(), Error> {
    let mut bytes = Vec::new();
    File::open(selection)?
        .take(MAX_SELECTION_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_SELECTION_BYTES {
        return Err(Error::Invalid(format!(
            "selection request exceeds {MAX_SELECTION_BYTES} bytes"
        )));
    }
    let selection: Selection = serde_json::from_slice(&bytes)?;
    let catalogue = Catalogue::load(root)?;
    let plan = ValidationPlan::compile(&catalogue, &selection)?;
    let schema = plan.export_json_schema()?;
    // Do not round-trip through Value: the exporter preserves raw numeric bounds.
    // Admission and serialization both finish before the first output byte.
    let mut stdout = io::stdout().lock();
    stdout.write_all(schema.as_bytes())?;
    stdout.write_all(b"\n")?;
    stdout.flush()?;
    Ok(())
}
