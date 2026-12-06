//! Preserve every pinned OS field on its independently anchored peer.
use super::{
    Error, LinkedRecordValue, MAX_DECIMAL_BYTES, Map, RawNode, Refusal, ValidationPlan, Value,
    invalid,
};

const TEXT: [(&str, &str); 10] = [
    ("build", "os.build"),
    ("country", "os.country"),
    ("cpe_name", "os.cpe_name"),
    ("edition", "os.edition"),
    ("kernel_release", "os.kernel_release"),
    ("lang", "os.lang"),
    ("name", "os.name"),
    ("sp_name", "os.sp_name"),
    ("type", "os.type"),
    ("version", "os.version"),
];
const INTEGER: [(&str, &str, &str, &str); 2] = [
    (
        "cpu_bits",
        "os.cpu_bits",
        "cpu_bits_decimal",
        "os.cpu_bits_decimal",
    ),
    ("sp_ver", "os.sp_ver", "sp_ver_decimal", "os.sp_ver_decimal"),
];
const CODES: [i64; 12] = [0, 99, 100, 101, 200, 201, 300, 301, 302, 400, 401, 402];

pub(super) fn placements() -> impl Iterator<Item = (&'static str, &'static str)> {
    [("os", "os"), ("os.type_id", "os.type_id")]
        .into_iter()
        .chain(TEXT.map(|(_, path)| (path, path)))
        .chain(
            INTEGER
                .into_iter()
                .flat_map(|(_, path, _, decimal)| [(path, path), (path, decimal)]),
        )
}

pub(super) fn validate_source(reference: &Value) -> Result<(), Error> {
    let source = &reference["objects"]["network_endpoint"]["attributes"]["os"];
    let attrs = reference["objects"]["os"]["attributes"]
        .as_object()
        .ok_or_else(|| invalid("reported peer OS definition missing"))?;
    let release = crate::conversion::OcsfRelease::from_reference(reference)?;
    let requirement = |field: &str| match (release, field) {
        (_, "name" | "type_id") => "required",
        (crate::conversion::OcsfRelease::V1_10_0, "sp_name" | "sp_ver" | "version") => {
            "recommended"
        }
        _ => "optional",
    };
    let conforms = |field: &str, kind: &str| {
        attrs.get(field).is_some_and(|rule| {
            rule["type"] == kind
                && matches!(rule.get("is_array"), None | Some(Value::Bool(false)))
                && rule["requirement"] == requirement(field)
        })
    };
    if source["type"] != "object_t"
        || source["object_type"] != "os"
        || !matches!(source.get("is_array"), None | Some(Value::Bool(false)))
        || attrs.len() != TEXT.len() + INTEGER.len() + 1
        || !TEXT.iter().all(|(field, _)| conforms(field, "string_t"))
        || !INTEGER
            .iter()
            .all(|(field, _, _, _)| conforms(field, "integer_t"))
        || !conforms("type_id", "integer_t")
        || attrs["type_id"]["enum"]
            .as_object()
            .is_none_or(|enumeration| {
                enumeration.len() != CODES.len()
                    || !CODES
                        .iter()
                        .all(|code| enumeration.contains_key(&code.to_string()))
            })
    {
        return Err(invalid("reported peer OS source domain differs"));
    }
    Ok(())
}

pub(super) fn validate_native(
    native: &ValidationPlan,
    selectors: &[(&str, Option<&str>)],
) -> Result<(), Error> {
    let check = |path, kind| {
        native.linked_record_value(
            super::POOL,
            &format!("{}.{path}", super::OWNER),
            selectors,
            kind,
        )
    };
    if !check("os.type_id", LinkedRecordValue::Integer)
        || !TEXT
            .iter()
            .all(|(_, path)| check(path, LinkedRecordValue::Text))
        || !INTEGER.iter().all(|(_, path, _, decimal)| {
            check(path, LinkedRecordValue::Integer)
                && check(
                    decimal,
                    LinkedRecordValue::IntegerDecimal {
                        max_bytes: MAX_DECIMAL_BYTES,
                    },
                )
        })
    {
        return Err(invalid("reported peer OS needs typed native authority"));
    }
    Ok(())
}

pub(super) fn collect(source: RawNode<'_>, output: &mut super::Report) -> Result<(), Refusal> {
    let mut values = Map::new();
    let code = source
        .get("type_id")
        .and_then(RawNode::number)
        .and_then(|n| n.as_i64())
        .filter(|code| CODES.contains(code))
        .ok_or(Refusal::SourceValue)?;
    if source.get("name").is_none() {
        return Err(Refusal::SourceValue);
    }
    values.insert("type_id".into(), Value::from(code));
    output
        .pairs
        .extend([("os", "os"), ("os.type_id", "os.type_id")]);
    for (field, node) in source.members().ok_or(Refusal::SourceValue)? {
        if field == "type_id" {
            continue;
        }
        if let Some(&(_, path)) = TEXT.iter().find(|(name, _)| *name == field) {
            values.insert(field.into(), super::text(node)?);
            output.pairs.push((path, path));
            continue;
        }
        let (key, path, decimal, decimal_path) = INTEGER
            .into_iter()
            .find(|(name, _, _, _)| *name == field)
            .ok_or(Refusal::SourceValue)?;
        let number = node
            .number()
            .filter(|n| n.is_integer())
            .ok_or(Refusal::SourceValue)?;
        if let Some(value) = number.as_i64() {
            values.insert(key.into(), Value::from(value));
            output.pairs.push((path, path));
        } else {
            let encoded = number
                .integer_text(MAX_DECIMAL_BYTES)
                .ok_or(Refusal::OutputLimit)?;
            values.insert(decimal.into(), Value::String(encoded));
            output.pairs.push((path, decimal_path));
        }
    }
    output.values.insert("os".into(), Value::Object(values));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{conversion::OcsfRelease, raw_document::RawDocument};
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn reported_os_recommendations_follow_the_source_release() -> Result<(), Error> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for (release, expected, other) in [
            (OcsfRelease::V1_9_0, "optional", "recommended"),
            (OcsfRelease::V1_10_0, "recommended", "optional"),
        ] {
            let mut reference = release.load(&root)?;
            validate_source(&reference)?;
            for field in ["sp_name", "sp_ver", "version"] {
                let attributes = &mut reference["objects"]["os"]["attributes"];
                assert_eq!(attributes[field]["requirement"], expected);
                attributes[field]["requirement"] = json!(other);
                assert!(validate_source(&reference).is_err());
                reference["objects"]["os"]["attributes"][field]["requirement"] = json!(expected);
            }
        }
        Ok(())
    }

    #[test]
    fn reported_os_keeps_present_recommendations_and_accepts_their_absence() -> Result<(), Error> {
        for value in [
            json!({"name":"Example OS","type_id":100}),
            json!({"name":"Example OS","type_id":100,"sp_name":"Pack","sp_ver":0,"version":"2"}),
        ] {
            let bytes = serde_json::to_vec(&value)?;
            let raw = RawDocument::parse(&bytes)?;
            let mut report = super::super::Report::default();
            collect(raw.root(), &mut report)
                .map_err(|why| Error::Invalid(format!("OS refused: {why:?}")))?;
            assert_eq!(report.values.get("os"), Some(&value));
        }
        Ok(())
    }
}
