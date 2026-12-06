#![cfg(feature = "analytics")]
use arrow_schema::{DataType, Field, Fields, Schema};
use ecspect_core::Error;
use ecspect_sdk_core::parquet_native::field_ids;
use field_ids::{BindingLimits, FIELD_ID_KEY, bind, bind_with_limits};
use std::{collections::HashMap, sync::Arc};

fn id(field: Field, value: &str) -> Field {
    let mut metadata = field.metadata().clone();
    // Protocol fixture, intentionally independent of the implementation constant.
    metadata.insert("PARQUET:field_id".into(), value.into());
    field.with_metadata(metadata)
}
fn field(name: &str, data_type: DataType) -> Field {
    Field::new(name, data_type, false)
}
fn simple() -> (Schema, Schema) {
    let f = field("x", DataType::Utf8);
    (Schema::new(vec![f.clone()]), Schema::new(vec![id(f, "1")]))
}
fn ids(fields: &Fields, prefix: &str, result: &mut HashMap<String, String>) {
    for f in fields {
        let path = format!("{prefix}/{}", f.name());
        if let Some(value) = f.metadata().get(FIELD_ID_KEY) {
            result.insert(path.clone(), value.clone());
        }
        match f.data_type() {
            DataType::Struct(children) => ids(children, &path, result),
            DataType::List(element) => ids(&vec![element.clone()].into(), &path, result),
            _ => {}
        }
    }
}

#[test]
fn nested_and_list_ids_follow_names_while_native_annotations_survive() -> Result<(), Error> {
    let children = vec![
        field("state", DataType::Int32),
        field("value", DataType::Int64),
    ];
    let process =
        field("process", DataType::Struct(children.clone().into())).with_metadata(HashMap::from([
            ("ecspect.native.path".into(), "process".into()),
        ]));
    let items = field(
        "items",
        DataType::List(Arc::new(field("element", DataType::Utf8))),
    );
    let native = Schema::new_with_metadata(
        vec![process.clone(), items.clone()],
        HashMap::from([("ecspect.native.layout".into(), "v1".into())]),
    );
    let table = Schema::new(vec![
        id(
            field(
                "items",
                DataType::List(Arc::new(id(field("element", DataType::Utf8), "21"))),
            ),
            "20",
        ),
        id(
            field(
                "process",
                DataType::Struct(
                    vec![id(children[1].clone(), "12"), id(children[0].clone(), "11")].into(),
                ),
            ),
            "10",
        )
        .with_metadata(HashMap::from([
            (FIELD_ID_KEY.into(), "10".into()),
            ("foreign".into(), "not copied".into()),
        ])),
    ]);
    let result = bind(&native, &table)?;
    assert_eq!(result.fields()[0].name(), "process");
    assert_eq!(
        result.fields()[0]
            .metadata()
            .get("ecspect.native.path")
            .map(String::as_str),
        Some("process")
    );
    assert!(!result.fields()[0].metadata().contains_key("foreign"));
    assert_eq!(result.metadata(), native.metadata());
    let mut actual = HashMap::new();
    ids(result.fields(), "", &mut actual);
    assert_eq!(
        actual,
        HashMap::from([
            ("/process".into(), "10".into()),
            ("/process/state".into(), "11".into()),
            ("/process/value".into(), "12".into()),
            ("/items".into(), "20".into()),
            ("/items/element".into(), "21".into()),
        ])
    );
    assert_eq!(bind(&result, &table)?, result);
    Ok(())
}

#[test]
fn adding_an_earlier_field_keeps_published_ids_for_all_supported_scalars() -> Result<(), Error> {
    let types = [
        DataType::Boolean,
        DataType::Int32,
        DataType::Int64,
        DataType::Float64,
        DataType::Utf8,
        DataType::Decimal128(20, 0),
    ];
    let original = types
        .iter()
        .enumerate()
        .map(|(i, t)| field(&format!("f{i}"), t.clone()))
        .collect::<Vec<_>>();
    let table = original
        .iter()
        .enumerate()
        .map(|(i, f)| id(f.clone(), &(i + 10).to_string()))
        .collect::<Vec<_>>();
    let before = bind(&Schema::new(original.clone()), &Schema::new(table.clone()))?;
    let mut evolved = vec![field("a", DataType::Utf8)];
    evolved.extend(original);
    let mut published = table;
    published.push(id(field("a", DataType::Utf8), "2147483647"));
    let after = bind(&Schema::new(evolved), &Schema::new(published))?;
    for (index, previous) in before.fields().iter().enumerate() {
        assert_eq!(after.fields()[index + 1].metadata(), previous.metadata());
    }
    assert_eq!(
        after.fields()[0]
            .metadata()
            .get(FIELD_ID_KEY)
            .map(String::as_str),
        Some("2147483647")
    );
    Ok(())
}

#[test]
fn missing_malformed_duplicate_and_conflicting_ids_are_refused() -> Result<(), Error> {
    let (native, table) = simple();
    let bound = bind(&native, &table)?;
    assert!(bind(&native, &native).is_err());
    for token in [
        "",
        "0",
        "-1",
        "+1",
        "01",
        " 1",
        "1 ",
        "2147483648",
        "abc",
        "1.0",
    ] {
        assert!(
            bind(
                &native,
                &Schema::new(vec![id(field("x", DataType::Utf8), token)])
            )
            .is_err(),
            "{token}"
        );
    }
    assert!(
        bind(
            &bound,
            &Schema::new(vec![id(field("x", DataType::Utf8), "2")])
        )
        .is_err()
    );
    let native = Schema::new(vec![field(
        "p",
        DataType::Struct(vec![field("x", DataType::Utf8)].into()),
    )]);
    let duplicate = Schema::new(vec![id(
        field(
            "p",
            DataType::Struct(vec![id(field("x", DataType::Utf8), "1")].into()),
        ),
        "1",
    )]);
    assert!(bind(&native, &duplicate).is_err());
    Ok(())
}

#[test]
fn shape_drift_and_unsupported_columns_are_refused() -> Result<(), Error> {
    let (native, table) = simple();
    bind(&native, &table)?;
    for other in [
        Schema::empty(),
        Schema::new(vec![id(field("other", DataType::Utf8), "1")]),
        Schema::new(vec![id(field("x", DataType::Int64), "1")]),
        Schema::new(vec![id(Field::new("x", DataType::Utf8, true), "1")]),
        Schema::new(vec![
            id(field("x", DataType::Utf8), "1"),
            id(field("extra", DataType::Utf8), "2"),
        ]),
    ] {
        assert!(bind(&native, &other).is_err());
    }
    let duplicated = Schema::new(vec![field("x", DataType::Utf8), field("x", DataType::Utf8)]);
    let table_duplicate = Schema::new(vec![
        id(field("x", DataType::Utf8), "1"),
        id(field("x", DataType::Utf8), "2"),
    ]);
    assert!(bind(&duplicated, &table_duplicate).is_err());
    let distinct_table = Schema::new(vec![
        id(field("x", DataType::Utf8), "1"),
        id(field("y", DataType::Utf8), "2"),
    ]);
    assert!(bind(&duplicated, &distinct_table).is_err());
    let list = Schema::new(vec![field(
        "x",
        DataType::List(Arc::new(field("element", DataType::Utf8))),
    )]);
    for element in [
        id(Field::new("element", DataType::Utf8, true), "2"),
        id(field("other", DataType::Utf8), "2"),
        id(field("element", DataType::Int64), "2"),
        field("element", DataType::Utf8),
        id(field("element", DataType::Utf8), "1"),
    ] {
        let other = Schema::new(vec![id(field("x", DataType::List(Arc::new(element))), "1")]);
        assert!(bind(&list, &other).is_err());
    }
    for data_type in [
        DataType::Binary,
        DataType::Decimal128(19, 0),
        DataType::LargeList(Arc::new(field("element", DataType::Utf8))),
    ] {
        let f = field("x", data_type);
        assert!(
            bind(
                &Schema::new(vec![f.clone()]),
                &Schema::new(vec![id(f, "1")])
            )
            .is_err()
        );
    }
    assert!(bind(&Schema::empty(), &Schema::empty()).is_err());
    Ok(())
}

#[test]
fn resource_limits_are_enforced_before_owned_output_is_returned() -> Result<(), Error> {
    let (native, table) = simple();
    let limits = BindingLimits {
        max_fields: 1,
        max_depth: 1,
        max_metadata_bytes: 18,
    };
    bind_with_limits(&native, &table, limits)?;
    let annotated = Schema::new_with_metadata(
        vec![field("x", DataType::Utf8)],
        HashMap::from([("a".into(), "b".into())]),
    );
    assert!(bind_with_limits(&annotated, &table, limits).is_err());
    bind_with_limits(
        &annotated,
        &table,
        BindingLimits {
            max_metadata_bytes: 20,
            ..limits
        },
    )?;
    let annotated = Schema::new(vec![
        field("x", DataType::Utf8).with_metadata(HashMap::from([("a".into(), "b".into())])),
    ]);
    assert!(bind_with_limits(&annotated, &table, limits).is_err());
    bind_with_limits(
        &annotated,
        &table,
        BindingLimits {
            max_metadata_bytes: 20,
            ..limits
        },
    )?;
    // Reserve pending siblings before indexing/visiting another nested scope.
    // The child has no ID, but lies outside the lowered field budget entirely.
    let root = field(
        "p",
        DataType::Struct(vec![field("x", DataType::Utf8)].into()),
    );
    let pending = Schema::new(vec![root.clone(), field("tail", DataType::Utf8)]);
    let pending_table = Schema::new(vec![id(root, "1"), id(field("tail", DataType::Utf8), "3")]);
    let error = bind_with_limits(
        &pending,
        &pending_table,
        BindingLimits {
            max_fields: 2,
            ..BindingLimits::default()
        },
    )
    .err()
    .ok_or_else(|| Error::Invalid("over-budget nested scope admitted".into()))?;
    assert!(
        error.to_string().contains("limit"),
        "unbudgeted child was visited: {error}"
    );
    assert!(
        bind_with_limits(
            &native,
            &table,
            BindingLimits {
                max_metadata_bytes: 17,
                ..limits
            }
        )
        .is_err()
    );
    for bad in [
        BindingLimits {
            max_fields: 0,
            ..limits
        },
        BindingLimits {
            max_depth: 0,
            ..limits
        },
        BindingLimits {
            max_metadata_bytes: 0,
            ..limits
        },
        BindingLimits {
            max_fields: 262145,
            ..limits
        },
    ] {
        assert!(bind_with_limits(&native, &table, bad).is_err());
    }
    let native = Schema::new(vec![field(
        "p",
        DataType::Struct(vec![field("x", DataType::Utf8)].into()),
    )]);
    let table = Schema::new(vec![id(
        field(
            "p",
            DataType::Struct(vec![id(field("x", DataType::Utf8), "2")].into()),
        ),
        "1",
    )]);
    let nested = BindingLimits {
        max_fields: 2,
        max_depth: 2,
        max_metadata_bytes: 36,
    };
    bind_with_limits(&native, &table, nested)?;
    assert!(
        bind_with_limits(
            &native,
            &table,
            BindingLimits {
                max_fields: 1,
                ..nested
            }
        )
        .is_err()
    );
    assert!(
        bind_with_limits(
            &native,
            &table,
            BindingLimits {
                max_depth: 1,
                ..nested
            }
        )
        .is_err()
    );
    assert!(
        bind_with_limits(
            &native,
            &table,
            BindingLimits {
                max_metadata_bytes: 35,
                ..nested
            }
        )
        .is_err()
    );
    Ok(())
}
