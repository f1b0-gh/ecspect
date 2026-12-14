use ecspect_core::{catalogue::Catalogue, dataset::DatasetPlan};
use serde_json::Value;
use std::{
    env, fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

type TestResult = Result<(), Box<dyn std::error::Error>>;
static NEXT: AtomicUsize = AtomicUsize::new(0);
const VALID: &str = r#"{"event":{"dataset":"test.native"},"process":{"pid":9007199254740992}}"#;
const RELEASE: &str = r#"{format_version=2,version="V20261111",stage="candidate",predecessor="V20261031.1",ecs={version="9.5.0",sha256="bc671f69376d43cf82fce42396ee6b5eb0237830022d2dd78584e7a9940066e4"},ocsf={version="1.9.0",sha256="b124383abb10ae01eaceae29e3ef19b94a032283506302c5360397192bc011ed"},alignment="in_progress",notes={summary="fixture",scope=["selected structure"],changes=["native plans"],compatibility={status="unassessed",detail="no semantic claim"},migration=[],exceptions=[{scope="OCSF",disposition="pending",reason="not qualified",impact="no equivalence claim"}]}}"#;

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
impl Fixture {
    fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let parent = env::var_os("ECSPECT_TEST_RUN")
            .map(PathBuf::from)
            .unwrap_or_else(env::temp_dir);
        Self::at(parent.join(format!(
            "native-cli-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        )))
    }
    fn at(path: PathBuf) -> Result<Self, Box<dyn std::error::Error>> {
        fs::create_dir(&path)?;
        let f = Self(path);
        fs::create_dir(f.0.join("catalogue"))?;
        fs::create_dir(f.0.join("correspondences"))?;
        fs::create_dir_all(f.0.join("reference/ecs"))?;
        let reference = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ecspect-core/reference");
        for name in ["ecs/9.5.0.ncl", "compatibility-policy.ncl"] {
            fs::copy(reference.join(name), f.0.join("reference").join(name))?;
        }
        fs::write(
            f.0.join("catalogue/manifest.ncl"),
            r#"{format_version=1,ecs_version="9.5.0",entries=[{id="release",kind="release",module="release.ncl"},{id="records/pid",kind="record",module="record.ncl"},{id="datasets/test",kind="dataset_config",module="dataset.ncl"}]}"#,
        )?;
        fs::write(f.0.join("catalogue/release.ncl"), RELEASE)?;
        fs::write(
            f.0.join("catalogue/record.ncl"),
            r#"{record="pid",schema={format_version=1,fields={"process.pid"={required=true,cardinality="scalar",minimum=9007199254740992,maximum=9007199254740992}}}}"#,
        )?;
        fs::write(
            f.0.join("catalogue/dataset.ncl"),
            r#"{format_version=1,dataset="test.native",catalogue_version="V20261111",ecs_version="9.5.0",roles_populated=[],selections=[{kind="record",id="pid",name="pid"}]}"#,
        )?;
        fs::write(f.0.join("input.ndjson"), VALID)?;
        Ok(f)
    }
    fn command(&self, selection: &str, flat: bool) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ecspect"));
        command
            .arg("check-data")
            .arg(&self.0)
            .args(["release", "datasets/test", selection])
            .arg(self.0.join("input.ndjson"));
        if flat {
            command.arg("--flat-keys");
        }
        command
    }
    fn run(&self, selection: &str, flat: bool) -> Result<Output, std::io::Error> {
        self.command(selection, flat).output()
    }
}
fn rows(output: &Output) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
    String::from_utf8(output.stdout.clone())?
        .lines()
        .map(|line| Ok(serde_json::from_str(line)?))
        .collect()
}

#[test]
fn ecs_extra_domains_cli_refuses_bad_records_and_retains_source_provenance() -> TestResult {
    let f = Fixture::new()?;
    let base = VALID.strip_suffix('}').ok_or("object fixture required")?;
    let good = format!(r#"{base},"network":{{"bytes":9007199254740993}}}}"#);
    let bad = format!(r#"{base},"network":{{"bytes":1.5}}}}"#);
    let bad_array = format!(r#"{base},"dns":{{"answers":[{{"ttl":42}},{{"ttl":true}}]}}}}"#);
    let input = format!("{good}\n\n{bad}\n{bad_array}\n{good}\n");
    fs::write(f.0.join("input.ndjson"), &input)?;
    let output = f.run("pid", false)?;
    assert_eq!(
        output.status.code(),
        Some(1),
        "invalid extra ECS fields accepted by CLI"
    );
    assert!(
        output.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(fs::read(f.0.join("input.ndjson"))?, input.as_bytes());
    let values = rows(&output)?;
    assert_eq!(values.len(), 5);
    for (row, (line, valid)) in values
        .iter()
        .zip([(1, true), (3, false), (4, false), (5, true)])
    {
        assert_eq!(row["line"], line);
        assert_eq!(row["valid"], valid);
        assert_eq!(row["semantics"], "not_evaluated");
        assert_eq!(row["source_fingerprint"], values[4]["source_fingerprint"]);
    }
    for (index, path) in [(1, "/network/bytes"), (2, "/dns/answers/1/ttl")] {
        let findings = values[index]["report"]["diagnostics"]
            .as_array()
            .ok_or("diagnostics required")?;
        assert!(findings.iter().any(|d| d["diagnostic"]["path"] == path
            && d["source"]["embedded_authority"]["package"] == "ecspect-core"));
    }
    assert_eq!(values[4]["examined"], 4);
    assert_eq!(values[4]["accepted"], 2);
    assert_eq!(values[4]["refused"], 2);
    assert_eq!(values[4]["complete"], true);
    Ok(())
}

#[test]
fn ecs_extra_flat_cli_requires_opt_in_and_refuses_bad_values_and_collisions() -> TestResult {
    let f = Fixture::new()?;
    let flat = r#"{"event":{"dataset":"test.native"},"process":{"pid":9007199254740992},"network.bytes":9007199254740993,"labels":{"network.bytes":"literal"}}"#;
    fs::write(f.0.join("input.ndjson"), flat)?;
    assert_eq!(
        f.run("pid", false)?.status.code(),
        Some(1),
        "extra flat ECS field bypassed canonical CLI validation"
    );
    let output = f.run("pid", true)?;
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(rows(&output)?[0]["valid"], true);
    assert_eq!(fs::read(f.0.join("input.ndjson"))?, flat.as_bytes());
    let input = concat!(
        "{\"event\":{\"dataset\":\"test.native\"},\"process\":{\"pid\":9007199254740992},\"network.bytes\":1.5}\n",
        "{\"event\":{\"dataset\":\"test.native\"},\"process\":{\"pid\":9007199254740992,\"pe.imphash\":42}}\n",
        "{\"event\":{\"dataset\":\"test.native\"},\"process\":{\"pid\":9007199254740992},\"network.bytes\":1,\"network\":{\"bytes\":2}}\n"
    );
    fs::write(f.0.join("input.ndjson"), input)?;
    let output = f.run("pid", true)?;
    assert_eq!(output.status.code(), Some(1));
    let values = rows(&output)?;
    assert_eq!(values.len(), 4);
    assert!(values[..3].iter().all(|row| row["valid"] == false));
    assert_eq!(values[2]["error"]["code"], "invalid_input");
    assert_eq!(values[3]["refused"], 3);
    assert_eq!(values[3]["accepted"], 0);
    assert_eq!(fs::read(f.0.join("input.ndjson"))?, input.as_bytes());
    Ok(())
}

#[test]
fn native_cli_keeps_exact_numbers_and_continues_after_bad_records() -> TestResult {
    let f = Fixture::new()?;
    let plan = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    assert!(
        plan.validate_raw("pid", VALID.as_bytes())?
            .structure_valid(),
        "fixture must be natively admissible"
    );
    let odd = VALID.replace("9007199254740992", "9007199254740993");
    let fraction = VALID.replace("9007199254740992", "9007199254740992.1");
    let wrong_dataset = VALID.replace("test.native", "test.other");
    let duplicate = r#"{"event":{"dataset":"test.native","dataset":"test.native"},"process":{"pid":9007199254740992}}"#;
    fs::write(
        f.0.join("input.ndjson"),
        format!("\n{VALID}\n{odd}\n{{bad\n{fraction}\n{wrong_dataset}\n{duplicate}\n{VALID}"),
    )?;
    let result = f.run("pid", false)?;
    assert_eq!(
        result.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let values = rows(&result)?;
    assert_eq!(values.len(), 8);
    for (row, (line, valid)) in values.iter().zip([
        (2, true),
        (3, false),
        (4, false),
        (5, false),
        (6, false),
        (7, false),
        (8, true),
    ]) {
        assert_eq!(row["kind"], "record");
        assert_eq!(row["line"], line);
        assert_eq!(row["valid"], valid);
        assert_eq!(row["selection"], "pid");
        assert!(
            row["source_fingerprint"]
                .as_str()
                .is_some_and(|v| v.len() == 64)
        );
    }
    assert_eq!(values[0]["report"]["semantics"], "not_evaluated");
    assert!(
        values[4]["report"]["diagnostics"]
            .as_array()
            .is_some_and(|diagnostics| diagnostics
                .iter()
                .any(|d| d["diagnostic"]["code"] == "dataset"))
    );
    assert_eq!(values[5]["error"]["code"], "invalid_input");
    assert_eq!(values[7]["kind"], "summary");
    assert_eq!(values[7]["examined"], 7);
    assert_eq!(values[7]["accepted"], 2);
    assert_eq!(values[7]["refused"], 5);
    assert_eq!(values[7]["complete"], true);
    Ok(())
}

#[test]
fn native_cli_drains_oversized_lines_and_accepts_exact_limit_with_crlf() -> TestResult {
    let f = Fixture::new()?;
    let max = ecspect_core::raw_document::Limits::default().max_bytes;
    let at_limit = format!("{VALID}{}", " ".repeat(max - VALID.len()));
    let too_large = format!("{VALID}{}", " ".repeat(max - VALID.len() + 1));
    fs::write(
        f.0.join("input.ndjson"),
        format!("{at_limit}\r\n{too_large}\n{VALID}"),
    )?;
    let result = f.run("pid", false)?;
    assert_eq!(
        result.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let values = rows(&result)?;
    assert_eq!(values.len(), 4);
    assert_eq!(values[0]["valid"], true);
    assert_eq!(values[1]["valid"], false);
    assert_eq!(values[1]["error"]["code"], "record_too_large");
    assert_eq!(values[2]["valid"], true);
    assert_eq!(values[3]["examined"], 3);
    assert_eq!(values[3]["accepted"], 2);
    Ok(())
}

#[test]
fn native_cli_flat_keys_require_opt_in_and_collisions_are_refused() -> TestResult {
    let f = Fixture::new()?;
    fs::write(
        f.0.join("input.ndjson"),
        r#"{"event.dataset":"test.native","process.pid":9007199254740992}"#,
    )?;
    assert_eq!(f.run("pid", false)?.status.code(), Some(1));
    let flat = f.run("pid", true)?;
    assert_eq!(
        flat.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&flat.stderr)
    );
    assert_eq!(rows(&flat)?[0]["valid"], true);
    fs::write(
        f.0.join("input.ndjson"),
        r#"{"event.dataset":"test.native","process.pid":9007199254740992,"process":{"pid":9007199254740992}}"#,
    )?;
    let collision = f.run("pid", true)?;
    assert_eq!(collision.status.code(), Some(1));
    assert_eq!(rows(&collision)?[0]["valid"], false);
    Ok(())
}

#[test]
fn native_cli_distinguishes_empty_input_and_preparation_errors() -> TestResult {
    let f = Fixture::new()?;
    fs::write(f.0.join("input.ndjson"), " \r\n\t\n")?;
    let empty = f.run("pid", false)?;
    assert_eq!(
        empty.status.code(),
        Some(3),
        "{}",
        String::from_utf8_lossy(&empty.stderr)
    );
    assert_eq!(rows(&empty)?[0]["examined"], 0);
    let unknown = f.run("unknown", false)?;
    assert_eq!(unknown.status.code(), Some(2));
    assert!(unknown.stdout.is_empty());
    fs::remove_file(f.0.join("input.ndjson"))?;
    let missing = f.run("pid", false)?;
    assert_eq!(missing.status.code(), Some(2));
    assert!(missing.stdout.is_empty());
    let obsolete = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .arg("validate-contract")
        .output()?;
    let message = String::from_utf8(obsolete.stderr)?;
    assert!(message.contains("check-data"));
    assert!(!message.contains("FieldSchema port pending"));
    Ok(())
}

#[cfg(target_os = "linux")]
#[test]
fn native_cli_propagates_output_failure_without_panicking() -> TestResult {
    let f = Fixture::new()?;
    let result = f
        .command("pid", false)
        .stdout(fs::OpenOptions::new().write(true).open("/dev/full")?)
        .output()?;
    assert_eq!(result.status.code(), Some(2));
    let error = String::from_utf8(result.stderr)?;
    assert!(error.contains("No space left"), "{error}");
    assert!(!error.contains("panicked"));
    Ok(())
}

#[cfg(target_os = "linux")]
#[test]
fn native_cli_keeps_nonblocking_custom_retirement_advisories() -> TestResult {
    let f = Fixture::new()?;
    let base = f.0.join("base");
    fs::create_dir(&base)?;
    for name in ["catalogue", "reference", "correspondences"] {
        fs::rename(f.0.join(name), base.join(name))?;
    }
    let config = base.join("catalogue/dataset.ncl");
    fs::write(
        &config,
        fs::read_to_string(&config)?.replace("V20261111", "V20261120.1"),
    )?;
    let record = base.join("catalogue/record.ncl");
    fs::write(
        &record,
        fs::read_to_string(&record)?.replace(
            "fields={",
            r#"fields={"dns.ecspect.demo.flag"={cardinality="scalar"},"#,
        ),
    )?;
    let acquisition = f.0.join("acquisition");
    fs::create_dir(&acquisition)?;
    fs::create_dir(acquisition.join("demo"))?;
    // Literal, reviewed fixture bytes and pins: editing either payload must fail
    // package admission until its fixture pin is deliberately reviewed.
    fs::write(
        acquisition.join("demo/object.ncl"),
        r#"{name="demo",instantiated_as="demo",roles=["target"],fields=[{path="dns.ecspect.demo.flag",type="boolean",deprecated=true}]}"#,
    )?;
    fs::write(
        acquisition.join("demo/manifest.ncl"),
        r#"{format_version=1,id="demo",version="1.0.0",maintainer="fixture",compatibility={catalogue_version="V20261111",ecs_version="9.5.0",ocsf_version="1.9.0"},dependencies=[],files={"object.ncl"={sha256="b6cf20acbb09cdc6675bc641c24367937f1a42bdfecd74418997e67924c6b8c9",entry={id="objects/extensions/demo",kind="extension_object"}}},ownership={objects=["demo"],profiles=[],fields=["dns.ecspect.demo.flag"]},deprecations=[{field="dns.ecspect.demo.flag",replacement="container.security_context.privileged",since="V20261120.1",reason="synthetic transition fixture",migration={kind="manual",detail="semantic conversion unqualified"}}]}"#,
    )?;
    let plan = acquisition.join("plan.ncl");
    fs::write(
        &plan,
        format!(
            r#"{{format_version=1,base_release="release",base_catalogue_version="V20261111",base_sha256="{}",catalogue_version="V20261120.1",packages=[{{manifest="demo/manifest.ncl",sha256="cb688e95fd802b24cf1b24841e25b6bbd41b92e1e87dbfbbaa42be1179934316"}}]}}"#,
            ecspect_core::snapshot::capture(&base)?.sha256
        ),
    )?;
    let composed = f.0.join("composed");
    ecspect_core::packages::prepare(&base, &plan, &composed)?;
    fs::write(
        f.0.join("input.ndjson"),
        r#"{"event":{"dataset":"test.native"},"process":{"pid":9007199254740992},"dns":{"ecspect":{"demo":{"flag":true}}}}"#,
    )?;
    let result = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .arg("check-data")
        .arg(&composed)
        .args(["release", "datasets/test", "pid"])
        .arg(f.0.join("input.ndjson"))
        .output()?;
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let values = rows(&result)?;
    assert_eq!(values[0]["valid"], true);
    let advisory = &values[0]["report"]["catalogue_advisories"][0];
    assert_eq!(advisory["declaration"]["field"], "dns.ecspect.demo.flag");
    assert_eq!(
        advisory["declaration"]["replacement"],
        "container.security_context.privileged"
    );
    assert_eq!(values[0]["report"]["semantics"], "not_evaluated");
    assert_eq!(values[1]["configuration"]["id"], "datasets/test");
    assert_eq!(values[1]["accepted"], 1);
    Ok(())
}

#[cfg(target_os = "linux")]
#[test]
fn native_cli_error_output_failure_keeps_the_technical_exit_code() -> TestResult {
    let f = Fixture::new()?;
    let status = f
        .command("unknown", false)
        .stdout(fs::OpenOptions::new().write(true).open("/dev/full")?)
        .stderr(fs::OpenOptions::new().write(true).open("/dev/full")?)
        .status()?;
    assert_eq!(
        status.code(),
        Some(2),
        "failure to report an error must not panic"
    );
    Ok(())
}

#[cfg(target_os = "linux")]
#[test]
fn existing_json_commands_propagate_output_errors() -> TestResult {
    let f = Fixture::new()?;
    let result = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .arg("catalogue-index")
        .arg(&f.0)
        .stdout(fs::OpenOptions::new().write(true).open("/dev/full")?)
        .output()?;
    assert_eq!(
        result.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(!String::from_utf8_lossy(&result.stderr).contains("panicked"));
    Ok(())
}

#[cfg(unix)]
#[test]
fn native_cli_non_utf8_arguments_are_errors_not_panics() -> TestResult {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};
    let result = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .arg("catalogue-index")
        .arg(OsString::from_vec(vec![0xff]))
        .output()?;
    assert_eq!(
        result.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.stdout.is_empty());
    assert!(!String::from_utf8_lossy(&result.stderr).contains("panicked"));
    Ok(())
}

#[test]
fn fixture_creation_does_not_delete_a_preexisting_directory() -> TestResult {
    let parent = Fixture::new()?;
    let path = parent.0.join("preexisting");
    fs::create_dir(&path)?;
    let sentinel = path.join("sentinel");
    fs::write(&sentinel, b"must survive")?;
    assert!(Fixture::at(path).is_err());
    assert_eq!(fs::read(sentinel)?, b"must survive");
    Ok(())
}

#[cfg(unix)]
#[test]
fn native_cli_refuses_stdout_alias_before_modifying_input() -> TestResult {
    use std::{
        process::Stdio,
        thread,
        time::{Duration, Instant},
    };
    struct Running(std::process::Child);
    impl Drop for Running {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    for alias in [false, true] {
        let f = Fixture::new()?;
        let input = f.0.join("input.ndjson");
        let original = format!("{VALID}\n");
        fs::write(&input, &original)?;
        let destination = if alias {
            let link = f.0.join("output-hard-link");
            fs::hard_link(&input, &link)?;
            link
        } else {
            input.clone()
        };
        let mut child = Running(
            f.command("pid", false)
                .stdout(fs::OpenOptions::new().append(true).open(destination)?)
                .stderr(Stdio::null())
                .spawn()?,
        );
        // Preparation is intentionally outside the output-loop check. Allow cold
        // debug compilation of the native plan; any appended byte still aborts immediately.
        let deadline = Instant::now() + Duration::from_secs(120);
        let status = loop {
            if let Some(status) = child.0.try_wait()? {
                break Some(status);
            }
            let current_size = fs::metadata(&input)?.len();
            if current_size != original.len() as u64 || Instant::now() >= deadline {
                eprintln!(
                    "alias supervisor: hard_link={alias}, input_bytes={current_size}, initial_bytes={}, timed_out={}",
                    original.len(),
                    Instant::now() >= deadline
                );
                child.0.kill()?;
                child.0.wait()?;
                break None;
            }
            thread::sleep(Duration::from_millis(2));
        };
        assert_eq!(
            status.and_then(|s| s.code()),
            Some(2),
            "must refuse the alias before output; hard link={alias}"
        );
        assert_eq!(fs::read(input)?, original.as_bytes());
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn native_cli_accepts_a_distinct_output_file() -> TestResult {
    let f = Fixture::new()?;
    let path = f.0.join("results.ndjson");
    let result = f
        .command("pid", false)
        .stdout(fs::File::create(&path)?)
        .output()?;
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let text = fs::read_to_string(path)?;
    let values = text
        .lines()
        .map(serde_json::from_str::<Value>)
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(values.len(), 2);
    assert_eq!(values[0]["valid"], true);
    assert_eq!(values[1]["accepted"], 1);
    assert_eq!(fs::read(f.0.join("input.ndjson"))?, VALID.as_bytes());
    Ok(())
}
