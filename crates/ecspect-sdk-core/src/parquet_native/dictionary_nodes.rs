//! Flat, typed dictionary payload for the native Arrow node-table representation.
use super::{
    numbers::{NumberKind, NumericCell, PhysicalNumber},
    rows::Dynamic,
};
use ecspect_core::Error;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum NodeKind {
    Null = 0,
    Bool = 1,
    Text = 2,
    Number = 3,
    Array = 4,
    Object = 5,
}
impl TryFrom<i32> for NodeKind {
    type Error = Error;
    fn try_from(value: i32) -> Result<Self, Error> {
        match value {
            0 => Ok(Self::Null),
            1 => Ok(Self::Bool),
            2 => Ok(Self::Text),
            3 => Ok(Self::Number),
            4 => Ok(Self::Array),
            5 => Ok(Self::Object),
            _ => Err(Error::Invalid("unknown dictionary node kind".into())),
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct TreeNode<'a> {
    pub parent: Option<i32>,
    pub key: Option<&'a str>,
    pub kind: NodeKind,
    pub boolean: Option<bool>,
    pub text: Option<&'a str>,
    pub number: Option<f64>,
    pub token: Option<&'a str>,
}
#[derive(Clone, Copy, Debug)]
pub struct TreeLimits {
    pub max_nodes: usize,
    pub max_depth: usize,
    pub max_payload_bytes: usize,
}
impl Default for TreeLimits {
    fn default() -> Self {
        Self {
            max_nodes: 65536,
            max_depth: 64,
            max_payload_bytes: 1024 * 1024,
        }
    }
}
pub struct DictionaryNodes {
    limits: TreeLimits,
}
impl DictionaryNodes {
    pub fn new(limits: TreeLimits) -> Result<Self, Error> {
        let ceiling = TreeLimits::default();
        if limits.max_nodes == 0
            || limits.max_nodes > ceiling.max_nodes
            || limits.max_depth > ceiling.max_depth
            || limits.max_payload_bytes == 0
            || limits.max_payload_bytes > ceiling.max_payload_bytes
        {
            return Err(invalid("invalid dictionary node limits"));
        }
        Ok(Self { limits })
    }
    pub fn encode<'a>(&self, entries: &'a [(String, Dynamic)]) -> Result<Vec<TreeNode<'a>>, Error> {
        let mut builder = Builder {
            nodes: Vec::new(),
            bytes: 0,
            limits: self.limits,
        };
        builder.push(TreeNode::container(None, None, NodeKind::Object), 0)?;
        for (key, value) in entries {
            builder.visit(value, 0, Some(key), 1)?;
        }
        self.validate(&builder.nodes)?;
        Ok(builder.nodes)
    }
    pub fn decode(&self, nodes: &[TreeNode<'_>]) -> Result<Vec<(String, Dynamic)>, Error> {
        // Validate all input before constructing owned Dynamic values.
        self.validate(nodes)?;
        let mut built = nodes
            .iter()
            .map(owned)
            .map(|v| v.map(Some))
            .collect::<Result<Vec<_>, Error>>()?;
        // Parents precede children. Reversing siblings at finalization preserves
        // preorder, including repeated array occurrences, without recursive decode.
        for index in (1..nodes.len()).rev() {
            let mut value = built
                .get_mut(index)
                .and_then(Option::take)
                .ok_or_else(|| invalid("missing reconstructed node"))?;
            reverse_children(&mut value);
            let parent = nodes[index]
                .parent
                .and_then(|v| usize::try_from(v).ok())
                .ok_or_else(|| invalid("missing node parent"))?;
            let target = built
                .get_mut(parent)
                .and_then(Option::as_mut)
                .ok_or_else(|| invalid("missing reconstructed parent"))?;
            match target {
                Dynamic::Object(entries) => entries.push((
                    nodes[index]
                        .key
                        .ok_or_else(|| invalid("missing object key"))?
                        .to_owned(),
                    value,
                )),
                Dynamic::Array(items) => items.push(value),
                _ => return Err(invalid("non-container parent")),
            }
        }
        let Some(Dynamic::Object(mut entries)) = built.get_mut(0).and_then(Option::take) else {
            return Err(invalid("dictionary root required"));
        };
        entries.reverse();
        Ok(entries)
    }
    fn validate(&self, nodes: &[TreeNode<'_>]) -> Result<(), Error> {
        if nodes.is_empty() || nodes.len() > self.limits.max_nodes {
            return Err(invalid("dictionary node count limit or missing root"));
        }
        let mut bytes = 0;
        for node in nodes {
            charge(&mut bytes, node, self.limits.max_payload_bytes)?;
        }
        let root = &nodes[0];
        if root.kind != NodeKind::Object || root.parent.is_some() || root.key.is_some() {
            return Err(invalid("dictionary root must be an unkeyed object"));
        }
        let mut ancestors = vec![0usize];
        let mut keys = BTreeSet::new();
        for (index, node) in nodes.iter().enumerate() {
            payload(node)?;
            if index == 0 {
                continue;
            }
            let parent = node
                .parent
                .and_then(|v| usize::try_from(v).ok())
                .ok_or_else(|| invalid("invalid dictionary parent index"))?;
            if parent >= index {
                return Err(invalid("dictionary parent must precede child"));
            }
            while ancestors.last().is_some_and(|v| *v != parent) {
                ancestors.pop();
            }
            if ancestors.is_empty() {
                return Err(invalid(
                    "dictionary subtree is disconnected or already closed",
                ));
            }
            if ancestors.len() > self.limits.max_depth {
                return Err(invalid("dictionary depth limit exceeded"));
            }
            match (nodes[parent].kind, node.key) {
                (NodeKind::Object, Some(key)) => {
                    if !keys.insert((parent, key)) {
                        return Err(invalid("duplicate literal dictionary key"));
                    }
                }
                (NodeKind::Array, None) => {}
                _ => return Err(invalid("dictionary child key disagrees with parent kind")),
            }
            if matches!(node.kind, NodeKind::Object | NodeKind::Array) {
                ancestors.push(index);
            }
        }
        Ok(())
    }
}
fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}
impl<'a> TreeNode<'a> {
    fn container(parent: Option<i32>, key: Option<&'a str>, kind: NodeKind) -> Self {
        Self {
            parent,
            key,
            kind,
            boolean: None,
            text: None,
            number: None,
            token: None,
        }
    }
}
fn charge(bytes: &mut usize, node: &TreeNode<'_>, limit: usize) -> Result<(), Error> {
    for text in [node.key, node.text, node.token].into_iter().flatten() {
        if text.len() > limit.saturating_sub(*bytes) {
            return Err(invalid("dictionary payload byte limit exceeded"));
        }
        *bytes += text.len();
    }
    Ok(())
}
fn payload(node: &TreeNode<'_>) -> Result<(), Error> {
    let valid = match node.kind {
        NodeKind::Null | NodeKind::Array | NodeKind::Object => {
            node.boolean.is_none()
                && node.text.is_none()
                && node.number.is_none()
                && node.token.is_none()
        }
        NodeKind::Bool => {
            node.boolean.is_some()
                && node.text.is_none()
                && node.number.is_none()
                && node.token.is_none()
        }
        NodeKind::Text => {
            node.boolean.is_none()
                && node.text.is_some()
                && node.number.is_none()
                && node.token.is_none()
        }
        NodeKind::Number => node.boolean.is_none() && node.text.is_none() && node.token.is_some(),
    };
    if !valid {
        return Err(invalid("dictionary node columns disagree with kind"));
    }
    if node.kind == NodeKind::Number {
        NumberKind::Number.decode(&NumericCell {
            value: PhysicalNumber::Approximate(node.number),
            token: node.token.map(str::to_owned),
        })?;
    }
    Ok(())
}
fn owned(node: &TreeNode<'_>) -> Result<Dynamic, Error> {
    Ok(match node.kind {
        NodeKind::Null => Dynamic::Null,
        NodeKind::Bool => Dynamic::Bool(
            node.boolean
                .ok_or_else(|| invalid("boolean node required"))?,
        ),
        NodeKind::Text => Dynamic::Text(
            node.text
                .ok_or_else(|| invalid("text node required"))?
                .to_owned(),
        ),
        NodeKind::Number => Dynamic::Number(NumericCell {
            value: PhysicalNumber::Approximate(node.number),
            token: Some(
                node.token
                    .ok_or_else(|| invalid("exact numeric token required"))?
                    .to_owned(),
            ),
        }),
        NodeKind::Array => Dynamic::Array(Vec::new()),
        NodeKind::Object => Dynamic::Object(Vec::new()),
    })
}
fn reverse_children(value: &mut Dynamic) {
    match value {
        Dynamic::Array(items) => items.reverse(),
        Dynamic::Object(entries) => entries.reverse(),
        _ => {}
    }
}
struct Builder<'a> {
    nodes: Vec<TreeNode<'a>>,
    bytes: usize,
    limits: TreeLimits,
}
impl<'a> Builder<'a> {
    fn push(&mut self, node: TreeNode<'a>, depth: usize) -> Result<i32, Error> {
        if depth > self.limits.max_depth || self.nodes.len() >= self.limits.max_nodes {
            return Err(invalid("dictionary node count or depth limit exceeded"));
        }
        charge(&mut self.bytes, &node, self.limits.max_payload_bytes)?;
        let index = i32::try_from(self.nodes.len())
            .map_err(|_| invalid("dictionary index range exceeded"))?;
        self.nodes.push(node);
        Ok(index)
    }
    fn visit(
        &mut self,
        value: &'a Dynamic,
        parent: i32,
        key: Option<&'a str>,
        depth: usize,
    ) -> Result<(), Error> {
        let kind = match value {
            Dynamic::Null => NodeKind::Null,
            Dynamic::Bool(_) => NodeKind::Bool,
            Dynamic::Text(_) => NodeKind::Text,
            Dynamic::Number(_) => NodeKind::Number,
            Dynamic::Array(_) => NodeKind::Array,
            Dynamic::Object(_) => NodeKind::Object,
        };
        let mut node = TreeNode::container(Some(parent), key, kind);
        match value {
            Dynamic::Bool(v) => node.boolean = Some(*v),
            Dynamic::Text(v) => node.text = Some(v),
            Dynamic::Number(v) => {
                let PhysicalNumber::Approximate(number) = v.value else {
                    return Err(invalid(
                        "dictionary number must retain an exact floating token",
                    ));
                };
                node.number = number;
                node.token = v.token.as_deref();
            }
            _ => {}
        }
        let index = self.push(node, depth)?;
        match value {
            Dynamic::Array(items) => {
                for child in items {
                    self.visit(child, index, None, depth + 1)?;
                }
            }
            Dynamic::Object(entries) => {
                for (key, child) in entries {
                    self.visit(child, index, Some(key), depth + 1)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}
