//! CLI for the Nickel reconstruction; commands report their qualification scope.
use ecspect_core::{Error, catalogue::Catalogue, evaluate};
use serde_json::json;
use std::{
    env, fs,
    io::{self, Write},
    path::Path,
    process::ExitCode,
};

mod compatibility_check;
mod data_validation;
mod model_check;
mod schema_export;

fn audit_options(
    options: &[String],
) -> Result<(ecspect_core::conversion::OcsfRelease, bool), Error> {
    use ecspect_core::conversion::OcsfRelease;
    let (version, parallel) = match options {
        [] => return Ok((OcsfRelease::V1_9_0, false)),
        [parallel] if parallel == "--parallel-native" => return Ok((OcsfRelease::V1_9_0, true)),
        [flag, version] if flag == "--ocsf-version" => (version, false),
        [flag, version, parallel]
            if flag == "--ocsf-version" && parallel == "--parallel-native" =>
        {
            (version, true)
        }
        [parallel, flag, version]
            if parallel == "--parallel-native" && flag == "--ocsf-version" =>
        {
            (version, true)
        }
        _ => return Err(Error::Invalid("invalid crosswalk audit options".into())),
    };
    Ok((OcsfRelease::parse(version)?, parallel))
}

fn run() -> Result<ExitCode, Error> {
    let args = env::args_os()
        .skip(1)
        .map(|value| {
            value
                .into_string()
                .map_err(|_| Error::Invalid("arguments must be valid UTF-8".into()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if let [op, root, release, dataset, selection, input, options @ ..] = args.as_slice()
        && op == "check-data"
        && (options.is_empty() || options == ["--flat-keys"])
    {
        return data_validation::check_data(
            Path::new(root),
            release,
            dataset,
            selection,
            Path::new(input),
            !options.is_empty(),
        );
    }
    if let [op, path, members @ ..] = args.as_slice()
        && op == "export-yaml"
        && members.len() <= 1
    {
        let output = ecspect_core::optional_exports::yaml(
            Path::new(path),
            members.first().map(String::as_str),
        )?;
        let mut stdout = io::stdout().lock();
        stdout.write_all(output.as_bytes())?;
        stdout.flush()?;
        return Ok(ExitCode::SUCCESS);
    }
    if let [op, root, selection] = args.as_slice()
        && op == "export-json-schema"
    {
        schema_export::export(Path::new(root), Path::new(selection))?;
        return Ok(ExitCode::SUCCESS);
    }
    let mut conformant = true;
    let value = match args.as_slice() {
        [op, path] if op == "inspect" => evaluate(Path::new(path), None)?,
        [op, path, member] if op == "inspect" => evaluate(Path::new(path), Some(member))?,
        [op, ..] if op == "validate-contract" => return Err(Error::Invalid(
            "event validation via Nickel contracts is unavailable; use check-data ROOT RELEASE_ID DATASET_ID SELECTION_ID INPUT.ndjson [--flat-keys] with a native dataset plan".into())),
        [op, root] if op == "catalogue-index" => {
            let catalogue = Catalogue::load(Path::new(root))?;
            json!({"ecs_version":catalogue.ecs_version(),"entries":catalogue.entries().collect::<Vec<_>>(),
                "qualification":"source ownership/layout only; not full catalogue validation"})
        },
        [op, root] if op == "catalogue-ecs-check" => {
            let report=compatibility_check::check(Path::new(root))?;
            conformant=report["checks_passed"].as_bool().unwrap_or(false);
            report
        },
        [op, root, ids @ ..] if op == "catalogue-ecs-batch" => compatibility_check::batch(Path::new(root),ids)?,
        [op, root] if op == "catalogue-model-check" => model_check::check(Path::new(root))?,
        [op, root, ids @ ..] if op == "catalogue-model-batch" => model_check::batch(Path::new(root),ids)?,
        [op, root, id] if op == "catalogue-get" => Catalogue::load(Path::new(root))?.definition(id)?,
        [op, root, path] if op == "ecs-field-doc" => {
            let docs = ecspect_core::documentation::NativeDocumentation::load(Path::new(root))?;
            let field = docs.get(path).ok_or_else(|| Error::Invalid(format!("unknown native field: {path}")))?;
            json!({"field":field,"qualification":"native field documentation; not a justified source mapping"})
        },
        [op, root, id, path] if op == "catalogue-field" => {
            let catalogue = Catalogue::load(Path::new(root))?;
            let docs = ecspect_core::documentation::NativeDocumentation::load(Path::new(root))?;
            ecspect_core::consultation::field(&catalogue, &docs, id, path)?
        },
        [op, root] if op == "check-bindings" => {
            ecspect_core::admission::check_bindings(Path::new(root))?;
            json!({"binding_admission":true,"full_catalogue_validation":false})
        },
        [op, root, id] if op == "crosswalk-native-prepare" => ecspect_core::crosswalk::prepare_native(Path::new(root), id)?,
        [op, root, flag, version, ids @ ..] if op == "crosswalk-native-prepare-batch" && flag == "--ocsf-version" => {
            let release = ecspect_core::conversion::OcsfRelease::parse(version)?;
            ecspect_core::crosswalk::prepare_native_batch_for_release(Path::new(root), &ids.iter().map(String::as_str).collect::<Vec<_>>(), release)?
        },
        [op, root, ids @ ..] if op == "crosswalk-native-prepare-batch" => ecspect_core::crosswalk::prepare_native_batch(Path::new(root), &ids.iter().map(String::as_str).collect::<Vec<_>>())?,
        [op, root, output, options @ ..] if op == "crosswalk-audit" => {
            let (release, parallel) = audit_options(options)?;
            ecspect_core::crosswalk::audit_for_release(Path::new(root), &env::current_exe()?, Path::new(output), release, parallel)?
        },
        [op, root, audit, output] if op == "site-export" => ecspect_core::site_export::export(Path::new(root), Path::new(audit), Path::new(output))?,
        [op, root, audit, output, flag, version] if op == "site-export" && flag == "--ocsf-version" => ecspect_core::site_export::export_for_release(Path::new(root), Path::new(audit), Path::new(output), ecspect_core::conversion::OcsfRelease::parse(version)?)?,
        [op, details, term] if op == "crosswalk-lookup" => ecspect_core::crosswalk::lookup(Path::new(details), term)?,
        [op, path] if op == "pack-layout" => ecspect_core::compact::pack(&serde_json::from_slice(&fs::read(path)?)?)?,
        [op, path] if op == "unpack-layout" => ecspect_core::compact::unpack(&serde_json::from_slice(&fs::read(path)?)?)?,
        _ => return Err(Error::Invalid("usage: ecspect check-data ROOT RELEASE_ID DATASET_ID SELECTION_ID INPUT.ndjson [--flat-keys] | inspect FILE.ncl [member] | export-yaml FILE.ncl [member] | export-json-schema ROOT SELECTION.json | catalogue-index ROOT | catalogue-model-check ROOT | catalogue-ecs-check ROOT | catalogue-get ROOT ID | ecs-field-doc ROOT PATH | catalogue-field ROOT ID PATH | check-bindings ROOT | crosswalk-audit ROOT OUTPUT [--ocsf-version VERSION] [--parallel-native] | crosswalk-lookup DETAILS.json TERM | site-export ROOT AUDIT OUTPUT [--ocsf-version VERSION] | pack-layout FILE.json | unpack-layout FILE.json\nReconstruction staging: native dataset validation checks structure; full catalogue and semantic equivalence are separate qualifications.".into())),
    };
    let stdout = io::stdout();
    let mut out = stdout.lock();
    serde_json::to_writer(&mut out, &value)?;
    writeln!(out)?;
    out.flush()?;
    Ok(if conformant {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(e) => {
            let stderr = io::stderr();
            let mut err = stderr.lock();
            // The technical exit code remains authoritative if reporting also fails.
            let _ = writeln!(err, "{e}").and_then(|()| err.flush());
            ExitCode::from(2)
        }
    }
}
