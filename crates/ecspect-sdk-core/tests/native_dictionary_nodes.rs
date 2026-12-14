#![cfg(feature = "analytics")]
use dictionary_nodes::{DictionaryNodes, NodeKind, TreeLimits};
use ecspect_core::{
    Error, model::fields::FieldSchema, raw_document::RawDocument, validation::SchemaCompiler,
};
use ecspect_sdk_core::parquet_native::dictionary_nodes;
use ecspect_sdk_core::parquet_native::layout;
use ecspect_sdk_core::parquet_native::numbers;
use ecspect_sdk_core::parquet_native::rows;
use numbers::{NumberKind, NumericCell, PhysicalNumber};
use rows::{Cell, Dynamic, RowLimits, Rows};
use std::collections::BTreeMap;
fn invalid(s: &str) -> Error {
    Error::Invalid(s.into())
}
fn codec() -> Result<DictionaryNodes, Error> {
    DictionaryNodes::new(TreeLimits::default())
}
fn number(token: &str) -> Result<Dynamic, Error> {
    Ok(Dynamic::Number(
        NumberKind::Number.encode(RawDocument::parse(token.as_bytes())?.root())?,
    ))
}
fn source() -> Result<Vec<(String, Dynamic)>, Error> {
    Ok(vec![
        (
            "literal.key".into(),
            Dynamic::Array(vec![
                Dynamic::Object(vec![("same".into(), Dynamic::Text("one".into()))]),
                Dynamic::Object(vec![("same".into(), Dynamic::Text("two".into()))]),
                Dynamic::Text("same".into()),
                Dynamic::Text("same".into()),
            ]),
        ),
        ("empty.object".into(), Dynamic::Object(vec![])),
        ("empty.array".into(), Dynamic::Array(vec![])),
        ("null".into(), Dynamic::Null),
        ("bool".into(), Dynamic::Bool(false)),
        ("precise".into(), number("9007199254740993")?),
        ("overflow".into(), number("1e400")?),
        ("underflow".into(), number("1e-400")?),
        ("zero".into(), number("-0")?),
        ("unicode".into(), Dynamic::Text("clé\n🦀".into())),
    ])
}
fn slot<'a>(tree: &layout::Layout, cell: &'a mut Cell, path: &str) -> Result<&'a mut Cell, Error> {
    let mut node = &tree.root;
    let mut cell = cell;
    for part in path.split('.') {
        let index = node
            .children
            .keys()
            .position(|k| k == part)
            .ok_or_else(|| invalid("test path"))?;
        node = node
            .children
            .get(part)
            .ok_or_else(|| invalid("test child"))?;
        let Cell::Struct(children) = cell else {
            return Err(invalid("test structure"));
        };
        cell = children
            .get_mut(index)
            .ok_or_else(|| invalid("test slot"))?;
    }
    Ok(cell)
}
#[test]
fn dictionaries_roundtrip_exact_values_and_separate_occurrences() -> Result<(), Error> {
    let source = source()?;
    let codec = codec()?;
    let nodes = codec.encode(&source)?;
    assert_eq!(nodes[0].kind, NodeKind::Object);
    assert_eq!(nodes[0].parent, None);
    assert_eq!(nodes.iter().filter(|n| n.key == Some("same")).count(), 2);
    let text = nodes
        .iter()
        .find(|n| n.key == Some("unicode"))
        .and_then(|n| n.text)
        .ok_or_else(|| invalid("unicode node"))?;
    let Dynamic::Text(original) = &source.last().ok_or_else(|| invalid("source"))?.1 else {
        return Err(invalid("text"));
    };
    assert_eq!(text.as_ptr(), original.as_ptr()); // borrowed payload, not another string copy
    let decoded = codec.decode(&nodes)?;
    let again = codec.encode(&decoded)?;
    assert_eq!(format!("{nodes:?}"), format!("{again:?}"));
    let overflow = nodes
        .iter()
        .find(|n| n.key == Some("overflow"))
        .ok_or_else(|| invalid("overflow"))?;
    assert_eq!(overflow.number, None);
    assert_eq!(overflow.token, Some("1e400"));
    Ok(())
}
#[test]
fn node_payload_agrees_with_admitted_native_dictionary_rows() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let schema: FieldSchema = serde_json::from_value(
        serde_json::json!({"format_version":1,"fields":{
          "container.labels":{"dictionary_values":"string","cardinality":"scalar"},
          "dll.pe.go_imports":{"cardinality":"scalar","fields":{"known":{"flattened_value":"string","cardinality":"scalar"}}}
        }}),
    )?;
    let plan = compiler.compile(schema)?;
    let tree = layout::Layout::compile(&plan.mapping_shape()?)?;
    let rows = Rows::new(&tree, RowLimits::default())?;
    let doc=RawDocument::parse(br#"{"container":{"labels":{"literal.key":["x","x"],"empty":[]}},"dll":{"pe":{"go_imports":{"known":"yes","nested.key":{"nil":null,"items":[false,9007199254740993,1e400]}}}}}"#)?;
    assert!(plan.validate(&doc).is_empty());
    let mut cells = rows.encode(&doc)?;
    for path in ["container.labels", "dll.pe.go_imports"] {
        let value = slot(&tree, &mut cells, path)?;
        let Cell::Dictionary(entries) = value else {
            return Err(invalid("dictionary"));
        };
        let codec = codec()?;
        let encoded = codec.encode(entries)?;
        let decoded = codec.decode(&encoded)?;
        *value = Cell::Dictionary(decoded);
    }
    let raw = rows.decode(&cells)?;
    assert_eq!(raw, doc.write_compact()?);
    assert!(
        plan.validate(&RawDocument::parse(raw.as_bytes())?)
            .is_empty()
    );
    Ok(())
}
#[test]
fn corrupt_topology_duplicates_and_closed_subtrees_are_refused() -> Result<(), Error> {
    let source = vec![
        ("a".into(), Dynamic::Array(vec![Dynamic::Text("x".into())])),
        ("b".into(), Dynamic::Array(vec![Dynamic::Text("y".into())])),
    ];
    let codec = codec()?;
    let nodes = codec.encode(&source)?;
    codec.decode(&nodes)?;
    for (index, parent) in [
        (0, Some(0)),
        (1, None),
        (1, Some(1)),
        (1, Some(-1)),
        (2, Some(99)),
        (4, Some(1)),
        (4, Some(2)),
    ] {
        let mut bad = nodes.clone();
        bad[index].parent = parent;
        assert!(
            codec.decode(&bad).is_err(),
            "accepted corrupt parent at {index}"
        );
    }
    let mut bad = nodes.clone();
    bad[3].key = Some("a");
    assert!(codec.decode(&bad).is_err());
    let mut bad = nodes.clone();
    bad[2].key = Some("indexed");
    assert!(codec.decode(&bad).is_err());
    let mut bad = nodes.clone();
    bad[1].key = None;
    assert!(codec.decode(&bad).is_err());
    let mut bad = nodes.clone();
    bad[0].key = Some("root");
    assert!(codec.decode(&bad).is_err());
    assert!(codec.decode(&[]).is_err());
    assert!(
        codec
            .encode(&[("dup".into(), Dynamic::Null), ("dup".into(), Dynamic::Null)])
            .is_err()
    );
    Ok(())
}
#[test]
fn kind_columns_and_exact_number_tokens_cannot_disagree() -> Result<(), Error> {
    let codec = codec()?;
    let source = vec![("n".into(), number("9007199254740993")?)];
    let nodes = codec.encode(&source)?;
    for bad_value in [None, Some("invalid"), Some("2")] {
        let mut bad = nodes.clone();
        bad[1].token = bad_value;
        assert!(codec.decode(&bad).is_err());
    }
    for value in [Some(f64::NAN), Some(f64::INFINITY), Some(2.0), None] {
        let mut bad = nodes.clone();
        bad[1].number = value;
        assert!(codec.decode(&bad).is_err());
    }
    let mut bad = nodes.clone();
    bad[1].boolean = Some(true);
    assert!(codec.decode(&bad).is_err());
    let mut bad = nodes.clone();
    bad[0].text = Some("hidden");
    assert!(codec.decode(&bad).is_err());
    let mut bad = nodes.clone();
    bad[1].kind = NodeKind::Text;
    assert!(codec.decode(&bad).is_err());
    for code in 0..=5 {
        assert_eq!(NodeKind::try_from(code)? as i32, code);
    }
    for code in [-1, 6, i32::MAX] {
        assert!(NodeKind::try_from(code).is_err());
    }
    let bad = vec![(
        "n".into(),
        Dynamic::Number(NumericCell {
            value: PhysicalNumber::Signed(1),
            token: None,
        }),
    )];
    assert!(codec.encode(&bad).is_err());
    Ok(())
}
#[test]
fn node_depth_and_borrowed_payload_limits_are_exact_and_retry_safe() -> Result<(), Error> {
    let source = vec![("k".into(), Dynamic::Array(vec![Dynamic::Text("é".into())]))];
    let exact = TreeLimits {
        max_nodes: 3,
        max_depth: 2,
        max_payload_bytes: 3,
    };
    let codec = DictionaryNodes::new(exact)?;
    let nodes = codec.encode(&source)?;
    codec.decode(&nodes)?;
    for limits in [
        TreeLimits {
            max_nodes: 2,
            ..exact
        },
        TreeLimits {
            max_depth: 1,
            ..exact
        },
        TreeLimits {
            max_payload_bytes: 2,
            ..exact
        },
    ] {
        let bounded = DictionaryNodes::new(limits)?;
        assert!(bounded.encode(&source).is_err());
        assert!(bounded.decode(&nodes).is_err());
        let empty = bounded.encode(&[])?;
        assert_eq!(empty.len(), 1);
        assert!(bounded.decode(&empty)?.is_empty());
    }
    for limits in [
        TreeLimits {
            max_nodes: 0,
            ..exact
        },
        TreeLimits {
            max_payload_bytes: 0,
            ..exact
        },
        TreeLimits {
            max_nodes: TreeLimits::default().max_nodes + 1,
            ..exact
        },
        TreeLimits {
            max_depth: 65,
            ..exact
        },
    ] {
        assert!(DictionaryNodes::new(limits).is_err());
    }
    let root_only = DictionaryNodes::new(TreeLimits {
        max_nodes: 1,
        max_depth: 0,
        max_payload_bytes: 1,
    })?;
    assert!(root_only.decode(&root_only.encode(&[])?)?.is_empty());
    assert!(root_only.encode(&source).is_err());
    Ok(())
}
