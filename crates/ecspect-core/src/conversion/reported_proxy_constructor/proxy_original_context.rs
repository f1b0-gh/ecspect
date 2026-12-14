//! Keep original numbers outside the temporary Proxy construction layout.
use crate::{
    Error,
    raw_document::{Kind, Limits, RawDocument, RawNode},
};
use serde_json::Value;
use std::io::{self, Write};

/// The constructor reads shape and existing reference strings from this layout.
/// Numeric facts must be read from the original RawNode.
pub(crate) fn layout(node: RawNode<'_>) -> Result<Value, Error> {
    Ok(match node.kind() {
        Kind::Null | Kind::Number => Value::Null,
        Kind::Bool => Value::from(node.boolean().ok_or_else(conflict)?),
        Kind::String => Value::from(node.string().ok_or_else(conflict)?),
        Kind::Array => Value::Array(
            node.items()
                .ok_or_else(conflict)?
                .map(layout)
                .collect::<Result<_, _>>()?,
        ),
        Kind::Object => Value::Object(
            node.members()
                .ok_or_else(conflict)?
                .map(|(key, value)| Ok((key.to_owned(), layout(value)?)))
                .collect::<Result<_, Error>>()?,
        ),
    })
}

pub(crate) fn restore(root: RawNode<'_>, staged: &Value) -> Result<String, Error> {
    let mut output = Output::default();
    write_context(root, staged, &mut Vec::new(), &mut output)?;
    let candidate = String::from_utf8(output.0)
        .map_err(|_| Error::Invalid("Invalid Proxy candidate UTF-8".into()))?;
    RawDocument::parse(candidate.as_bytes())?;
    Ok(candidate)
}

fn conflict() -> Error {
    Error::Invalid("Proxy construction changed an existing context occurrence".into())
}

fn write_context<'a>(
    original: RawNode<'_>,
    staged: &'a Value,
    path: &mut Vec<&'a str>,
    output: &mut Output,
) -> Result<(), Error> {
    match (original.kind(), staged) {
        (Kind::Number, Value::Null) => {
            output.write_all(original.number_token().ok_or_else(conflict)?.as_bytes())?;
        }
        (Kind::Null, Value::Null) => output.write_all(b"null")?,
        (Kind::Bool, Value::Bool(value)) if original.boolean() == Some(*value) => {
            serde_json::to_writer(output, value)?;
        }
        (Kind::String, Value::String(value)) if original.string() == Some(value.as_str()) => {
            serde_json::to_writer(output, value)?;
        }
        (Kind::Object, Value::Object(fields)) => {
            let removed = original
                .members()
                .ok_or_else(conflict)?
                .any(|(key, _)| !fields.contains_key(key));
            if removed {
                return Err(conflict());
            }
            output.write_all(b"{")?;
            for (index, (key, value)) in fields.iter().enumerate() {
                if index > 0 {
                    output.write_all(b",")?;
                }
                serde_json::to_writer(&mut *output, key)?;
                output.write_all(b":")?;
                if let Some(prior) = original.get(key) {
                    path.push(key);
                    write_context(prior, value, path, output)?;
                    path.pop();
                } else {
                    serde_json::to_writer(&mut *output, value)?;
                }
            }
            output.write_all(b"}")?;
        }
        (Kind::Array, Value::Array(items)) => {
            let prior = original.items().ok_or_else(conflict)?;
            if prior.len() > items.len() {
                return Err(conflict());
            }
            write_array(prior, items, path, output)?;
        }
        (Kind::Object, Value::Array(items))
            if items.len() >= 2
                && matches!(
                    path.as_slice(),
                    ["related" | "organization" | "orchestrator" | "container" | "file"]
                        | ["entity", "target"]
                ) =>
        {
            write_array(std::iter::once(original), items, path, output)?;
        }
        _ => return Err(conflict()),
    }
    Ok(())
}

fn write_array<'a, 'staged>(
    mut original: impl Iterator<Item = RawNode<'a>>,
    staged: &'staged [Value],
    path: &mut Vec<&'staged str>,
    output: &mut Output,
) -> Result<(), Error> {
    output.write_all(b"[")?;
    path.push("");
    for (index, value) in staged.iter().enumerate() {
        if index > 0 {
            output.write_all(b",")?;
        }
        if let Some(prior) = original.next() {
            write_context(prior, value, path, output)?;
        } else {
            serde_json::to_writer(&mut *output, value)?;
        }
    }
    path.pop();
    output.write_all(b"]")?;
    Ok(())
}

#[derive(Default)]
struct Output(Vec<u8>);

impl Write for Output {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        if self.0.len().saturating_add(data.len()) > Limits::default().max_bytes {
            return Err(io::Error::other(
                "Proxy candidate exceeds the JSON byte limit",
            ));
        }
        self.0.write(data)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
