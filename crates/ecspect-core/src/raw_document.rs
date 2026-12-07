//! Bounded JSON storage with original numeric tokens and exact decimal facts.
//! This tree, rather than a lossy diagnostic projection, is the publication input.
mod flat_keys;
mod typed;
pub use flat_keys::{AdaptedDocument, FlatKeyPolicy, KeyBoundary};
pub use typed::TypedValue;

use crate::{Error, json_number::ExactDecimal};
use serde::{
    Deserializer,
    de::{MapAccess, SeqAccess, Visitor},
};
use serde_json::{Value, value::RawValue};
use std::{borrow::Cow, collections::BTreeMap, fmt};

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub max_bytes: usize,
    pub max_depth: usize,
    pub max_nodes: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            max_bytes: 1024 * 1024,
            max_depth: 64,
            max_nodes: 65_536,
        }
    }
}
pub struct RawDocument<'a> {
    arena: Vec<Data<'a>>,
}
enum Data<'a> {
    Null,
    Bool(bool),
    String(Cow<'a, str>),
    Number {
        token: Cow<'a, str>,
        exact: ExactDecimal,
    },
    Array(Vec<usize>),
    Object(BTreeMap<String, usize>),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Null,
    Bool,
    String,
    Number,
    Array,
    Object,
}
#[derive(Clone, Copy)]
pub struct RawNode<'a> {
    arena: &'a [Data<'a>],
    id: usize,
}

enum Children<'a> {
    Object(BTreeMap<String, &'a RawValue>),
    Array(Vec<&'a RawValue>),
}

/// The encoded input is already syntax checked. Bound child collection before
/// allocating an arena or traversal entry for every supplied member.
fn read_children(text: &str, budget: usize) -> Result<Children<'_>, Error> {
    struct Read<'a> {
        budget: usize,
        refusal: &'a mut Option<Error>,
    }
    impl<'de> Visitor<'de> for Read<'_> {
        type Value = Children<'de>;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("JSON object or array")
        }
        fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
            let mut entries = BTreeMap::new();
            while let Some(key) = map.next_key::<String>()? {
                if entries.contains_key(&key) {
                    *self.refusal = Some(Error::Invalid(format!("duplicate JSON key: {key}")));
                    return Err(serde::de::Error::custom("duplicate JSON key"));
                }
                if entries.len() >= self.budget {
                    *self.refusal = Some(invalid("JSON node limit exceeded"));
                    return Err(serde::de::Error::custom("JSON node limit exceeded"));
                }
                entries.insert(key, map.next_value::<&'de RawValue>()?);
            }
            Ok(Children::Object(entries))
        }
        fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> Result<Self::Value, S::Error> {
            let mut entries = Vec::new();
            while let Some(raw) = seq.next_element::<&'de RawValue>()? {
                if entries.len() >= self.budget {
                    *self.refusal = Some(invalid("JSON node limit exceeded"));
                    return Err(serde::de::Error::custom("JSON node limit exceeded"));
                }
                entries.push(raw);
            }
            Ok(Children::Array(entries))
        }
    }
    let mut refusal = None;
    let mut reader = serde_json::Deserializer::from_str(text);
    let result = reader.deserialize_any(Read {
        budget,
        refusal: &mut refusal,
    });
    if let Some(error) = refusal {
        return Err(error);
    }
    let children = result?;
    reader.end()?;
    Ok(children)
}
fn invalid(reason: &str) -> Error {
    Error::Invalid(reason.into())
}
impl<'a> RawDocument<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self, Error> {
        Self::parse_with_limits(bytes, Limits::default())
    }
    pub fn parse_with_limits(bytes: &'a [u8], limits: Limits) -> Result<Self, Error> {
        if bytes.len() > limits.max_bytes || limits.max_nodes == 0 || limits.max_depth > 128 {
            return Err(invalid("JSON resource limit exceeded or invalid limits"));
        }
        let raw: &'a RawValue = serde_json::from_slice(bytes)?;
        let mut arena = vec![Data::Null];
        let mut pending = vec![(0, raw, 0_usize)];
        while let Some((id, raw, depth)) = pending.pop() {
            if depth > limits.max_depth {
                return Err(invalid("JSON depth limit exceeded"));
            }
            let text = raw.get();
            let child_budget = limits.max_nodes.saturating_sub(arena.len());
            let mut child = |raw| -> Result<usize, Error> {
                if arena.len() >= limits.max_nodes {
                    return Err(invalid("JSON node limit exceeded"));
                }
                let id = arena.len();
                arena.push(Data::Null);
                pending.push((id, raw, depth + 1));
                Ok(id)
            };
            let value = match text.as_bytes().first() {
                Some(b'{' | b'[') => match read_children(text, child_budget)? {
                    Children::Object(entries) => Data::Object(
                        entries
                            .into_iter()
                            .map(|(key, raw)| Ok((key, child(raw)?)))
                            .collect::<Result<_, Error>>()?,
                    ),
                    Children::Array(entries) => {
                        Data::Array(entries.into_iter().map(child).collect::<Result<_, _>>()?)
                    }
                },
                Some(b'"') => Data::String(Cow::Owned(serde_json::from_str(text)?)),
                Some(b't' | b'f') => Data::Bool(serde_json::from_str(text)?),
                Some(b'n') => Data::Null,
                _ => Data::Number {
                    token: Cow::Borrowed(text),
                    exact: ExactDecimal::from_raw_number(raw)
                        .ok_or_else(|| invalid("expected JSON number"))?,
                },
            };
            arena[id] = value;
        }
        Ok(Self { arena })
    }
    /// Check the existing arena before consumers allocate traversal or encoding state.
    pub(crate) fn check_node_budget(&self, maximum: usize) -> Result<(), Error> {
        if self.arena.len() > maximum {
            return Err(invalid("JSON node limit exceeded"));
        }
        Ok(())
    }

    pub fn root(&self) -> RawNode<'_> {
        RawNode {
            arena: &self.arena,
            id: 0,
        }
    }

    /// Stable key order, original numeric spellings, original array multiplicity.
    pub fn write_compact(&self) -> Result<String, Error> {
        self.root().write_compact()
    }
    /// Compatibility boundary for finite Value consumers. Never rounds a value;
    /// native validation and writers should use this document directly.
    pub fn to_value_exact(&self) -> Result<Value, Error> {
        let mut values = vec![None; self.arena.len()];
        for (id, data) in self.arena.iter().enumerate().rev() {
            let mut take = |id: &usize| {
                values
                    .get_mut(*id)
                    .and_then(Option::take)
                    .ok_or_else(|| invalid("invalid JSON arena edge"))
            };
            let value = match data {
                Data::Null => Value::Null,
                Data::Bool(value) => Value::Bool(*value),
                Data::String(value) => Value::String(value.to_string()),
                Data::Number { token, exact } => {
                    if let Some(value) = exact.as_i64() {
                        Value::from(value)
                    } else if let Some(value) = exact.as_u64() {
                        Value::from(value)
                    } else {
                        let value: serde_json::Number = serde_json::from_str(token)?;
                        let written = value.to_string();
                        let raw: &RawValue = serde_json::from_str(&written)?;
                        if ExactDecimal::from_raw_number(raw).as_ref() != Some(exact) {
                            return Err(invalid(
                                "numeric precision cannot be preserved in JSON Value",
                            ));
                        }
                        Value::Number(value)
                    }
                }
                Data::Array(ids) => {
                    Value::Array(ids.iter().map(&mut take).collect::<Result<_, _>>()?)
                }
                Data::Object(entries) => Value::Object(
                    entries
                        .iter()
                        .map(|(key, id)| Ok((key.clone(), take(id)?)))
                        .collect::<Result<_, Error>>()?,
                ),
            };
            values[id] = Some(value);
        }
        values
            .get_mut(0)
            .and_then(Option::take)
            .ok_or_else(|| invalid("empty JSON arena"))
    }
}
impl<'a> RawNode<'a> {
    /// Exact JSON value equality; array order and literal object keys remain significant.
    pub(crate) fn same_value(self, other: RawNode<'_>) -> bool {
        let mut pending = vec![(self, other)];
        while let Some((left, right)) = pending.pop() {
            if left.kind() != right.kind() {
                return false;
            }
            match left.kind() {
                Kind::Null => {}
                Kind::Bool if left.boolean() == right.boolean() => {}
                Kind::String if left.string() == right.string() => {}
                Kind::Number if left.number() == right.number() => {}
                Kind::Array => {
                    let (Some(mut left), Some(mut right)) = (left.items(), right.items()) else {
                        return false;
                    };
                    loop {
                        match (left.next(), right.next()) {
                            (Some(left), Some(right)) => pending.push((left, right)),
                            (None, None) => break,
                            _ => return false,
                        }
                    }
                }
                Kind::Object => {
                    let (Some(mut left), Some(mut right)) = (left.members(), right.members())
                    else {
                        return false;
                    };
                    loop {
                        match (left.next(), right.next()) {
                            (Some((lk, lv)), Some((rk, rv))) if lk == rk => pending.push((lv, rv)),
                            (None, None) => break,
                            _ => return false,
                        }
                    }
                }
                _ => return false,
            }
        }
        true
    }

    /// Stable key order, original numeric spellings, original array multiplicity.
    pub(crate) fn write_compact(self) -> Result<String, Error> {
        let mut out = Vec::new();
        self.write_compact_to(&mut out)?;
        String::from_utf8(out).map_err(|_| Error::Invalid("invalid compact JSON UTF-8".into()))
    }

    /// Stream tokens so bounded consumers can refuse before retaining oversized output.
    pub(crate) fn write_compact_to(self, out: &mut impl std::io::Write) -> Result<(), Error> {
        enum Write<'a> {
            Node(RawNode<'a>),
            Text(&'a str),
            String(&'a str),
        }
        let mut pending = vec![Write::Node(self)];
        while let Some(next) = pending.pop() {
            match next {
                Write::Text(text) => out.write_all(text.as_bytes())?,
                Write::String(text) => serde_json::to_writer(&mut *out, text)?,
                Write::Node(node) => match &node.arena[node.id] {
                    Data::Null => out.write_all(b"null")?,
                    Data::Bool(value) => out.write_all(if *value { b"true" } else { b"false" })?,
                    Data::String(value) => serde_json::to_writer(&mut *out, value)?,
                    Data::Number { token, .. } => out.write_all(token.as_bytes())?,
                    Data::Array(ids) => {
                        out.write_all(b"[")?;
                        pending.push(Write::Text("]"));
                        for (i, id) in ids.iter().enumerate().rev() {
                            pending.push(Write::Node(node.child(*id)));
                            if i > 0 {
                                pending.push(Write::Text(","));
                            }
                        }
                    }
                    Data::Object(entries) => {
                        out.write_all(b"{")?;
                        pending.push(Write::Text("}"));
                        for (i, (key, id)) in entries.iter().enumerate().rev() {
                            pending.push(Write::Node(node.child(*id)));
                            pending.push(Write::Text(":"));
                            pending.push(Write::String(key));
                            if i > 0 {
                                pending.push(Write::Text(","));
                            }
                        }
                    }
                },
            }
        }
        Ok(())
    }

    pub fn number_token(self) -> Option<&'a str> {
        match &self.arena[self.id] {
            Data::Number { token, .. } => Some(token),
            _ => None,
        }
    }
    fn child(self, id: usize) -> Self {
        Self {
            arena: self.arena,
            id,
        }
    }
    pub fn kind(self) -> Kind {
        match &self.arena[self.id] {
            Data::Null => Kind::Null,
            Data::Bool(_) => Kind::Bool,
            Data::String(_) => Kind::String,
            Data::Number { .. } => Kind::Number,
            Data::Array(_) => Kind::Array,
            Data::Object(_) => Kind::Object,
        }
    }
    pub fn get(self, key: &str) -> Option<Self> {
        match &self.arena[self.id] {
            Data::Object(map) => map.get(key).map(|id| self.child(*id)),
            _ => None,
        }
    }
    pub fn at(self, index: usize) -> Option<Self> {
        match &self.arena[self.id] {
            Data::Array(ids) => ids.get(index).map(|id| self.child(*id)),
            _ => None,
        }
    }
    pub fn number(self) -> Option<&'a ExactDecimal> {
        match &self.arena[self.id] {
            Data::Number { exact, .. } => Some(exact),
            _ => None,
        }
    }
    pub fn string(self) -> Option<&'a str> {
        match &self.arena[self.id] {
            Data::String(s) => Some(s),
            _ => None,
        }
    }
    pub fn boolean(self) -> Option<bool> {
        match &self.arena[self.id] {
            Data::Bool(b) => Some(*b),
            _ => None,
        }
    }
    pub fn items(self) -> Option<impl DoubleEndedIterator<Item = Self> + ExactSizeIterator + 'a> {
        match &self.arena[self.id] {
            Data::Array(ids) => Some(ids.iter().map(move |id| self.child(*id))),
            _ => None,
        }
    }
    pub fn members(self) -> Option<impl DoubleEndedIterator<Item = (&'a str, Self)> + 'a> {
        match &self.arena[self.id] {
            Data::Object(map) => Some(
                map.iter()
                    .map(move |(key, id)| (key.as_str(), self.child(*id))),
            ),
            _ => None,
        }
    }
}
