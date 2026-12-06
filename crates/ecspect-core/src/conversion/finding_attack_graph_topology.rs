//! Resolve OCSF attack-graph endpoint UIDs to positions in their own node list.

use crate::{conversion::Refusal, raw_document::RawNode};
use std::collections::BTreeMap;

pub(crate) struct Topology<'a> {
    pub(crate) keys: Vec<&'a str>,
    pub(crate) edges: Option<Vec<(usize, usize)>>,
}

pub(crate) fn read(graph: RawNode<'_>) -> Result<Topology<'_>, Refusal> {
    let nodes = graph
        .get("nodes")
        .and_then(RawNode::items)
        .ok_or(Refusal::SourceValue)?;
    let mut keys = Vec::with_capacity(nodes.len());
    let mut positions = BTreeMap::new();
    for (index, node) in nodes.enumerate() {
        let key = member_text(node, "uid")?;
        if positions.insert(key, index).is_some() {
            return Err(Refusal::SourceValue);
        }
        keys.push(key);
    }
    let endpoints = |edge: RawNode<'_>| {
        let lookup = |name| {
            positions
                .get(member_text(edge, name)?)
                .copied()
                .ok_or(Refusal::SourceValue)
        };
        Ok((lookup("source")?, lookup("target")?))
    };
    let edges = graph
        .get("edges")
        .map(|list| {
            list.items()
                .ok_or(Refusal::SourceValue)?
                .map(endpoints)
                .collect::<Result<Vec<_>, _>>()
        })
        .transpose()?;
    Ok(Topology { keys, edges })
}

fn member_text<'a>(node: RawNode<'a>, member: &str) -> Result<&'a str, Refusal> {
    node.get(member)
        .and_then(RawNode::string)
        .ok_or(Refusal::SourceValue)
}
