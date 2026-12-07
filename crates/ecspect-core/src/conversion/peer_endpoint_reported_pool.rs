//! Preserve the complete virtual desktop pool on its reporting peer occurrence.
use super::{Error, LinkedRecordValue, Map, RawNode, Refusal, Value, invalid};
use crate::{raw_document::RawDocument, validation::ValidationPlan};

const TEXT: [(&str, &str); 6] = [
    ("desc", "pool.desc"),
    ("domain", "pool.domain"),
    ("name", "pool.name"),
    ("type", "pool.type"),
    ("uid", "pool.uid"),
    ("uid_alt", "pool.uid_alt"),
];

pub(super) fn placements() -> impl Iterator<Item = &'static str> {
    ["pool", "pool.privileges", "pool.uid_numeric"]
        .into_iter()
        .chain(TEXT.map(|(_, path)| path))
}

pub(super) fn validate_source(reference: &Value) -> Result<(), Error> {
    let source = &reference["objects"]["network_endpoint"]["attributes"]["pool"];
    let group = reference["objects"]["group"]["attributes"]
        .as_object()
        .ok_or_else(|| invalid("reported peer pool definition missing"))?;
    if source["type"] != "object_t"
        || source["object_type"] != "group"
        || source["is_array"] == true
        || group.len() != TEXT.len() + 2
        || !TEXT.iter().all(|(field, _)| {
            group
                .get(*field)
                .is_some_and(|rule| rule["type"] == "string_t" && rule["is_array"] != true)
        })
        || group
            .get("privileges")
            .is_none_or(|rule| rule["type"] != "string_t" || rule["is_array"] != true)
        || group
            .get("uid_numeric")
            .is_none_or(|rule| rule["type"] != "long_t" || rule["is_array"] == true)
    {
        return Err(invalid("reported peer pool source domain differs"));
    }
    Ok(())
}

pub(super) fn validate_native(
    native: &ValidationPlan,
    selectors: &[(&str, Option<&str>)],
) -> Result<(), Error> {
    let empty = RawDocument::parse(b"{}")?;
    let check = |path, kind| {
        native.linked_record_value(
            super::POOL,
            &format!("{}.{path}", super::OWNER),
            selectors,
            kind,
        )
    };
    if !check("pool", LinkedRecordValue::EmptyObject(empty.root()))
        || !TEXT
            .iter()
            .all(|(_, path)| check(path, LinkedRecordValue::Text))
        || !check("pool.privileges", LinkedRecordValue::TextArray)
        || !check("pool.uid_numeric", LinkedRecordValue::Integer)
    {
        return Err(invalid("reported peer pool needs typed native authority"));
    }
    Ok(())
}

pub(super) fn collect(source: RawNode<'_>, output: &mut super::Report) -> Result<(), Refusal> {
    let mut values = Map::new();
    output.pairs.push(("pool", "pool"));
    for (field, node) in source.members().ok_or(Refusal::SourceValue)? {
        let (path, value) = match field {
            "privileges" => {
                let items = node.items().ok_or(Refusal::SourceValue)?;
                let strings = items.map(super::text).collect::<Result<Vec<_>, _>>()?;
                ("pool.privileges", Value::Array(strings))
            }
            "uid_numeric" => {
                if source.get("uid").is_none() {
                    return Err(Refusal::SourceValue);
                }
                let value = node
                    .number()
                    .and_then(|number| number.as_i64())
                    .ok_or(Refusal::SourceValue)?;
                ("pool.uid_numeric", Value::from(value))
            }
            _ => {
                let (_, path) = TEXT
                    .iter()
                    .find(|(name, _)| *name == field)
                    .ok_or(Refusal::SourceValue)?;
                (*path, super::text(node)?)
            }
        };
        values.insert(field.into(), value);
        output.pairs.push((path, path));
    }
    output.values.insert("pool".into(), Value::Object(values));
    Ok(())
}
