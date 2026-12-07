#![cfg(feature = "analytics")]
#[path = "support/native_parquet.rs"]
mod fixture;
use ecspect_sdk_core::{
    Error,
    ecs::EcsReference,
    parquet_native::{ParquetDataset, layout::Layout},
    raw_document::RawDocument,
    validation::MappingCardinality,
};
use fixture::{Fixture, compiled, registry};
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use std::{collections::BTreeMap, fs};
fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}
fn field_document(path: &str, literal: &str) -> Result<String, Error> {
    let mut document = literal.to_owned();
    for segment in path.rsplit('.') {
        document = format!("{{{}:{document}}}", serde_json::to_string(segment)?);
    }
    // Retain raw number tokens. No serde_json::Value conversion of event values.
    if path.starts_with("event.") {
        return Err(invalid("fixture requires a non-event representative"));
    }
    Ok(format!(
        "{{\"event\":{{\"dataset\":\"test.raw\"}},{}}}",
        &document[1..document.len() - 1]
    ))
}
fn configure(f: &Fixture, fields: &str) -> Result<(), Error> {
    fs::write(
        f.0.join("catalogue/record.ncl"),
        format!("{{record=\"raw\",schema={{format_version=1,fields={{{fields}}}}}}}"),
    )?;
    Ok(())
}
fn exact(documents: &[&[u8]]) -> Result<Vec<String>, Error> {
    documents
        .iter()
        .map(|doc| RawDocument::parse(doc)?.write_compact())
        .collect()
}
#[test]
fn each_declared_ecs_kind_roundtrips_through_an_actual_native_file() -> Result<(), Error> {
    let reference = EcsReference::load()?;
    let mut kinds = BTreeMap::new();
    for (path, native) in reference.paths() {
        if !native.is_multifield() && !native.is_implicit_container() && !path.starts_with("event.")
        {
            kinds
                .entry(native.kind().to_owned())
                .or_insert(path.to_owned());
        }
    }
    assert_eq!(kinds.len(), 15);
    for (kind, path) in kinds {
        let f = Fixture::new()?;
        configure(&f, &format!("{}={{}}", serde_json::to_string(&path)?))?;
        let plan = compiled(&f)?;
        let layout = Layout::compile(&plan.mapping_shape()?)?;
        let field = layout
            .node(&path)
            .and_then(|n| n.field.as_ref())
            .ok_or_else(|| invalid("native field absent"))?;
        let literal = match kind.as_str() {
            "keyword" | "constant_keyword" | "wildcard" | "text" | "match_only_text"
            | "version" => r#""logs""#,
            "long" => "9223372036854775807",
            "unsigned_long" => "18446744073709551615",
            "double" | "float" | "half_float" | "scaled_float" => "1e400",
            "date" => "1.7672256e12",
            "boolean" => "false",
            "ip" => r#""2001:db8::1""#,
            "object" | "nested" => "{}",
            "flattened" => r#"{"literal.key":[1e400,null,{"a":false}]}"#,
            "geo_point" => "[2.35,48.85]",
            _ => return Err(invalid(format!("uncovered native kind {kind}"))),
        };
        let literal = if field.cardinality == MappingCardinality::Array {
            format!("[{literal},{literal}]")
        } else {
            literal.into()
        };
        let document = field_document(&path, &literal)?;
        let report = plan.validate_raw("raw", document.as_bytes())?;
        assert!(report.structure_valid(), "{kind} {path}: {report:?}");
        let codec = ParquetDataset::compile(&plan)?;
        let (_, registry) = registry(&f)?;
        let output = f.0.join("typed.parquet");
        codec
            .write(&output, &registry, "raw", &[document.as_bytes()])
            .map_err(|e| invalid(format!("write {kind} {path}: {e}")))?;
        assert_eq!(
            codec
                .read(&output, &registry)
                .map_err(|e| invalid(format!("read {kind} {path}: {e}")))?,
            exact(&[document.as_bytes()])?,
            "{kind} {path}"
        );
        let independent = ParquetRecordBatchReaderBuilder::try_new(fs::File::open(&output)?)
            .map_err(|e| invalid(e.to_string()))?;
        assert_eq!(independent.metadata().file_metadata().num_rows(), 1);
        let batches = independent
            .build()
            .map_err(|e| invalid(e.to_string()))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| invalid(e.to_string()))?;
        assert_eq!(batches.iter().map(|b| b.num_rows()).sum::<usize>(), 1);
        let rejected = field_document(&path, "null")?;
        assert!(
            !plan
                .validate_raw("raw", rejected.as_bytes())?
                .structure_valid(),
            "null accepted: {kind} {path}"
        );
        let invalid_path = f.0.join("null.parquet");
        assert!(
            codec
                .write(&invalid_path, &registry, "raw", &[rejected.as_bytes()])
                .is_err()
        );
        assert!(!invalid_path.exists());
        println!("qualified ECS kind {kind} at {path}");
    }
    Ok(())
}
#[test]
fn date_geo_dictionary_and_numeric_representations_survive_actual_files() -> Result<(), Error> {
    let f = Fixture::new()?;
    configure(
        &f,
        r#"
      "event.created"={date_pair=true},"event.ingested"={date_encoding="epoch_millis",cardinality="scalar"},
      "process.args"={cardinality="array",keyword_tuple=["string","string"]},
      "client.geo.location"={cardinality="scalar"},"source.geo.location"={cardinality="array"},
      "container.labels"={cardinality="scalar",dictionary_values="string"},
      "dll.pe.go_imports"={cardinality="array"},"gen_ai.request.frequency_penalty"={cardinality="scalar"}
    "#,
    )?;
    let plan = compiled(&f)?;
    let codec = ParquetDataset::compile(&plan)?;
    let (_, registry) = registry(&f)?;
    let documents: [&[u8]; 3] = [
        br#"{"event":{"dataset":"test.raw","created":[1767225600000,"2026-01-01T00:00:00Z"],"ingested":1.7672256e12},"process":{"args":["curl","curl"]},"client":{"geo":{"location":[2.35,48.85]}},"source":{"geo":{"location":[{"lat":48.85,"lon":2.35},{"type":"Point","coordinates":[3,4,1e400]},"u4pruydqqvj"]}},"container":{"labels":{"literal.key":["x","x"]}},"dll":{"pe":{"go_imports":[{},{"literal.key":[1e400,null,{"x":false}]}]}},"gen_ai":{"request":{"frequency_penalty":-0.0}}}"#,
        br#"{"event":{"dataset":"test.raw","created":"2026-01-01T00:00:00Z"},"client":{"geo":{"location":{"type":"Point","coordinates":[3,4]}}},"container":{"labels":{}},"gen_ai":{"request":{"frequency_penalty":1e400}}}"#,
        br#"{"event":{"dataset":"test.raw"},"source":{"geo":{"location":[]}},"dll":{"pe":{"go_imports":[]}}}"#,
    ];
    for document in documents {
        assert!(plan.validate_raw("raw", document)?.structure_valid());
    }
    let output = f.0.join("representations.parquet");
    codec.write(&output, &registry, "raw", &documents)?;
    assert_eq!(codec.read(&output, &registry)?, exact(&documents)?);
    Ok(())
}
#[test]
fn full_admitted_batch_roundtrips_and_one_more_row_publishes_nothing() -> Result<(), Error> {
    let f = Fixture::new()?;
    let plan = compiled(&f)?;
    let codec = ParquetDataset::compile(&plan)?;
    let (_, registry) = registry(&f)?;
    let document = br#"{"event":{"action":"a","dataset":"test.raw"},"process":{"pid":42}}"#;
    let documents = vec![document.as_slice(); 4096];
    let output = f.0.join("full.parquet");
    codec.write(&output, &registry, "raw", &documents)?;
    assert_eq!(codec.read(&output, &registry)?, exact(&documents)?);
    let output = f.0.join("too-many.parquet");
    let too_many = vec![document.as_slice(); 4097];
    assert!(codec.write(&output, &registry, "raw", &too_many).is_err());
    assert!(!output.exists());
    Ok(())
}
