//! Project a source attack graph into the native primary Finding graph record.

use super::{Refusal, finding_attack_graph_topology};
use crate::raw_document::RawNode;
use serde_json::{Map, Value};

const NODE_PATH: &str = "/event/ecspect/primary_finding_graph/nodes";
const LANGUAGES: [(&str, &str); 7] = [
    ("Cypher", "cypher"),
    ("GraphQL", "graphql"),
    ("Gremlin", "gremlin"),
    ("GQL", "gql"),
    ("G-CORE", "g_core"),
    ("PGQL", "pgql"),
    ("SPARQL", "sparql"),
];

type Fields = Map<String, Value>;

pub(crate) fn project(graph: RawNode<'_>) -> Result<Value, Refusal> {
    let topology = finding_attack_graph_topology::read(graph)?;
    let mut result = identified(graph)?;
    for (field, value) in graph.members().ok_or(Refusal::SourceValue)? {
        let target = match field {
            "uid" | "uid_numeric" | "name" | "nodes" | "edges" | "query_language"
            | "query_language_id" => continue,
            "desc" => "description",
            "type" => "graph_type",
            "is_directed" => {
                copy_boolean(&mut result, "directed", value)?;
                continue;
            }
            _ => return Err(Refusal::SourceValue),
        };
        copy_text(&mut result, target, value)?;
    }
    query_language(graph, &mut result)?;
    result.insert("finding_ref".into(), "/entity".into());
    let nodes = graph
        .get("nodes")
        .and_then(RawNode::items)
        .ok_or(Refusal::SourceValue)?;
    let nodes = nodes
        .zip(topology.keys)
        .map(|(node, key)| project_node(node, key))
        .collect::<Result<Vec<_>, _>>()?;
    result.insert("nodes".into(), Value::Array(nodes));
    if let Some(endpoints) = topology.edges {
        let edges = graph
            .get("edges")
            .and_then(RawNode::items)
            .ok_or(Refusal::SourceValue)?;
        let edges = edges
            .zip(endpoints)
            .map(|(edge, (from, to))| project_edge(edge, from, to))
            .collect::<Result<Vec<_>, _>>()?;
        result.insert("edges".into(), Value::Array(edges));
    }
    Ok(Value::Object(result))
}

fn identified(record: RawNode<'_>) -> Result<Fields, Refusal> {
    let mut output = Fields::new();
    for (source, target) in [("uid", "identifier"), ("name", "label")] {
        if let Some(value) = record.get(source) {
            copy_text(&mut output, target, value)?;
        }
    }
    if output.is_empty() {
        return Err(Refusal::SourceValue);
    }
    if let Some(value) = record.get("uid_numeric") {
        if !output.contains_key("identifier") {
            return Err(Refusal::SourceValue);
        }
        output.insert("numeric_identifier".into(), integer(value)?.into());
    }
    Ok(output)
}

fn project_node(node: RawNode<'_>, key: &str) -> Result<Value, Refusal> {
    let mut output = Fields::from_iter([("key".into(), key.into())]);
    for (field, value) in node.members().ok_or(Refusal::SourceValue)? {
        let target = match field {
            "uid" => continue,
            "name" => "label",
            "desc" => "description",
            "type" => "node_class",
            "data" => {
                copy_data(&mut output, value)?;
                continue;
            }
            _ => return Err(Refusal::SourceValue),
        };
        copy_text(&mut output, target, value)?;
    }
    Ok(Value::Object(output))
}

fn project_edge(edge: RawNode<'_>, from: usize, to: usize) -> Result<Value, Refusal> {
    let mut output = identified(edge)?;
    output.insert("source_ref".into(), format!("{NODE_PATH}/{from}").into());
    output.insert("target_ref".into(), format!("{NODE_PATH}/{to}").into());
    for (field, value) in edge.members().ok_or(Refusal::SourceValue)? {
        match field {
            "uid" | "uid_numeric" | "name" | "source" | "target" => {}
            "relation" => copy_text(&mut output, "relation_label", value)?,
            "is_directed" => copy_boolean(&mut output, "directed", value)?,
            "data" => copy_data(&mut output, value)?,
            _ => return Err(Refusal::SourceValue),
        }
    }
    Ok(Value::Object(output))
}

fn query_language(graph: RawNode<'_>, output: &mut Fields) -> Result<(), Refusal> {
    let label = graph
        .get("query_language")
        .map(|value| value.string().ok_or(Refusal::SourceValue))
        .transpose()?;
    if let Some(value) = graph.get("query_language_id") {
        let code = integer(value)?;
        match code {
            0 | 99 => {
                if code == 0 && label.is_some_and(|label| label != "Unknown") {
                    return Err(Refusal::SourceValue);
                }
                output.insert("unmapped_query_language_code".into(), code.into());
            }
            1..=7 => {
                let i = usize::try_from(code - 1).map_err(|_| Refusal::SourceValue)?;
                let (caption, target) = LANGUAGES.get(i).ok_or(Refusal::SourceValue)?;
                if label.is_some_and(|label| label != *caption) {
                    return Err(Refusal::SourceValue);
                }
                output.insert("query_language".into(), (*target).into());
            }
            _ => return Err(Refusal::SourceValue),
        }
    }
    if let Some(label) = label {
        output.insert("query_language_label".into(), label.into());
    }
    Ok(())
}

fn integer(value: RawNode<'_>) -> Result<i64, Refusal> {
    value
        .number()
        .and_then(|number| number.as_i64())
        .ok_or(Refusal::SourceValue)
}

fn copy_text(output: &mut Fields, target: &str, value: RawNode<'_>) -> Result<(), Refusal> {
    output.insert(
        target.into(),
        value.string().ok_or(Refusal::SourceValue)?.into(),
    );
    Ok(())
}

fn copy_boolean(output: &mut Fields, target: &str, value: RawNode<'_>) -> Result<(), Refusal> {
    output.insert(
        target.into(),
        value.boolean().ok_or(Refusal::SourceValue)?.into(),
    );
    Ok(())
}

fn copy_data(output: &mut Fields, value: RawNode<'_>) -> Result<(), Refusal> {
    let json = value.write_compact().map_err(|_| Refusal::Representation)?;
    output.insert("data_json".into(), json.into());
    Ok(())
}

#[cfg(test)]
#[path = "finding_attack_graph_records_tests.rs"]
mod tests;
