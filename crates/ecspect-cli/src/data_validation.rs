//! Bounded NDJSON I/O; catalogue admission and event checks stay in the native SDK.
use ecspect_core::{Error, catalogue::Catalogue, dataset::DatasetPlan, raw_document::Limits};
use serde_json::{Value, json};
use std::{
    fs::File,
    io::{self, BufRead, BufReader, Write},
    path::Path,
    process::ExitCode,
};

#[derive(Debug, PartialEq, Eq)]
enum Line {
    End,
    Record,
    TooLarge,
}

// Keep at most one bounded record plus its framing. Oversized input is drained
// incrementally so its successor still has the correct physical line number.
fn read_line(reader: &mut impl BufRead, bytes: &mut Vec<u8>, limit: usize) -> Result<Line, Error> {
    bytes.clear();
    let capacity = limit
        .checked_add(2)
        .ok_or_else(|| Error::Invalid("invalid line byte limit".into()))?;
    let mut seen = false;
    let mut oversized = false;
    loop {
        let available = reader.fill_buf()?;
        if available.is_empty() {
            if !seen {
                return Ok(Line::End);
            }
            break;
        }
        let newline = available.iter().position(|byte| *byte == b'\n');
        let count = newline.map_or(available.len(), |position| position + 1);
        seen = true;
        if !oversized {
            if count > capacity - bytes.len() {
                oversized = true;
                bytes.clear();
            } else {
                bytes.try_reserve_exact(count).map_err(io::Error::other)?;
                bytes.extend_from_slice(&available[..count]);
            }
        }
        reader.consume(count);
        if newline.is_some() {
            break;
        }
    }
    if oversized {
        return Ok(Line::TooLarge);
    }
    if bytes.last() == Some(&b'\n') {
        bytes.pop();
        if bytes.last() == Some(&b'\r') {
            bytes.pop();
        }
    }
    if bytes.len() > limit {
        bytes.clear();
        Ok(Line::TooLarge)
    } else {
        Ok(Line::Record)
    }
}

fn write_json(out: &mut impl Write, value: &Value) -> Result<(), Error> {
    serde_json::to_writer(&mut *out, value)?;
    writeln!(out)?;
    Ok(())
}

// Compare opened files, not paths: a hard link aliases the same input as well.
#[cfg(unix)]
fn ensure_separate_output(input: &File, stdout: &io::Stdout) -> Result<(), Error> {
    use std::os::{fd::AsFd, unix::fs::MetadataExt};
    let output = File::from(stdout.as_fd().try_clone_to_owned()?);
    let source = input.metadata()?;
    let destination = output.metadata()?;
    if source.is_file()
        && destination.is_file()
        && source.dev() == destination.dev()
        && source.ino() == destination.ino()
    {
        return Err(Error::Invalid(
            "input and stdout must be different files".into(),
        ));
    }
    Ok(())
}

#[cfg(not(unix))]
fn ensure_separate_output(_input: &File, _stdout: &io::Stdout) -> Result<(), Error> {
    Err(Error::Invalid(
        "check-data requires Unix file identity checks on this build".into(),
    ))
}

pub fn check_data(
    root: &Path,
    release: &str,
    dataset: &str,
    selection: &str,
    input: &Path,
    flat_keys: bool,
) -> Result<ExitCode, Error> {
    let plan = DatasetPlan::compile(&Catalogue::load(root)?, release, dataset)?;
    if plan.base_plan(selection).is_none() {
        return Err(Error::Invalid("unknown dataset selection".into()));
    }
    let compatible = if flat_keys {
        Some(plan.with_flat_keys(selection)?)
    } else {
        None
    };
    let input_file = File::open(input)?;
    let stdout = io::stdout();
    ensure_separate_output(&input_file, &stdout)?;
    let mut reader = BufReader::new(input_file);
    let mut out = stdout.lock();
    let mut bytes = Vec::new();
    let mut line = 0_u64;
    let mut examined = 0_u64;
    let mut accepted = 0_u64;
    loop {
        let framing = read_line(&mut reader, &mut bytes, Limits::default().max_bytes)?;
        if framing == Line::End {
            break;
        }
        line = line
            .checked_add(1)
            .ok_or_else(|| Error::Invalid("input line count overflow".into()))?;
        if framing == Line::Record && bytes.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        examined += 1; // examined and accepted cannot exceed the checked line count.
        let (valid, detail) = if framing == Line::TooLarge {
            (
                false,
                json!({"error":{"code":"record_too_large","message":"record exceeds the native input byte limit"}}),
            )
        } else if let Some(adapter) = &compatible {
            match adapter.prepare(&bytes) {
                Ok(prepared) => (
                    prepared.report().structure_valid(),
                    json!({"report":prepared.report()}),
                ),
                Err(error) => (
                    false,
                    json!({"error":{"code":"invalid_input","message":error.to_string()}}),
                ),
            }
        } else {
            match plan.validate_raw(selection, &bytes) {
                Ok(report) => (report.structure_valid(), json!({"report":report})),
                Err(error) => (
                    false,
                    json!({"error":{"code":"invalid_input","message":error.to_string()}}),
                ),
            }
        };
        accepted += u64::from(valid);
        let mut row = json!({"kind":"record","line":line,"valid":valid,
            "dataset":plan.config().dataset,"selection":selection,
            "source_fingerprint":plan.source_fingerprint(),"catalogue_fingerprint":plan.catalogue_fingerprint(),
            "semantics":"not_evaluated"});
        let object = row
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("invalid diagnostic record".into()))?;
        let Value::Object(detail) = detail else {
            return Err(Error::Invalid("invalid diagnostic detail".into()));
        };
        object.extend(detail);
        write_json(&mut out, &row)?;
    }
    let refused = examined - accepted;
    write_json(
        &mut out,
        &json!({"kind":"summary","complete":true,"examined":examined,"accepted":accepted,"refused":refused,
        "dataset":plan.config().dataset,"selection":selection,"source_fingerprint":plan.source_fingerprint(),
        "release":plan.release_source(),"configuration":plan.config_source(),"semantics":"not_evaluated"}),
    )?;
    out.flush()?;
    if examined == 0 {
        let stderr = io::stderr();
        let mut err = stderr.lock();
        writeln!(err, "{}: no records to validate", input.display())?;
        err.flush()?;
        Ok(ExitCode::from(3))
    } else if refused > 0 {
        Ok(ExitCode::FAILURE)
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn reader_bounds_retained_bytes_while_draining_a_long_record() -> Result<(), Error> {
        let mut input = vec![b'x'; 100_000];
        input.extend_from_slice(b"\nok\r\n");
        let mut reader = BufReader::with_capacity(3, Cursor::new(input));
        let mut bytes = Vec::new();
        assert_eq!(read_line(&mut reader, &mut bytes, 8)?, Line::TooLarge);
        assert!(bytes.is_empty());
        assert!(
            bytes.capacity() <= 10,
            "retained input must not grow to the rejected record size"
        );
        assert_eq!(read_line(&mut reader, &mut bytes, 8)?, Line::Record);
        assert_eq!(bytes, b"ok");
        assert_eq!(read_line(&mut reader, &mut bytes, 8)?, Line::End);
        Ok(())
    }

    #[test]
    fn reader_counts_only_complete_lf_or_crlf_as_framing() -> Result<(), Error> {
        for (input, expected, bytes_expected) in [
            (b"abc\n".as_slice(), Line::Record, b"abc".as_slice()),
            (b"abc\r\n".as_slice(), Line::Record, b"abc".as_slice()),
            (b"abc".as_slice(), Line::Record, b"abc".as_slice()),
            (b"abc\r".as_slice(), Line::TooLarge, b"".as_slice()),
            (b"abcd\r\n".as_slice(), Line::TooLarge, b"".as_slice()),
            (b"\n".as_slice(), Line::Record, b"".as_slice()),
            (b"".as_slice(), Line::End, b"".as_slice()),
        ] {
            let mut reader = BufReader::with_capacity(1, Cursor::new(input));
            let mut bytes = Vec::new();
            assert_eq!(read_line(&mut reader, &mut bytes, 3)?, expected);
            assert_eq!(bytes, bytes_expected);
            assert_eq!(read_line(&mut reader, &mut bytes, 3)?, Line::End);
        }
        Ok(())
    }
}
