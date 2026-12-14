#![cfg(feature = "analytics")]
use ecspect_sdk_core::parquet_native::arrow_values;

use arrow_array::{Array, Decimal128Array, Float64Array, Int64Array};
use arrow_schema::{DataType, Field, Schema};
use arrow_values::{Limits, Value, decode, encode};
use ecspect_core::Error;
use std::{collections::HashMap, sync::Arc};

fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}
fn schema(fields: Vec<Field>) -> Arc<Schema> {
    Arc::new(Schema::new(fields))
}

#[test]
fn real_typed_columns_preserve_exact_scalars_and_negative_zero() -> Result<(), Error> {
    let fields = schema(vec![
        Field::new("b", DataType::Boolean, false),
        Field::new("i", DataType::Int32, false),
        Field::new("pid", DataType::Int64, false),
        Field::new("f", DataType::Float64, false),
        Field::new("u", DataType::Decimal128(20, 0), false),
        Field::new("s", DataType::Utf8, false),
    ]);
    let rows = vec![vec![
        Value::Bool(true),
        Value::I32(i32::MIN),
        Value::I64(i64::MAX),
        Value::F64(-0.0),
        Value::Decimal(i128::from(u64::MAX)),
        Value::Text("é\"\\"),
    ]];
    let batch = encode(fields.clone(), &rows, Limits::default())?;
    assert_eq!(
        batch
            .column(2)
            .as_any()
            .downcast_ref::<Int64Array>()
            .ok_or_else(|| invalid("int64 column"))?
            .value(0),
        i64::MAX
    );
    assert_eq!(
        batch
            .column(3)
            .as_any()
            .downcast_ref::<Float64Array>()
            .ok_or_else(|| invalid("float column"))?
            .value(0)
            .to_bits(),
        (-0.0_f64).to_bits()
    );
    assert_eq!(
        batch
            .column(4)
            .as_any()
            .downcast_ref::<Decimal128Array>()
            .ok_or_else(|| invalid("decimal column"))?
            .value(0),
        i128::from(u64::MAX)
    );
    assert_eq!(decode(&batch, &fields, Limits::default())?, rows);
    Ok(())
}

#[test]
fn nested_null_empty_and_repeated_occurrences_keep_metadata_and_order() -> Result<(), Error> {
    let inner = DataType::Struct(
        vec![
            Field::new("state", DataType::Int32, false),
            Field::new("text", DataType::Utf8, true),
        ]
        .into(),
    );
    let field = Field::new(
        "items",
        DataType::List(Arc::new(Field::new("element", inner, false))),
        true,
    )
    .with_metadata(HashMap::from([(
        "ecspect.native.path".into(),
        "dns.answers".into(),
    )]));
    let fields = Arc::new(Schema::new_with_metadata(
        vec![field],
        HashMap::from([("layout".into(), "v1".into())]),
    ));
    let item = Value::Struct(vec![Value::I32(2), Value::Text("same")]);
    let rows = vec![
        vec![Value::Null],
        vec![Value::List(vec![])],
        vec![Value::List(vec![
            item.clone(),
            item,
            Value::Struct(vec![Value::I32(1), Value::Null]),
        ])],
    ];
    let batch = encode(fields.clone(), &rows, Limits::default())?;
    assert_eq!(batch.schema(), fields);
    assert!(batch.column(0).is_null(0));
    assert!(!batch.column(0).is_null(1));
    assert_eq!(decode(&batch, &fields, Limits::default())?, rows);
    let changed = Schema::new(fields.fields().clone());
    assert!(decode(&batch, &changed, Limits::default()).is_err());
    let empty = encode(fields.clone(), &[], Limits::default())?;
    assert_eq!(empty.num_rows(), 0);
    assert!(decode(&empty, &fields, Limits::default())?.is_empty());
    Ok(())
}

#[test]
fn null_parent_can_mask_required_children_but_present_parent_cannot() -> Result<(), Error> {
    let fields = schema(vec![Field::new(
        "parent",
        DataType::Struct(vec![Field::new("required", DataType::Int64, false)].into()),
        true,
    )]);
    let rows = vec![vec![Value::Null], vec![Value::Struct(vec![Value::I64(42)])]];
    let batch = encode(fields.clone(), &rows, Limits::default())?;
    assert_eq!(decode(&batch, &fields, Limits::default())?, rows);
    assert!(
        encode(
            fields.clone(),
            &[vec![Value::Struct(vec![Value::Null])]],
            Limits::default()
        )
        .is_err()
    );
    assert!(encode(fields, &[vec![Value::Struct(vec![])]], Limits::default()).is_err());
    Ok(())
}

#[test]
fn wrong_types_nonfinite_numbers_decimal_overflow_and_null_elements_refuse() {
    for (kind, value) in [
        (DataType::Int64, Value::Text("42")),
        (DataType::Float64, Value::F64(f64::INFINITY)),
        (DataType::Float64, Value::F64(f64::NAN)),
        (
            DataType::Decimal128(20, 0),
            Value::Decimal(100_000_000_000_000_000_000),
        ),
        (DataType::Boolean, Value::Null),
    ] {
        assert!(
            encode(
                schema(vec![Field::new("v", kind, false)]),
                &[vec![value]],
                Limits::default()
            )
            .is_err()
        );
    }
    let fields = schema(vec![Field::new(
        "list",
        DataType::List(Arc::new(Field::new("element", DataType::Utf8, false))),
        true,
    )]);
    assert!(
        encode(
            fields,
            &[vec![Value::List(vec![Value::Null])]],
            Limits::default()
        )
        .is_err()
    );
}

#[test]
fn bounds_count_null_struct_descendants_and_all_list_occurrences() -> Result<(), Error> {
    let fields = schema(vec![Field::new(
        "p",
        DataType::Struct(
            vec![
                Field::new("n", DataType::Int32, false),
                Field::new("s", DataType::Utf8, false),
            ]
            .into(),
        ),
        true,
    )]);
    let rows = vec![
        vec![Value::Null],
        vec![Value::Struct(vec![Value::I32(1), Value::Text("x")])],
    ];
    let limits = Limits {
        max_values: 6,
        ..Limits::default()
    };
    let batch = encode(fields.clone(), &rows, limits)?;
    assert_eq!(decode(&batch, &fields, limits)?, rows);
    for limited in [
        Limits {
            max_values: 5,
            ..limits
        },
        Limits {
            max_rows: 1,
            ..limits
        },
        Limits {
            max_fields: 2,
            ..limits
        },
        Limits {
            max_depth: 1,
            ..limits
        },
        Limits {
            max_bytes: 1,
            ..limits
        },
        Limits {
            max_schema_bytes: 1,
            ..limits
        },
    ] {
        assert!(encode(fields.clone(), &rows, limited).is_err());
        assert!(decode(&batch, &fields, limited).is_err());
    }
    let list = schema(vec![Field::new(
        "v",
        DataType::List(Arc::new(Field::new("element", DataType::Int32, false))),
        false,
    )]);
    let values = vec![vec![Value::List(vec![Value::I32(1); 8])]];
    assert!(
        encode(
            list,
            &values,
            Limits {
                max_values: 8,
                ..Limits::default()
            }
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn unsupported_schema_ambiguity_and_invalid_limits_refuse_without_panicking() {
    for fields in [
        vec![Field::new("a", DataType::Binary, true)],
        vec![Field::new("a", DataType::Decimal128(21, 0), true)],
        vec![Field::new(
            "a",
            DataType::Struct(Vec::<Field>::new().into()),
            true,
        )],
        vec![
            Field::new("a", DataType::Int32, true),
            Field::new("a", DataType::Utf8, true),
        ],
        vec![],
    ] {
        assert!(encode(schema(fields), &[], Limits::default()).is_err());
    }
    let fields = schema(vec![Field::new("a", DataType::Int32, false)]);
    assert!(encode(fields.clone(), &[vec![]], Limits::default()).is_err());
    assert!(
        encode(
            fields.clone(),
            &[],
            Limits {
                max_rows: 0,
                ..Limits::default()
            }
        )
        .is_err()
    );
    assert!(
        encode(
            fields,
            &[],
            Limits {
                max_values: usize::MAX,
                ..Limits::default()
            }
        )
        .is_err()
    );
}

#[test]
fn independent_arrow_batches_are_checked_before_decoding() -> Result<(), Error> {
    use arrow_array::RecordBatch;
    let floats = schema(vec![Field::new("v", DataType::Float64, true)]);
    let good = RecordBatch::try_new(
        floats.clone(),
        vec![Arc::new(Float64Array::from(vec![
            Some(1.5),
            None,
            Some(-0.0),
        ]))],
    )
    .map_err(|e| invalid(&e.to_string()))?;
    let slice = good.slice(1, 2);
    let decoded = decode(&slice, &floats, Limits::default())?;
    assert_eq!(decoded[0], vec![Value::Null]);
    let Value::F64(number) = decoded[1][0] else {
        return Err(invalid("float expected"));
    };
    assert_eq!(number.to_bits(), (-0.0_f64).to_bits());
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let batch = RecordBatch::try_new(
            floats.clone(),
            vec![Arc::new(Float64Array::from(vec![1.5, bad]))],
        )
        .map_err(|e| invalid(&e.to_string()))?;
        assert!(decode(&batch, &floats, Limits::default()).is_err());
    }
    let decimals = schema(vec![Field::new("v", DataType::Decimal128(20, 0), false)]);
    for (number, allowed) in [
        (99_999_999_999_999_999_999_i128, true),
        (-99_999_999_999_999_999_999, true),
        (100_000_000_000_000_000_000, false),
        (-100_000_000_000_000_000_000, false),
    ] {
        let array = Decimal128Array::from(vec![number])
            .with_precision_and_scale(20, 0)
            .map_err(|e| invalid(&e.to_string()))?;
        let batch = RecordBatch::try_new(decimals.clone(), vec![Arc::new(array)])
            .map_err(|e| invalid(&e.to_string()))?;
        assert_eq!(
            decode(&batch, &decimals, Limits::default()).is_ok(),
            allowed
        );
    }
    Ok(())
}

#[test]
fn independently_built_sliced_lists_preserve_occurrences_and_enforce_limits() -> Result<(), Error> {
    use arrow_array::{
        RecordBatch,
        builder::{Int32Builder, ListBuilder},
    };
    let element = Arc::new(Field::new("element", DataType::Int32, true));
    let fields = schema(vec![Field::new("v", DataType::List(element.clone()), true)]);
    let mut builder = ListBuilder::new(Int32Builder::new()).with_field(element);
    builder.values().append_value(99);
    builder.append(true);
    builder.values().append_value(7);
    builder.values().append_null();
    builder.values().append_value(7);
    builder.append(true);
    builder.append(true);
    builder.append(false);
    let batch = RecordBatch::try_new(fields.clone(), vec![Arc::new(builder.finish())])
        .map_err(|e| invalid(&e.to_string()))?
        .slice(1, 3);
    let expected = vec![
        vec![Value::List(vec![Value::I32(7), Value::Null, Value::I32(7)])],
        vec![Value::List(vec![])],
        vec![Value::Null],
    ];
    assert_eq!(decode(&batch, &fields, Limits::default())?, expected);
    let roundtrip = encode(fields.clone(), &expected, Limits::default())?;
    assert_eq!(decode(&roundtrip, &fields, Limits::default())?, expected);
    assert!(
        decode(
            &batch,
            &fields,
            Limits {
                max_values: 5,
                ..Limits::default()
            }
        )
        .is_err()
    );
    assert_eq!(
        decode(
            &batch,
            &fields,
            Limits {
                max_values: 6,
                ..Limits::default()
            }
        )?,
        expected
    );
    Ok(())
}
