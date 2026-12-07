//! Generate small protocol fixtures from qualified actual physical readback rows.
use arrow_array::{ArrayRef, RecordBatch, StringArray, UInt64Array};
use arrow_ipc::{reader::StreamReader, writer::StreamWriter};
use arrow_schema::{DataType, Field, Schema};
use serde_json::{Value, json};
use std::{error::Error, io::Cursor, path::Path, sync::Arc};
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;
fn main() -> Result {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 3 {
        return Err("expected qualified JSON rows and output directory".into());
    }
    let raw = std::fs::read_to_string(&args[1])?;
    let rows = raw
        .lines()
        .map(serde_json::from_str::<Value>)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    if rows.len() != 2 {
        return Err("two qualified rows required".into());
    }
    let out = Path::new(&args[2]);
    let mut metadata = Vec::new();
    for mode in ["good", "conflict", "missing", "schema", "duplicates"] {
        let schema = Arc::new(Schema::new(vec![
            Field::new(
                if mode == "schema" { "wrong_id" } else { "id" },
                DataType::Utf8,
                false,
            ),
            Field::new("representative_row", DataType::Utf8, false),
            Field::new("physical_copies", DataType::UInt64, false),
            Field::new("physical_variants", DataType::UInt64, false),
        ]));
        let count = if mode == "missing" { 1 } else { 2 };
        let mut batches = Vec::new();
        for (index, row) in rows.iter().take(count).enumerate() {
            let arrays: Vec<ArrayRef> = vec![
                Arc::new(StringArray::from(vec![row["id"].as_str().ok_or("id")?])),
                Arc::new(StringArray::from(vec![
                    row["representative_row"].as_str().ok_or("image")?,
                ])),
                Arc::new(UInt64Array::from(vec![if mode == "duplicates" {
                    2
                } else {
                    1
                }])),
                Arc::new(UInt64Array::from(vec![
                    if mode == "conflict" && index == 1 {
                        2
                    } else {
                        1
                    },
                ])),
            ];
            batches.push(RecordBatch::try_new(Arc::clone(&schema), arrays)?);
        }
        let mut writer = StreamWriter::try_new(Vec::new(), &schema)?;
        let mut split = 0;
        for (index, batch) in batches.iter().enumerate() {
            writer.write(batch)?;
            if index == 0 {
                split = writer.get_ref().len();
            }
        }
        writer.finish()?;
        let bytes = writer.into_inner()?;
        let decoded = StreamReader::try_new(Cursor::new(&bytes), None)?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        assert_eq!(decoded, batches, "fixture encoder roundtrip");
        if split == 0 || split >= bytes.len() {
            return Err("invalid first-batch boundary".into());
        }
        std::fs::write(out.join(format!("{mode}.arrow")), &bytes)?;
        metadata.push(json!({"name":mode,"bytes":bytes.len(),"first_batch_end":split,"rows":count,"batches":batches.len()}));
    }
    println!("{}", serde_json::to_string(&metadata)?);
    Ok(())
}
