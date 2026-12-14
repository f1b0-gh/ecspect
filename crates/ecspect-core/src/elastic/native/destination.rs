//! Local destination preflight, not a replacement for native validation or backend receipts.
use super::NativeMapping;
use crate::{
    Error,
    dataset::DatasetPlan,
    elastic::{PreparedCreate, invalid},
    raw_document::{Kind, RawDocument, RawNode},
};
use serde_json::{Value, json};
use std::{
    fmt,
    io::{self, Write},
    net::IpAddr,
};

struct BoundedBytes(Vec<u8>);
impl Write for BoundedBytes {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > 1_048_576usize.saturating_sub(self.0.len()) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "event exceeds 1 MiB",
            ));
        }
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
impl NativeMapping {
    /// Validate the selected native dataset and the fields parsed by this index mapping.
    /// Keeps exact source values; mapped integers use canonical integer tokens.
    /// Flat-key adaptation must be explicit.
    /// Preparation is not backend acceptance. Constants, index limits and installed
    /// mapping state remain subject to per-item receipts and exact readback.
    pub fn prepare_dataset_create(
        &self,
        dataset: &DatasetPlan,
        selection: &str,
        index: &str,
        id: &str,
        document: &RawDocument<'_>,
    ) -> Result<PreparedCreate, Error> {
        let meta = &self.body["mappings"]["_meta"];
        if meta["dataset_source_sha256"].as_str() != Some(dataset.source_fingerprint())
            || meta["catalogue_sha256"].as_str() != Some(dataset.catalogue_fingerprint())
        {
            return Err(invalid("destination mapping is not bound to this dataset"));
        }
        let action = super::super::bulk_action(index, id)?;
        document.check_node_budget(crate::raw_document::Limits::default().max_nodes)?;
        let mut out = BoundedBytes(Vec::new());
        document.root().write_compact_to(&mut out)?;
        let canonical =
            String::from_utf8(out.0).map_err(|_| invalid("invalid compact JSON encoding"))?;
        let bounded = RawDocument::parse(canonical.as_bytes())?;
        if !dataset.validate(selection, &bounded)?.structure_valid() {
            return Err(invalid("native dataset admission refused the document"));
        }
        object(
            &self.body["mappings"],
            bounded.root(),
            &DiagnosticPath::Root,
        )?;
        let input_hash = crate::elastic::prepared::sha256(canonical.as_bytes());
        let mut wire = BoundedBytes(Vec::new());
        encode(Some(&self.body["mappings"]), bounded.root(), &mut wire)?;
        let canonical_wire =
            String::from_utf8(wire.0).map_err(|_| invalid("invalid destination JSON encoding"))?;
        let encoded = RawDocument::parse(canonical_wire.as_bytes())?;
        if !encoded.root().same_value(bounded.root()) {
            return Err(invalid("destination encoding changed exact source values"));
        }
        PreparedCreate::from_request(
            dataset,
            selection,
            index,
            id,
            format!("{action}{canonical_wire}\n"),
            json!({
                "destination_mapping_sha256":self.fingerprint(),"input_document_sha256":input_hash,"integer_encoding":"canonical_exact","native_validation":"passed",
                "destination_preflight":"bounded_mapped_values_v1","index_precision":"backend_type_specific",
                "backend_acceptance":"not_confirmed"
            }),
        )
    }
}
// Segments borrow the document/mapping and the current traversal stack. Valid
// input never materializes a diagnostic path, even for a very long literal key.
enum DiagnosticPath<'a> {
    Root,
    Key(&'a DiagnosticPath<'a>, &'a str),
    Index(&'a DiagnosticPath<'a>, usize),
    Multifield(&'a DiagnosticPath<'a>, &'a str),
}
impl fmt::Display for DiagnosticPath<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (parent, key) = match self {
            Self::Root => return Ok(()),
            Self::Index(parent, index) => return write!(out, "{parent}/{index}"),
            Self::Key(parent, key) => (parent, key),
            Self::Multifield(parent, key) => {
                write!(out, "{parent}/@multifield")?;
                return write_key(out, key);
            }
        };
        write!(out, "{parent}")?;
        write_key(out, key)
    }
}
fn write_key(out: &mut fmt::Formatter<'_>, key: &str) -> fmt::Result {
    out.write_str("/")?;
    for character in key.chars() {
        match character {
            '~' => out.write_str("~0")?,
            '/' => out.write_str("~1")?,
            _ => write!(out, "{character}")?,
        }
    }
    Ok(())
}
fn refusal(path: &DiagnosticPath<'_>, reason: &str) -> Error {
    invalid(format!("destination {path}: {reason}"))
}
// Elasticsearch uses Java String.isBlank, whose whitespace excludes no-break
// spaces and NEL, and includes the four ASCII information separators.
fn blank_field_name(name: &str) -> bool {
    name.chars().all(|c| {
        (c.is_whitespace() && !matches!(c, '\u{85}' | '\u{a0}' | '\u{2007}' | '\u{202f}'))
            || matches!(c, '\u{1c}'..='\u{1f}')
    })
}

fn object(mapping: &Value, node: RawNode<'_>, path: &DiagnosticPath<'_>) -> Result<(), Error> {
    let members = node
        .members()
        .ok_or_else(|| refusal(path, "mapped object required"))?;
    let properties = &mapping["properties"];
    for (key, member) in members {
        let child = DiagnosticPath::Key(path, key);
        if blank_field_name(key) || key.contains('.') {
            return Err(refusal(
                &child,
                "explicit flat-key adaptation required outside literal data",
            ));
        }
        if matches!(path, DiagnosticPath::Root)
            && matches!(
                key,
                "_id"
                    | "_index"
                    | "_routing"
                    | "_source"
                    | "_field_names"
                    | "_ignored"
                    | "_seq_no"
                    | "_primary_term"
                    | "_version"
            )
        {
            return Err(refusal(&child, "reserved Elasticsearch metadata field"));
        }
        if let Some(field) = properties.get(key) {
            value(field, member, &child)?;
        }
    }
    Ok(())
}
fn value(mapping: &Value, node: RawNode<'_>, path: &DiagnosticPath<'_>) -> Result<(), Error> {
    if mapping["enabled"] == false || node.kind() == Kind::Null {
        return Ok(());
    }
    let kind = mapping["type"]
        .as_str()
        .ok_or_else(|| refusal(path, "mapping type absent"))?;
    if kind == "geo_point" && crate::validation::geo::Geo::new()?.valid(node) {
        return Ok(());
    }
    if let Some(items) = node.items() {
        if kind == "geo_point" {
            let geo = crate::validation::geo::Geo::new()?;
            for item in items {
                if item.kind() != Kind::Null && !geo.valid(item) {
                    return Err(refusal(path, "invalid point in multivalued geo_point"));
                }
            }
            return Ok(());
        }
        if kind == "constant_keyword" {
            let mut first = None;
            for item in items {
                if item.kind() == Kind::Null {
                    continue;
                }
                let text = item
                    .string()
                    .ok_or_else(|| refusal(path, "constant keyword must be textual"))?;
                if first.is_some_and(|first| first != text) {
                    return Err(refusal(path, "multiple constant keyword values"));
                }
                first = Some(text);
                scalar(mapping, item, path)?;
            }
        } else {
            for (index, item) in items.enumerate() {
                if item.kind() == Kind::Array && kind != "geo_point" {
                    return Err(refusal(
                        path,
                        "nested value arrays require an explicit destination projection",
                    ));
                }
                value(mapping, item, &DiagnosticPath::Index(path, index))?;
            }
        }
        return Ok(());
    }
    scalar(mapping, node, path)
}
fn scalar(mapping: &Value, node: RawNode<'_>, path: &DiagnosticPath<'_>) -> Result<(), Error> {
    if node.kind() == Kind::Null {
        return Ok(());
    }
    let kind = mapping["type"]
        .as_str()
        .ok_or_else(|| refusal(path, "mapping type absent"))?;
    let valid = match kind {
        "object" | "nested" => {
            if mapping["subobjects"] == false {
                let members = node
                    .members()
                    .ok_or_else(|| refusal(path, "dictionary object required"))?;
                for (key, item) in members {
                    if blank_field_name(key) {
                        return Err(refusal(path, "dictionary field name is empty or blank"));
                    }
                    // This mapping installs a keyword template with no coercion contract.
                    let field = json!({"type":"keyword"});
                    value(&field, item, &DiagnosticPath::Key(path, key))?;
                }
                true
            } else {
                object(mapping, node, path)?;
                true
            }
        }
        "flattened" => {
            if node.members().is_none() {
                return Err(refusal(path, "flattened root must be an object"));
            }
            flattened(node, path, 0, 0)?;
            true
        }
        "keyword" | "constant_keyword" | "wildcard" | "text" | "match_only_text" | "version" => {
            if let Some(text) = node.string() {
                if kind == "constant_keyword"
                    && mapping
                        .get("value")
                        .is_some_and(|v| v.as_str() != Some(text))
                {
                    return Err(refusal(path, "constant keyword differs from mapping"));
                }
                let ignored = mapping["ignore_above"]
                    .as_u64()
                    .is_some_and(|limit| text.encode_utf16().count() as u64 > limit);
                let indexed_or_doc_values =
                    mapping["index"] != false || mapping["doc_values"] != false;
                if !ignored
                    && indexed_or_doc_values
                    && matches!(kind, "keyword" | "constant_keyword" | "version")
                    && text.len() > 32766
                {
                    return Err(refusal(path, "indexed keyword exceeds term byte limit"));
                }
                true
            } else {
                false
            }
        }
        "boolean" => node.boolean().is_some(),
        "ip" => node.string().is_some_and(|s| s.parse::<IpAddr>().is_ok()),
        "long" | "integer" | "short" | "byte" => {
            let (low, high) = match kind {
                "integer" => (i64::from(i32::MIN), i64::from(i32::MAX)),
                "short" => (i64::from(i16::MIN), i64::from(i16::MAX)),
                "byte" => (i64::from(i8::MIN), i64::from(i8::MAX)),
                _ => (i64::MIN, i64::MAX),
            };
            node.number()
                .and_then(|n| n.as_i64())
                .is_some_and(|n| n >= low && n <= high)
        }
        "unsigned_long" => node.number().and_then(|n| n.as_u64()).is_some(),
        "float" => node
            .number_token()
            .and_then(|s| s.parse::<f32>().ok())
            .is_some_and(f32::is_finite),
        "double" | "half_float" | "scaled_float" => {
            if let Some(number) = node
                .number_token()
                .and_then(|s| s.parse::<f64>().ok())
                .filter(|n| n.is_finite())
            {
                match kind {
                    "half_float" => number.abs() <= 65504.0,
                    "scaled_float" => {
                        let factor = mapping["scaling_factor"]
                            .as_f64()
                            .ok_or_else(|| refusal(path, "scale factor absent"))?;
                        let exact_factor = mapping["scaling_factor"]
                            .as_u64()
                            .filter(|factor| *factor > 0)
                            .ok_or_else(|| {
                                refusal(path, "positive integral scale factor required")
                            })?;
                        if !node
                            .number()
                            .is_some_and(|value| value.scaled_integer_in_i64_range(exact_factor))
                        {
                            return Err(refusal(path, "scaled float would saturate"));
                        }
                        let scaled = (number * factor).round();
                        if !scaled.is_finite()
                            || !(-9223372036854775808.0..9223372036854775808.0).contains(&scaled)
                        {
                            return Err(refusal(path, "scaled float would saturate"));
                        }
                        true
                    }
                    _ => true,
                }
            } else {
                false
            }
        }
        "date" => {
            node.number().and_then(|n| n.as_i64()).is_some() || node.string().is_some_and(date)
        }
        "geo_point" => crate::validation::geo::Geo::new()?.valid(node),
        _ => false,
    };
    if valid {
        if let Some(fields) = mapping["fields"].as_object() {
            for (name, field) in fields {
                scalar(field, node, &DiagnosticPath::Multifield(path, name))?;
            }
        }
        Ok(())
    } else {
        Err(refusal(
            path,
            &format!("value is not representable as {kind} without coercion"),
        ))
    }
}
fn date(text: &str) -> bool {
    use chrono::Timelike;
    text.as_bytes().get(10) == Some(&b'T')
        && !text.ends_with('z')
        && text
            .get(19..)
            .and_then(|s| s.strip_prefix('.'))
            .is_none_or(|s| s.bytes().take_while(u8::is_ascii_digit).count() <= 9)
        && chrono::DateTime::parse_from_rfc3339(text)
            .is_ok_and(|date| date.nanosecond() < 1_000_000_000)
}
fn flattened(
    node: RawNode<'_>,
    path: &DiagnosticPath<'_>,
    depth: usize,
    key_bytes: usize,
) -> Result<(), Error> {
    if depth > 20 {
        return Err(refusal(path, "flattened depth limit exceeded"));
    }
    if let Some(members) = node.members() {
        for (key, item) in members {
            flattened(
                item,
                path,
                depth + 1,
                key_bytes.saturating_add(key.len() + 1),
            )?;
        }
    } else if let Some(items) = node.items() {
        for item in items {
            flattened(item, path, depth, key_bytes)?;
        }
    } else {
        let len = node
            .string()
            .map(str::len)
            .or_else(|| node.number_token().map(str::len))
            .unwrap_or(5);
        if key_bytes.saturating_add(len) > 32766 {
            return Err(refusal(path, "flattened term byte limit exceeded"));
        }
    }
    Ok(())
}

// Only mapped integer tokens change spelling. Unknown and opaque subtrees are
// delegated to the exact writer, preserving their original numeric tokens.
fn encode(mapping: Option<&Value>, node: RawNode<'_>, out: &mut BoundedBytes) -> Result<(), Error> {
    let Some(mapping) = mapping else {
        return node.write_compact_to(out);
    };
    if mapping["enabled"] == false || mapping["subobjects"] == false {
        return node.write_compact_to(out);
    }
    let kind = mapping["type"].as_str();
    if node.kind() == Kind::Number {
        match kind {
            Some("long" | "integer" | "short" | "byte" | "date") => {
                let integer = node
                    .number()
                    .and_then(|n| n.as_i64())
                    .ok_or_else(|| invalid("admitted signed integer absent"))?;
                write!(out, "{integer}")?;
                return Ok(());
            }
            Some("unsigned_long") => {
                let integer = node
                    .number()
                    .and_then(|n| n.as_u64())
                    .ok_or_else(|| invalid("admitted unsigned integer absent"))?;
                write!(out, "{integer}")?;
                return Ok(());
            }
            _ => {}
        }
    }
    if let Some(properties) = mapping["properties"].as_object()
        && let Some(members) = node.members()
    {
        out.write_all(b"{")?;
        for (index, (key, child)) in members.enumerate() {
            if index > 0 {
                out.write_all(b",")?;
            }
            serde_json::to_writer(&mut *out, key)?;
            out.write_all(b":")?;
            encode(properties.get(key), child, out)?;
        }
        out.write_all(b"}")?;
        return Ok(());
    }
    if let Some(items) = node.items() {
        out.write_all(b"[")?;
        for (index, child) in items.enumerate() {
            if index > 0 {
                out.write_all(b",")?;
            }
            encode(Some(mapping), child, out)?;
        }
        out.write_all(b"]")?;
        return Ok(());
    }
    node.write_compact_to(out)
}
