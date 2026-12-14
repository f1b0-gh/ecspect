//! Copy into the selected release's ecspect-core examples directory to replay its native registry.
use ecspect_core::{catalogue::Catalogue, observables::Registry, raw_document::RawDocument};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::error::Error;
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, BufReader, Write};
use std::path::Path;

#[derive(Deserialize)]
struct Case {
    name: String,
    case: String,
    event: Value,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let [catalogue_path, cases_path] = args.as_slice() else {
        return Err("Usage: upgrade_observables CATALOGUE_ROOT CASES.json".into());
    };
    let catalogue = Catalogue::load(Path::new(catalogue_path))?;
    let registry = Registry::compile(&catalogue)?;
    let cases: Vec<Case> = serde_json::from_reader(BufReader::new(File::open(cases_path)?))?;
    let positives: BTreeSet<_> = cases
        .iter()
        .filter(|case| case.case == "positive")
        .map(|case| &case.name)
        .collect();
    let declared: BTreeSet<_> = registry.plan().definitions().keys().collect();
    if positives != declared {
        let missing: Vec<_> = declared.difference(&positives).collect();
        let retired: Vec<_> = positives.difference(&declared).collect();
        return Err(format!(
            "Missing positive cases {missing:?}; unregistered recipes {retired:?}"
        )
        .into());
    }

    let mut output = io::BufWriter::new(io::stdout().lock());
    for case in cases {
        let bytes = serde_json::to_vec(&case.event)?;
        let event = RawDocument::parse(&bytes)?;
        let report = registry.extract(&event, &[&case.name], Default::default())?;
        let row = json!({
            "name": case.name,
            "case": case.case,
            "occurrences": report.extraction.occurrences,
            "diagnostics": report.extraction.diagnostics,
        });
        serde_json::to_writer(&mut output, &row)?;
        writeln!(output)?;
    }
    output.flush()?;
    Ok(())
}
