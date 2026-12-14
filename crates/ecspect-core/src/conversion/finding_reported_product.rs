//! Resolve the reported product identity of one OCSF Finding Info occurrence.
use crate::{
    conversion::Refusal,
    raw_document::{Kind, RawNode},
};
use serde_json::{Map, Value};

pub(crate) const OWNER: &str = "/event/ecspect/finding_product_context";
pub(crate) const BINDING: &str = "primary_finding_product_definition";

pub(crate) struct NativeRecord {
    pub(crate) record: Value,
    pub(crate) unconverted: Vec<String>,
}

pub(crate) struct Product<'a> {
    pub(crate) finding_uid: &'a str,
    pub(crate) uid: Option<&'a str>,
    pub(crate) name: Option<&'a str>,
    pub(crate) numeric_uid: Option<i64>,
    pub(crate) uses_legacy_uid: bool,
    pub(crate) details: Option<RawNode<'a>>,
}

#[derive(Default)]
struct Identity<'a> {
    uid: Option<&'a str>,
    name: Option<&'a str>,
    numeric_uid: Option<i64>,
}

impl<'a> Product<'a> {
    pub(crate) fn read(finding: RawNode<'a>) -> Result<Option<Self>, Refusal> {
        if finding.kind() != Kind::Object {
            return Err(Refusal::SourceValue);
        }
        let legacy = optional_text(finding, "product_uid")?;
        let details = finding.get("product");
        if legacy.is_none() && details.is_none() {
            return Ok(None);
        }
        let finding_uid = optional_text(finding, "uid")?.ok_or(Refusal::SourceValue)?;
        let identity = match details {
            Some(details) => read_identity(details)?,
            None => Identity::default(),
        };
        if let (Some(left), Some(right)) = (legacy, identity.uid)
            && left != right
        {
            return Err(Refusal::SourceValue);
        }
        Ok(Some(Self {
            finding_uid,
            uid: identity.uid.or(legacy),
            name: identity.name,
            numeric_uid: identity.numeric_uid,
            uses_legacy_uid: legacy.is_some(),
            details,
        }))
    }

    pub(crate) fn require_finding(&self, context: RawNode<'_>, class: &str) -> Result<(), Refusal> {
        let entity = context.get("entity").ok_or(Refusal::Association)?;
        if entity.get("id").and_then(RawNode::string) != Some(self.finding_uid)
            || entity.get("sub_type").and_then(RawNode::string) != Some(class)
        {
            return Err(Refusal::Association);
        }
        Ok(())
    }

    pub(crate) fn native_record(&self) -> Result<NativeRecord, Refusal> {
        let mut record = Map::from_iter([
            ("binding".into(), Value::from(BINDING)),
            ("parent_ref".into(), Value::from(OWNER)),
        ]);
        if let Some(value) = self.uid {
            record.insert("product_uid".into(), value.into());
        }
        if let Some(value) = self.name {
            record.insert("definition_name".into(), value.into());
        }
        if let Some(value) = self.numeric_uid {
            record.insert("uid_numeric".into(), value.into());
        }
        let mut unconverted = Vec::new();
        if let Some(product) = self.details {
            for (field, value) in product.members().ok_or(Refusal::SourceValue)? {
                let target = match field {
                    "uid" | "name" | "uid_numeric" => continue,
                    "version" => "definition_version",
                    "vendor_name" => "product_vendor",
                    "cpe_name" => "product_cpe",
                    "lang" => "product_language",
                    "feature" => {
                        record.insert("feature".into(), feature(value, &mut unconverted)?);
                        continue;
                    }
                    _ => {
                        unconverted.push(pointer_segment(field));
                        continue;
                    }
                };
                let text = value.string().ok_or(Refusal::SourceValue)?;
                record.insert(target.into(), text.into());
            }
        }
        Ok(NativeRecord {
            record: Value::Object(record),
            unconverted,
        })
    }
}

fn optional_text<'a>(object: RawNode<'a>, name: &str) -> Result<Option<&'a str>, Refusal> {
    object
        .get(name)
        .map(|value| value.string().ok_or(Refusal::SourceValue))
        .transpose()
}

fn read_identity(details: RawNode<'_>) -> Result<Identity<'_>, Refusal> {
    if details.kind() != Kind::Object {
        return Err(Refusal::SourceValue);
    }
    let uid = optional_text(details, "uid")?;
    let name = optional_text(details, "name")?;
    if uid.is_none() && name.is_none() {
        return Err(Refusal::SourceValue);
    }
    let numeric_uid = details
        .get("uid_numeric")
        .map(|value| {
            uid.ok_or(Refusal::SourceValue)?;
            value
                .number()
                .and_then(|number| number.as_i64())
                .ok_or(Refusal::SourceValue)
        })
        .transpose()?;
    Ok(Identity {
        uid,
        name,
        numeric_uid,
    })
}

fn feature(source: RawNode<'_>, unconverted: &mut Vec<String>) -> Result<Value, Refusal> {
    let identity = read_identity(source)?;
    let mut result = Map::new();
    for (field, value) in [
        ("feature_uid", identity.uid),
        ("feature_name", identity.name),
        ("feature_version", optional_text(source, "version")?),
    ] {
        if let Some(value) = value {
            result.insert(field.into(), value.into());
        }
    }
    if let Some(value) = identity.numeric_uid {
        result.insert("uid_numeric".into(), value.into());
    }
    for (field, _) in source.members().ok_or(Refusal::SourceValue)? {
        if !matches!(field, "uid" | "name" | "uid_numeric" | "version") {
            unconverted.push(format!("feature/{}", pointer_segment(field)));
        }
    }
    Ok(Value::Object(result))
}

fn pointer_segment(field: &str) -> String {
    field.replace('~', "~0").replace('/', "~1")
}
