//! Exact arena reconstruction. Parents are always allocated before children.
use super::{FlatKeyPolicy, KeyBoundary, Node};
use crate::{
    Error,
    raw_document::{Data, Limits, RawDocument},
};
use std::collections::BTreeMap;

const MAX_PROVENANCE_BYTES: usize = 16 * 1024 * 1024;
const MAX_CANONICAL_BYTES: usize = 4 * 1024 * 1024;

/// Explicitly adapted input. Adaptation itself does not certify schema validity.
pub struct AdaptedDocument<'a> {
    original: &'a [u8],
    document: RawDocument<'a>,
    provenance: BTreeMap<String, Vec<String>>,
}
impl<'a> AdaptedDocument<'a> {
    /// The exact original input, including whitespace and numeric spellings.
    pub fn original_bytes(&self) -> &'a [u8] {
        self.original
    }
    /// Canonical document used by all subsequent validation and publication checks.
    pub fn document(&self) -> &RawDocument<'a> {
        &self.document
    }
    /// Original JSON pointers for a canonical JSON pointer. Merged objects retain
    /// both their explicit definition, if present, and complementary contributors.
    pub fn source_paths(&self, pointer: &str) -> Option<&[String]> {
        self.provenance.get(pointer).map(Vec::as_slice)
    }
}
impl FlatKeyPolicy {
    /// Adapt explicitly with the standard event limits. No schema validation occurs.
    pub fn adapt<'a>(&self, bytes: &'a [u8]) -> Result<AdaptedDocument<'a>, Error> {
        self.adapt_with_limits(bytes, Limits::default())
    }
    /// Input bytes, canonical depth and node counts obey `limits`. Additionally,
    /// compact output is bounded to 4 MiB and cumulative owned provenance to
    /// 16 MiB. Refusal returns no partially adapted document.
    pub fn adapt_with_limits<'a>(
        &self,
        bytes: &'a [u8],
        limits: Limits,
    ) -> Result<AdaptedDocument<'a>, Error> {
        let document = RawDocument::parse_with_limits(bytes, limits)?;
        let mut builder = Builder {
            input: document.arena,
            output: Vec::new(),
            origins: Vec::new(),
            limits,
            canonical_bytes: 0,
            provenance_bytes: 0,
        };
        let root = builder.slot(String::new(), "", 0)?;
        builder.copy(0, root, Some(&self.root), "", false, 0)?;
        Ok(AdaptedDocument {
            original: bytes,
            document: RawDocument {
                arena: builder.output,
            },
            provenance: builder
                .origins
                .into_iter()
                .map(|origin| (origin.pointer, origin.sources.into_keys().collect()))
                .collect(),
        })
    }
}
struct Origin {
    pointer: String,
    sources: BTreeMap<String, bool>,
    explicit: bool,
}
struct Builder<'a> {
    input: Vec<Data<'a>>,
    output: Vec<Data<'a>>,
    origins: Vec<Origin>,
    limits: Limits,
    canonical_bytes: usize,
    provenance_bytes: usize,
}
fn refused(code: &'static str, pointer: &str, source: &str) -> Error {
    Error::FlatKey {
        code,
        canonical_path: pointer.into(),
        source_paths: vec![source.into()],
    }
}
// Both paths and output sizes are checked before their owned strings are made.
fn pointer(
    base: &str,
    key: &str,
    remaining: usize,
    canonical_parent: &str,
    original_source: &str,
) -> Result<String, Error> {
    let extra = key.bytes().filter(|b| matches!(b, b'~' | b'/')).count();
    let size = base
        .len()
        .checked_add(1)
        .and_then(|n| n.checked_add(key.len()))
        .and_then(|n| n.checked_add(extra));
    let Some(size) = size.filter(|n| *n <= remaining) else {
        return Err(refused(
            "provenance_limit",
            canonical_parent,
            original_source,
        ));
    };
    let mut out = String::with_capacity(size);
    out.push_str(base);
    out.push('/');
    for character in key.chars() {
        match character {
            '~' => out.push_str("~0"),
            '/' => out.push_str("~1"),
            c => out.push(c),
        }
    }
    Ok(out)
}
fn quoted_size(text: &str) -> usize {
    2 + text
        .chars()
        .map(|c| match c {
            '"' | '\\' | '\n' | '\r' | '\t' | '\u{08}' | '\u{0c}' => 2,
            c if c <= '\u{1f}' => 6,
            c => c.len_utf8(),
        })
        .sum::<usize>()
}
impl<'a> Builder<'a> {
    fn collision(&self, id: usize, source: &str) -> Error {
        let origins = &self.origins[id].sources;
        let first = origins
            .iter()
            .find(|(_, explicit)| **explicit)
            .or_else(|| origins.first_key_value());
        let mut sources: Vec<_> = first.map(|(path, _)| path.clone()).into_iter().collect();
        sources.push(source.into());
        Error::FlatKey {
            code: "collision",
            canonical_path: self.origins[id].pointer.clone(),
            source_paths: sources,
        }
    }
    fn charge_output(&mut self, size: usize, id: usize, source: &str) -> Result<(), Error> {
        if size > MAX_CANONICAL_BYTES - self.canonical_bytes {
            return Err(refused("output_limit", &self.origins[id].pointer, source));
        }
        self.canonical_bytes += size;
        Ok(())
    }
    fn slot(&mut self, path: String, source: &str, depth: usize) -> Result<usize, Error> {
        if depth > self.limits.max_depth || self.output.len() >= self.limits.max_nodes {
            return Err(refused("node_or_depth_limit", &path, source));
        }
        let remaining = MAX_PROVENANCE_BYTES - self.provenance_bytes;
        if path.len() > remaining || source.len() > remaining - path.len() {
            return Err(refused("provenance_limit", &path, source));
        }
        self.provenance_bytes += path.len() + source.len();
        let id = self.output.len();
        self.output.push(Data::Null);
        self.origins.push(Origin {
            pointer: path,
            sources: BTreeMap::from([(source.into(), false)]),
            explicit: false,
        });
        Ok(id)
    }
    fn source(&mut self, id: usize, source: &str, explicit: bool) -> Result<(), Error> {
        let origin = &mut self.origins[id];
        if let Some(previous) = origin.sources.get_mut(source) {
            *previous |= explicit;
        } else {
            if source.len() > MAX_PROVENANCE_BYTES - self.provenance_bytes {
                return Err(refused("provenance_limit", &origin.pointer, source));
            }
            self.provenance_bytes += source.len();
            origin.sources.insert(source.into(), explicit);
        }
        origin.explicit |= explicit;
        Ok(())
    }
    fn child(
        &mut self,
        parent: usize,
        key: &str,
        source: &str,
        depth: usize,
        implicit: bool,
    ) -> Result<usize, Error> {
        let Data::Object(entries) = &self.output[parent] else {
            return Err(self.collision(parent, source));
        };
        let id = if let Some(id) = entries.get(key) {
            *id
        } else {
            let cost = quoted_size(key) + 1 + usize::from(!entries.is_empty());
            self.charge_output(cost, parent, source)?;
            let path = pointer(
                &self.origins[parent].pointer,
                key,
                MAX_PROVENANCE_BYTES - self.provenance_bytes,
                &self.origins[parent].pointer,
                source,
            )?;
            let id = self.slot(path, source, depth)?;
            if implicit {
                self.charge_output(2, id, source)?;
                self.output[id] = Data::Object(BTreeMap::new());
            }
            if let Data::Object(entries) = &mut self.output[parent] {
                entries.insert(key.into(), id);
            }
            id
        };
        if implicit {
            if !matches!(self.output[id], Data::Object(_)) {
                return Err(self.collision(id, source));
            }
            self.source(id, source, false)?;
        }
        Ok(id)
    }
    fn field(
        &mut self,
        parent: usize,
        key: &str,
        input: usize,
        context: FieldContext<'_>,
    ) -> Result<(), Error> {
        let FieldContext {
            mut policy,
            source,
            literal,
            mut depth,
        } = context;
        let source = pointer(
            source,
            key,
            MAX_PROVENANCE_BYTES - self.provenance_bytes,
            &self.origins[parent].pointer,
            source,
        )?;
        let mut rest = key;
        let mut owner = parent;
        let dotted = !literal && key.contains('.');
        loop {
            if literal || policy.is_some_and(|p| p.kind == KeyBoundary::Dictionary) {
                let id = self.child(owner, rest, &source, depth + 1, false)?;
                return self.copy(input, id, None, &source, true, depth + 1);
            }
            if policy.is_some_and(|p| p.kind != KeyBoundary::Structural) {
                return Err(refused(
                    "literal_boundary",
                    &self.origins[owner].pointer,
                    &source,
                ));
            }
            let (segment, tail) = rest
                .split_once('.')
                .map_or((rest, None), |(head, tail)| (head, Some(tail)));
            if segment.is_empty() {
                return Err(refused(
                    "empty_segment",
                    &self.origins[owner].pointer,
                    &source,
                ));
            }
            let child_policy = policy.and_then(|p| p.children.get(segment));
            if dotted && child_policy.is_none() {
                return Err(refused(
                    "unknown_path",
                    &self.origins[owner].pointer,
                    &source,
                ));
            }
            let id = self.child(owner, segment, &source, depth + 1, tail.is_some())?;
            if let Some(tail) = tail {
                owner = id;
                rest = tail;
                policy = child_policy;
                depth += 1;
            } else {
                return self.copy(input, id, child_policy, &source, false, depth + 1);
            }
        }
    }
    fn copy(
        &mut self,
        input: usize,
        output: usize,
        policy: Option<&Node>,
        source: &str,
        literal: bool,
        depth: usize,
    ) -> Result<(), Error> {
        if self.origins[output].explicit
            || (matches!(self.output[output], Data::Object(_))
                && !matches!(self.input[input], Data::Object(_)))
        {
            return Err(self.collision(output, source));
        }
        self.source(output, source, true)?;
        let value = std::mem::replace(&mut self.input[input], Data::Null);
        let literal = literal || policy.is_some_and(|p| p.kind != KeyBoundary::Structural);
        match value {
            Data::Object(entries) => {
                if !matches!(self.output[output], Data::Object(_)) {
                    self.charge_output(2, output, source)?;
                    self.output[output] = Data::Object(BTreeMap::new());
                }
                for (key, input) in entries {
                    self.field(
                        output,
                        &key,
                        input,
                        FieldContext {
                            policy,
                            source,
                            literal,
                            depth,
                        },
                    )?;
                }
            }
            Data::Array(entries) => {
                self.charge_output(2, output, source)?;
                self.output[output] = Data::Array(Vec::new());
                for (index, input) in entries.into_iter().enumerate() {
                    let index_text = index.to_string();
                    let source = pointer(
                        source,
                        &index_text,
                        MAX_PROVENANCE_BYTES - self.provenance_bytes,
                        &self.origins[output].pointer,
                        source,
                    )?;
                    let path = pointer(
                        &self.origins[output].pointer,
                        &index_text,
                        MAX_PROVENANCE_BYTES - self.provenance_bytes,
                        &self.origins[output].pointer,
                        &source,
                    )?;
                    let id = self.slot(path, &source, depth + 1)?;
                    self.charge_output(usize::from(index != 0), output, &source)?;
                    if let Data::Array(entries) = &mut self.output[output] {
                        entries.push(id);
                    }
                    self.copy(input, id, policy, &source, literal, depth + 1)?;
                }
            }
            value => {
                let size = match &value {
                    Data::Null => 4,
                    Data::Bool(true) => 4,
                    Data::Bool(false) => 5,
                    Data::String(text) => quoted_size(text),
                    Data::Number { token, .. } => token.len(),
                    // Containers have already been handled above.
                    Data::Array(_) | Data::Object(_) => {
                        return Err(refused(
                            "internal_container",
                            &self.origins[output].pointer,
                            source,
                        ));
                    }
                };
                self.charge_output(size, output, source)?;
                self.output[output] = value;
            }
        }
        Ok(())
    }
}
struct FieldContext<'a> {
    policy: Option<&'a Node>,
    source: &'a str,
    literal: bool,
    depth: usize,
}
