//! Lossless sharing of repeated analytical-description subtrees.
//!
//! This changes the representation of a plan, not event fields or storage types.
use crate::Error;
use serde_json::{Value, json};
use std::collections::BTreeMap;

const MAX_NODES: usize = 2_000_000;
const MAX_DEPTH: usize = 128;

/// Encode a description as a DAG of shared values, preserving ordered arrays.
pub fn pack(value: &Value) -> Result<Value, Error> {
    let mut nodes = Vec::new();
    let mut known = BTreeMap::new();
    let root = intern(value, 0, &mut nodes, &mut known, &mut 0)?;
    Ok(json!({"format": "ecspect-experimental-dag-v1", "root": root, "nodes": nodes}))
}

fn intern(
    value: &Value,
    depth: usize,
    nodes: &mut Vec<Value>,
    known: &mut BTreeMap<Vec<u8>, usize>,
    visited: &mut usize,
) -> Result<usize, Error> {
    *visited += 1;
    if depth > MAX_DEPTH || *visited > MAX_NODES {
        return Err(Error::Invalid("description exceeds DAG limits".into()));
    }
    let node = match value {
        Value::Object(fields) => {
            if fields.len() > MAX_NODES - *visited {
                return Err(Error::Invalid(
                    "description exceeds expansion budget".into(),
                ));
            }
            let fields = fields
                .iter()
                .map(|(name, v)| Ok(json!([name, intern(v, depth + 1, nodes, known, visited)?])))
                .collect::<Result<Vec<_>, Error>>()?;
            json!(["object", fields])
        }
        Value::Array(values) => {
            if values.len() > MAX_NODES - *visited {
                return Err(Error::Invalid(
                    "description exceeds expansion budget".into(),
                ));
            }
            let values = values
                .iter()
                .map(|v| intern(v, depth + 1, nodes, known, visited))
                .collect::<Result<Vec<_>, _>>()?;
            json!(["array", values])
        }
        _ => json!(["value", value]),
    };
    let key = serde_json::to_vec(&node)?;
    if let Some(id) = known.get(&key) {
        return Ok(*id);
    }
    if nodes.len() >= MAX_NODES {
        return Err(Error::Invalid(
            "description exceeds unique-node budget".into(),
        ));
    }
    let id = nodes.len();
    known.insert(key, id);
    nodes.push(node);
    Ok(id)
}

/// Reconstruct the complete description, with bounded depth and node expansion.
pub fn unpack(packed: &Value) -> Result<Value, Error> {
    if packed.get("format").and_then(Value::as_str) != Some("ecspect-experimental-dag-v1") {
        return Err(Error::Invalid("unsupported DAG format".into()));
    }
    let nodes = packed
        .get("nodes")
        .and_then(Value::as_array)
        .ok_or_else(|| Error::Invalid("missing DAG nodes".into()))?;
    if nodes.len() > MAX_NODES {
        return Err(Error::Invalid("too many DAG nodes".into()));
    }
    let id = index(packed.get("root"))?;
    expand(id, nodes, 0, &mut 0)
}

fn index(value: Option<&Value>) -> Result<usize, Error> {
    value
        .and_then(Value::as_u64)
        .and_then(|i| usize::try_from(i).ok())
        .ok_or_else(|| Error::Invalid("invalid DAG reference".into()))
}

fn expand(id: usize, nodes: &[Value], depth: usize, visited: &mut usize) -> Result<Value, Error> {
    *visited += 1;
    if depth > MAX_DEPTH || *visited > MAX_NODES {
        return Err(Error::Invalid("DAG expansion exceeds budget".into()));
    }
    let node = nodes
        .get(id)
        .and_then(Value::as_array)
        .filter(|n| n.len() == 2)
        .ok_or_else(|| Error::Invalid("invalid DAG node".into()))?;
    let payload = &node[1];
    let mut child = |v: &Value| {
        let next = index(Some(v))?;
        if next >= id {
            return Err(Error::Invalid("DAG references must point backwards".into()));
        }
        expand(next, nodes, depth + 1, visited)
    };
    match node[0].as_str() {
        Some("value") if !payload.is_array() && !payload.is_object() => Ok(payload.clone()),
        Some("array") => payload
            .as_array()
            .ok_or_else(|| Error::Invalid("invalid array node".into()))?
            .iter()
            .map(&mut child)
            .collect::<Result<Vec<_>, _>>()
            .map(Value::Array),
        Some("object") => {
            let pairs = payload
                .as_array()
                .ok_or_else(|| Error::Invalid("invalid object node".into()))?;
            let mut fields = serde_json::Map::new();
            for pair in pairs {
                let pair = pair
                    .as_array()
                    .filter(|p| p.len() == 2)
                    .ok_or_else(|| Error::Invalid("invalid field pair".into()))?;
                let key = pair[0]
                    .as_str()
                    .ok_or_else(|| Error::Invalid("invalid field name".into()))?;
                if fields.insert(key.into(), child(&pair[1])?).is_some() {
                    return Err(Error::Invalid("duplicate DAG field".into()));
                }
            }
            Ok(Value::Object(fields))
        }
        _ => Err(Error::Invalid("invalid DAG node kind".into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_repeated_values_that_would_exceed_unpack_budget() {
        let value = Value::Array(vec![Value::Null; MAX_NODES]);
        assert!(pack(&value).is_err());
    }

    #[test]
    fn preserves_null_types_array_order_and_repeated_structures() -> Result<(), Error> {
        let value = json!({"a": [null, false, 1, 1.0, "1"], "b": [null, false, 1, 1.0, "1"], "empty": {}, "list": []});
        let packed = pack(&value)?;
        assert_eq!(
            serde_json::to_vec(&value)?,
            serde_json::to_vec(&unpack(&packed)?)?
        );
        Ok(())
    }

    #[test]
    fn refuses_cycles_and_duplicate_fields() {
        let cycle =
            json!({"format":"ecspect-experimental-dag-v1","root":0,"nodes":[["array",[0]]]});
        assert!(unpack(&cycle).is_err());
        let duplicate = json!({"format":"ecspect-experimental-dag-v1","root":1,"nodes":[["value",0],["object",[["x",0],["x",0]]]]});
        assert!(unpack(&duplicate).is_err());
    }
}
