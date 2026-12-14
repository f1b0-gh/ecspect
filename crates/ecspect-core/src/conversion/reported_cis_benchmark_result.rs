//! Read the reported legacy Config State benchmark result, retaining source occurrences.
use crate::{
    conversion::Refusal,
    raw_document::{Kind, RawNode},
};

pub(super) struct Facts<'a> {
    pub(super) name: &'a str,
    pub(super) description: Option<&'a str>,
    pub(super) rule: Option<RawNode<'a>>,
    pub(super) remediation: Option<Remediation<'a>>,
    source: RawNode<'a>,
}

pub(super) struct Remediation<'a> {
    pub(super) description: &'a str,
    pub(super) references: Option<Vec<&'a str>>,
    pub(super) article_ids: Option<Vec<&'a str>>,
    pub(super) node: RawNode<'a>,
}

impl<'a> Facts<'a> {
    pub(super) fn unconverted(&self) -> impl Iterator<Item = &'a str> {
        self.source
            .members()
            .into_iter()
            .flatten()
            .filter_map(|(key, _)| {
                (!matches!(key, "name" | "desc" | "rule" | "remediation")).then_some(key)
            })
    }
}

pub(super) fn read(record: RawNode<'_>) -> Result<Option<Facts<'_>>, Refusal> {
    record
        .get("cis_benchmark_result")
        .map(read_result)
        .transpose()
}

fn read_result(source: RawNode<'_>) -> Result<Facts<'_>, Refusal> {
    let name = text(source, "name")?
        .filter(|value| !value.trim().is_empty())
        .ok_or(Refusal::SourceValue)?;
    Ok(Facts {
        name,
        description: text(source, "desc")?,
        rule: source.get("rule").map(read_rule).transpose()?,
        remediation: source
            .get("remediation")
            .map(read_remediation)
            .transpose()?,
        source,
    })
}

fn read_rule(node: RawNode<'_>) -> Result<RawNode<'_>, Refusal> {
    if node.kind() != Kind::Object {
        return Err(Refusal::SourceValue);
    }
    let uid = text(node, "uid")?;
    text(node, "name")?;
    let numeric_uid = node
        .get("uid_numeric")
        .map(|value| {
            value
                .number()
                .and_then(|value| value.as_i64())
                .ok_or(Refusal::SourceValue)
        })
        .transpose()?;
    if numeric_uid.is_some() && uid.is_none() {
        return Err(Refusal::SourceValue);
    }
    text(node, "type")?;
    Ok(node)
}

fn read_remediation(node: RawNode<'_>) -> Result<Remediation<'_>, Refusal> {
    let description = text(node, "desc")?.ok_or(Refusal::SourceValue)?;
    for field in ["cis_controls", "kb_article_list"] {
        if let Some(value) = node.get(field) {
            let mut items = value.items().ok_or(Refusal::SourceValue)?;
            if items.any(|entry| entry.members().is_none()) {
                return Err(Refusal::SourceValue);
            }
        }
    }
    Ok(Remediation {
        description,
        references: text_list(node, "references")?,
        article_ids: text_list(node, "kb_articles")?,
        node,
    })
}

fn text<'a>(node: RawNode<'a>, field: &str) -> Result<Option<&'a str>, Refusal> {
    node.get(field)
        .map(|value| value.string().ok_or(Refusal::SourceValue))
        .transpose()
}

fn text_list<'a>(node: RawNode<'a>, field: &str) -> Result<Option<Vec<&'a str>>, Refusal> {
    node.get(field)
        .map(|value| {
            value
                .items()
                .ok_or(Refusal::SourceValue)?
                .map(|entry| entry.string().ok_or(Refusal::SourceValue))
                .collect()
        })
        .transpose()
}
