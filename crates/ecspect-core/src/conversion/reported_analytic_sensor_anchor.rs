//! Establish one unchanged generating rule from all reported analytic witnesses.
use crate::{
    conversion::Refusal,
    raw_document::{Kind, RawNode},
};

pub(super) struct Binding {
    pub(super) pointer: String,
    pub(super) index: Option<usize>,
    pub(super) witnesses: Vec<(&'static str, &'static str)>,
}

pub(super) fn bind(
    source: RawNode<'_>,
    before: RawNode<'_>,
    after: RawNode<'_>,
    role: &str,
    identity_group: &str,
) -> Result<Binding, Refusal> {
    let uid = reported_text(source, "uid")?;
    let name = reported_text(source, "name")?;
    let numeric = source
        .get("uid_numeric")
        .map(|value| {
            value
                .number()
                .and_then(|value| value.as_i64())
                .ok_or(Refusal::SourceValue)
        })
        .transpose()?;
    if numeric.is_some() && uid.is_none() {
        return Err(Refusal::SourceValue);
    }
    if uid.is_none() && name.is_none() {
        return Err(Refusal::SourceContextIdentity);
    }
    let matches = |rule: RawNode<'_>| {
        rule.get("ecspect")
            .and_then(|value| value.get("analytic"))
            .and_then(|value| value.get("context"))
            .and_then(RawNode::string)
            == Some(role)
            && name.is_none_or(|name| rule.get("name").and_then(RawNode::string) == Some(name))
            && uid.is_none_or(|uid| matches_uid(rule, uid, numeric, identity_group))
    };
    let (index, original) = unique(before, &matches)?;
    let (staged_index, staged) = unique(after, &matches)?;
    if index != staged_index || !original.same_value(staged) {
        return Err(Refusal::SourceContextIdentity);
    }
    let mut witnesses = Vec::new();
    if uid.is_some() {
        let leaf = if original
            .get("id")
            .is_some_and(|id| id.kind() == Kind::Array)
        {
            "id/0"
        } else {
            "id"
        };
        witnesses.push(("uid", leaf));
    }
    if name.is_some() {
        witnesses.push(("name", "name"));
    }
    if numeric.is_some() {
        witnesses.push(("uid_numeric", "id/1"));
    }
    Ok(Binding {
        pointer: index.map_or_else(|| "/rule".into(), |index| format!("/rule/{index}")),
        index,
        witnesses,
    })
}

fn reported_text<'a>(node: RawNode<'a>, field: &str) -> Result<Option<&'a str>, Refusal> {
    node.get(field)
        .map(|value| {
            value
                .string()
                .filter(|value| !value.trim().is_empty())
                .ok_or(Refusal::SourceValue)
        })
        .transpose()
}

fn matches_uid(rule: RawNode<'_>, uid: &str, numeric: Option<i64>, identity_group: &str) -> bool {
    let Some(id) = rule.get("id") else {
        return false;
    };
    if let Some(tuple) = id.items() {
        let layout = rule
            .get("ecspect")
            .and_then(|value| value.get(identity_group))
            .and_then(|value| value.get("identity_layout"))
            .and_then(RawNode::string);
        return layout == Some("producer_numeric")
            && tuple.len() == 2
            && id.at(0).and_then(RawNode::string) == Some(uid)
            && numeric.is_none_or(|value| {
                id.at(1)
                    .and_then(RawNode::string)
                    .and_then(|value| value.parse::<i64>().ok())
                    == Some(value)
            });
    }
    numeric.is_none() && id.string() == Some(uid)
}

fn unique<'a>(
    record: RawNode<'a>,
    matches: &impl Fn(RawNode<'a>) -> bool,
) -> Result<(Option<usize>, RawNode<'a>), Refusal> {
    let rules = record.get("rule").ok_or(Refusal::SourceContextIdentity)?;
    if rules.kind() == Kind::Object {
        return matches(rules)
            .then_some((None, rules))
            .ok_or(Refusal::SourceContextIdentity);
    }
    let mut selected = rules
        .items()
        .ok_or(Refusal::ContextShape)?
        .enumerate()
        .filter(|&(_, rule)| matches(rule));
    let (index, first) = selected.next().ok_or(Refusal::SourceContextIdentity)?;
    if selected.next().is_some() {
        return Err(Refusal::SourceContextIdentity);
    }
    Ok((Some(index), first))
}
