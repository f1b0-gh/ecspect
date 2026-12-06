#![cfg(feature = "analytics")]
use ecspect_core::Error;
use ecspect_sdk_core::parquet_native::parquet_preflight;
use parquet_preflight::{Limits, footer, page};

// Independent compact-Thrift fixtures: field deltas and tags are literal.
fn unsigned(mut value: u64) -> Vec<u8> {
    let mut out = Vec::new();
    while value >= 128 {
        out.push((value as u8 & 127) | 128);
        value >>= 7;
    }
    out.push(value as u8);
    out
}
fn signed(value: i64) -> Vec<u8> {
    unsigned(((value as u64) << 1) ^ ((value >> 63) as u64))
}
fn leaf() -> Vec<u8> {
    vec![0x15, 2, 0x25, 2, 0x18, 1, b'x', 0]
}
fn group(children: i64) -> Vec<u8> {
    let mut out = vec![0x48, 4, b'r', b'o', b'o', b't', 0x15];
    out.extend(signed(children));
    out.push(0);
    out
}
fn metadata(elements: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0x15, 2, 0x19];
    if elements.len() < 15 {
        out.push((elements.len() as u8) << 4 | 12);
    } else {
        out.push(0xfc);
        out.extend(unsigned(elements.len() as u64));
    }
    for element in elements {
        out.extend(element);
    }
    out.extend([0x16, 0, 0x19, 0x0c, 0]);
    out
}
fn v1(uncompressed: i64, compressed: i64, values: i64) -> Vec<u8> {
    let mut out = vec![0x15, 0, 0x15];
    out.extend(signed(uncompressed));
    out.push(0x15);
    out.extend(signed(compressed));
    out.extend([0x2c, 0x15]);
    out.extend(signed(values));
    out.extend([0x15, 0, 0x15, 6, 0x15, 6, 0, 0]);
    out
}
#[test]
fn bounded_footer_keeps_counts_and_accepts_unknown_bounded_fields() -> Result<(), Error> {
    let mut bytes = metadata(&[group(2), leaf(), leaf()]);
    let result = footer(&bytes, Limits::default())?;
    assert_eq!(
        (
            result.schema_elements,
            result.schema_depth,
            result.row_groups,
            result.rows
        ),
        (3, 2, 0, 0)
    );
    assert!(
        footer(
            &bytes,
            Limits {
                max_bytes: bytes.len(),
                ..Limits::default()
            }
        )
        .is_ok()
    );
    assert!(
        footer(
            &bytes,
            Limits {
                max_bytes: bytes.len() - 1,
                ..Limits::default()
            }
        )
        .is_err()
    );
    bytes.pop();
    bytes.extend([0x48, 3, b'a', b'b', b'c', 0]); // unknown field 8, binary
    assert!(footer(&bytes, Limits::default()).is_ok());
    Ok(())
}
#[test]
fn oversized_declared_lists_refuse_before_missing_elements_are_read() {
    let mut bytes = vec![0x29, 0xfc];
    bytes.extend(unsigned(i32::MAX as u64));
    assert!(footer(&bytes, Limits::default()).is_err());
    let valid = metadata(&[group(2), leaf(), leaf()]);
    assert!(
        footer(
            &valid,
            Limits {
                max_collection: 2,
                ..Limits::default()
            }
        )
        .is_err()
    );
    assert!(
        footer(
            &valid,
            Limits {
                max_nodes: 1,
                ..Limits::default()
            }
        )
        .is_err()
    );
}
#[test]
fn flat_schema_list_still_has_bounded_logical_depth() -> Result<(), Error> {
    let bytes = metadata(&[
        group(1),
        group(1),
        group(1),
        group(1),
        group(1),
        group(1),
        group(1),
        leaf(),
    ]);
    assert_eq!(
        footer(
            &bytes,
            Limits {
                max_depth: 8,
                ..Limits::default()
            }
        )?
        .schema_depth,
        8
    );
    assert!(
        footer(
            &bytes,
            Limits {
                max_depth: 7,
                ..Limits::default()
            }
        )
        .is_err()
    );
    for invalid in [
        metadata(&[group(2), leaf()]),
        metadata(&[group(0), leaf()]),
        metadata(&[group(-1)]),
    ] {
        assert!(footer(&invalid, Limits::default()).is_err());
    }
    Ok(())
}
#[test]
fn malformed_and_ambiguous_compact_headers_are_refused() {
    let good = metadata(&[group(1), leaf()]);
    for length in 0..good.len() {
        assert!(footer(&good[..length], Limits::default()).is_err());
    }
    let mut duplicate = good.clone();
    duplicate.pop();
    duplicate.extend([0x06, 6, 0, 0]); // explicit field id 3 again
    assert!(footer(&duplicate, Limits::default()).is_err());
    let mut trailing = good;
    trailing.push(0);
    assert!(footer(&trailing, Limits::default()).is_err());
    assert!(
        footer(
            &[0x29, 0xfc, 255, 255, 255, 255, 255, 255, 255, 255, 255, 2],
            Limits::default()
        )
        .is_err()
    );
    assert!(
        footer(
            &metadata(&[group(1), leaf()]),
            Limits {
                max_depth: 0,
                ..Limits::default()
            }
        )
        .is_err()
    );
}
#[test]
fn page_header_stops_before_payload_and_bounds_expansion_and_values() -> Result<(), Error> {
    let header = v1(20, 10, 3);
    let mut bytes = header.clone();
    bytes.extend([0xff; 10]);
    let result = page(&bytes, Limits::default())?;
    assert_eq!(
        (
            result.header_bytes,
            result.compressed_bytes,
            result.uncompressed_bytes,
            result.values,
            result.kind
        ),
        (header.len(), 10, 20, 3, 0)
    );
    assert!(
        page(
            &bytes,
            Limits {
                max_page_bytes: 20,
                max_page_values: 3,
                ..Limits::default()
            }
        )
        .is_ok()
    );
    assert!(
        page(
            &bytes,
            Limits {
                max_page_bytes: 19,
                ..Limits::default()
            }
        )
        .is_err()
    );
    assert!(
        page(
            &bytes,
            Limits {
                max_page_values: 2,
                ..Limits::default()
            }
        )
        .is_err()
    );
    for bytes in [
        v1(i32::MAX as i64, 10, 3),
        v1(-1, 10, 3),
        v1(20, -1, 3),
        v1(20, 10, -1),
    ] {
        assert!(page(&bytes, Limits::default()).is_err());
    }
    Ok(())
}
#[test]
fn dictionary_and_v2_headers_are_bounded_without_disabling_compression() -> Result<(), Error> {
    // Dictionary page: 20 decoded bytes, 10 compressed bytes, 3 plain values.
    let dictionary = [0x15, 4, 0x15, 40, 0x15, 20, 0x4c, 0x15, 6, 0x15, 0, 0, 0];
    assert_eq!(page(&dictionary, Limits::default())?.kind, 2);
    // V2 page: 3 values, 1 null, 2 rows, PLAIN, 2-byte def/rep levels, compressed.
    let v2 = [
        0x15, 6, 0x15, 40, 0x15, 20, 0x5c, 0x15, 6, 0x15, 2, 0x15, 4, 0x15, 0, 0x15, 4, 0x15, 4,
        0x11, 0, 0,
    ];
    assert_eq!(page(&v2, Limits::default())?.values, 3);
    let mut bad = v2;
    bad[18] = 40; // impossible definition-level length relative to total bytes
    assert!(page(&bad, Limits::default()).is_err());
    let mut wrong = dictionary;
    wrong[1] = 0; // V1 tag with dictionary subheader
    assert!(page(&wrong, Limits::default()).is_err());
    Ok(())
}
#[test]
fn malformed_page_tags_duplicates_and_truncation_are_refused() {
    let good = v1(20, 10, 3);
    for n in 0..good.len() {
        assert!(page(&good[..n], Limits::default()).is_err());
    }
    let mut bad = good.clone();
    bad[1] = 198;
    assert!(page(&bad, Limits::default()).is_err());
    let mut duplicate = good;
    duplicate.pop();
    duplicate.extend([0x05, 4, 40, 0]);
    assert!(page(&duplicate, Limits::default()).is_err());
}

#[test]
fn real_upstream_zstd_snappy_v1_v2_files_pass_before_page_decoding() -> Result<(), Error> {
    use arrow_array::{
        Array, ArrayRef, Int64Array, RecordBatch, StringArray,
        builder::{ListBuilder, StringBuilder},
    };
    use parquet::{
        arrow::{ArrowWriter, arrow_reader::ParquetRecordBatchReaderBuilder},
        basic::{Compression, ZstdLevel},
        file::properties::{WriterProperties, WriterVersion},
    };
    use std::{fs, sync::Arc};
    let invalid = |message: String| Error::Invalid(message);
    let root = std::path::PathBuf::from(
        std::env::var_os("ECSPECT_TEST_RUN").ok_or_else(|| invalid("test root required".into()))?,
    );
    let mut list = ListBuilder::new(StringBuilder::new());
    list.values().append_value("same");
    list.values().append_value("same");
    list.append(true);
    list.append(true);
    let array = list.finish();
    let list_type = array.data_type().clone();
    let schema = Arc::new(arrow_schema::Schema::new(vec![
        arrow_schema::Field::new("pid", arrow_schema::DataType::Int64, false),
        arrow_schema::Field::new("message", arrow_schema::DataType::Utf8, false),
        arrow_schema::Field::new("items", list_type, true),
    ]));
    let batch = RecordBatch::try_new(
        schema.clone(),
        vec![
            Arc::new(Int64Array::from(vec![42, 43])) as ArrayRef,
            Arc::new(StringArray::from(vec!["same", "same"])),
            Arc::new(array),
        ],
    )
    .map_err(|e| invalid(e.to_string()))?;
    let mut number = 0;
    for version in [WriterVersion::PARQUET_1_0, WriterVersion::PARQUET_2_0] {
        for compression in [Compression::ZSTD(ZstdLevel::default()), Compression::SNAPPY] {
            for dictionary in [false, true] {
                number += 1;
                let properties = WriterProperties::builder()
                    .set_writer_version(version)
                    .set_compression(compression)
                    .set_dictionary_enabled(dictionary)
                    .build();
                let mut bytes = Vec::new();
                let mut writer = ArrowWriter::try_new(&mut bytes, schema.clone(), Some(properties))
                    .map_err(|e| invalid(e.to_string()))?;
                writer.write(&batch).map_err(|e| invalid(e.to_string()))?;
                writer.close().map_err(|e| invalid(e.to_string()))?;
                let tail = bytes.len() - 8;
                let length = u32::from_le_bytes(
                    bytes[tail..tail + 4]
                        .try_into()
                        .map_err(|_| invalid("footer length".into()))?,
                ) as usize;
                let checked = footer(&bytes[tail - length..tail], Limits::default())?;
                assert_eq!(
                    (
                        checked.schema_elements,
                        checked.schema_depth,
                        checked.row_groups,
                        checked.rows
                    ),
                    (6, 4, 1, 2)
                );
                let path = root.join(format!("preflight-{}-{number}.parquet", std::process::id()));
                fs::write(&path, &bytes)?;
                let builder = ParquetRecordBatchReaderBuilder::try_new(fs::File::open(&path)?)
                    .map_err(|e| invalid(e.to_string()))?;
                for group in builder.metadata().row_groups() {
                    for column in group.columns() {
                        let (start, size) = column.byte_range();
                        let mut offset = start as usize;
                        let end = (start + size) as usize;
                        let mut values = 0;
                        while offset < end {
                            let checked =
                                page(&bytes[offset..end.min(offset + 65536)], Limits::default())?;
                            if checked.kind != 2 {
                                values += checked.values;
                            }
                            offset += checked.header_bytes + checked.compressed_bytes;
                            assert!(offset <= end);
                        }
                        assert_eq!(values as i64, column.num_values());
                    }
                }
                let batches = builder
                    .build()
                    .map_err(|e| invalid(e.to_string()))?
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|e| invalid(e.to_string()))?;
                assert_eq!(batches.iter().map(RecordBatch::num_rows).sum::<usize>(), 2);
                fs::remove_file(path)?;
            }
        }
    }
    assert_eq!(number, 8);
    Ok(())
}

#[test]
fn bounded_unknown_collections_and_nested_values_are_checked() -> Result<(), Error> {
    let mut bytes = metadata(&[group(1), leaf()]);
    bytes.pop();
    // Unknown fields 15 (list), 16 (set), 17 (map). Boolean elements carry a byte;
    // Boolean struct fields carry their value in the field header itself.
    let prefix = bytes.len();
    bytes.extend([
        0xb9, 0x11, 1, 0x1a, 0x21, 1, 2, 0x1b, 1, 0x8c, 1, b'k', 0x11, 0x14, 2, 0x13, 7, 0x17,
    ]);
    bytes.extend(1.5_f64.to_le_bytes());
    bytes.extend([0, 0]);
    footer(&bytes, Limits::default())?;
    let mut invalid_bool = bytes;
    invalid_bool[prefix + 2] = 0;
    assert!(footer(&invalid_bool, Limits::default()).is_err());
    let mut nested = metadata(&[group(1), leaf()]);
    nested.pop();
    nested.push(0xbc);
    nested.extend([0x1c; 20]);
    nested.extend([0; 22]);
    footer(&nested, Limits::default())?;
    assert!(
        footer(
            &nested,
            Limits {
                max_depth: 16,
                ..Limits::default()
            }
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn actual_page_encoding_is_exposed_before_arrow_materialization() -> Result<(), Error> {
    assert_eq!(page(&v1(20, 10, 3), Limits::default())?.encoding, Some(0));
    let mut encoded = v1(20, 10, 3);
    encoded[10] = 16; // encoding 8: RLE_DICTIONARY
    assert_eq!(page(&encoded, Limits::default())?.encoding, Some(8));
    Ok(())
}
