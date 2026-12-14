//! Bind an OCSF permission analysis to the corresponding existing native occurrence.
use crate::{
    conversion::Refusal,
    raw_document::{Kind, RawNode},
    validation::resolve_pointer,
};

const ANALYSIS: &str = "/event/ecspect/permission_analysis/";
const GRANTS: &str = "/event/ecspect/analyzed_permissions/";

struct Policy<'a> {
    uid: Option<&'a str>,
    name: Option<&'a str>,
    numeric: Option<i64>,
}

impl<'a> Policy<'a> {
    fn read(value: RawNode<'a>) -> Result<Self, Refusal> {
        if value.kind() != Kind::Object {
            return Err(Refusal::SourceValue);
        }
        let uid = reported_text(value, "uid")?;
        let name = reported_text(value, "name")?;
        let numeric = value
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
        Ok(Self { uid, name, numeric })
    }

    fn matches(&self, native: RawNode<'_>) -> bool {
        native
            .get("ecspect")
            .and_then(|node| node.get("context"))
            .and_then(|node| node.get("role"))
            .and_then(RawNode::string)
            == Some("iam_permission_policy")
            && self
                .uid
                .is_none_or(|uid| native.get("id").and_then(RawNode::string) == Some(uid))
            && self
                .name
                .is_none_or(|name| native.get("name").and_then(RawNode::string) == Some(name))
            && self.numeric.is_none_or(|numeric| {
                native
                    .get("raw")
                    .and_then(|node| node.get("uid_numeric"))
                    .and_then(RawNode::number)
                    .and_then(|value| value.as_i64())
                    == Some(numeric)
            })
    }
}

struct Owner<'a> {
    index: usize,
    result: RawNode<'a>,
    policy: Option<(&'a str, RawNode<'a>)>,
}

/// Call only after native input validation verified the policy and grant relations.
pub(super) fn select(
    source: RawNode<'_>,
    original: RawNode<'_>,
    staged: RawNode<'_>,
) -> Result<usize, Refusal> {
    if source.kind() != Kind::Object {
        return Err(Refusal::SourceValue);
    }
    let policy = source.get("policy").map(Policy::read).transpose()?;
    let grants = source
        .get("granted_privileges")
        .map(|list| {
            let items = list.items().ok_or(Refusal::SourceValue)?;
            if items.len() > 4096 {
                return Err(Refusal::OutputLimit);
            }
            items
                .map(|item| item.string().ok_or(Refusal::SourceValue))
                .collect::<Result<Vec<_>, _>>()
        })
        .transpose()?;
    if policy.is_none() && grants.as_ref().is_none_or(Vec::is_empty) {
        return Err(Refusal::SourceContextIdentity);
    }
    let before = unique(original, policy.as_ref(), grants.as_deref())?;
    let after = unique(staged, policy.as_ref(), grants.as_deref())?;
    let stable_policy = match (before.policy, after.policy) {
        (None, None) => true,
        (Some((a, left)), Some((b, right))) => a == b && left.same_value(right),
        _ => false,
    };
    if before.index != after.index
        || !stable_policy
        || !before.result.same_value(after.result)
        || (grants.is_some() && !same_grants(original, staged, before.result))
    {
        return Err(Refusal::SourceContextIdentity);
    }
    Ok(before.index)
}

fn same_grants(original: RawNode<'_>, staged: RawNode<'_>, result: RawNode<'_>) -> bool {
    let Some(mut refs) = result.get("grant_refs").and_then(RawNode::items) else {
        return false;
    };
    refs.all(|reference| {
        let Some(path) = reference.string() else {
            return false;
        };
        let Some(left) = resolve_pointer(original, path) else {
            return false;
        };
        resolve_pointer(staged, path).is_some_and(|right| left.same_value(right))
    })
}

fn unique<'a>(
    root: RawNode<'a>,
    policy: Option<&Policy<'_>>,
    source_grants: Option<&[&str]>,
) -> Result<Owner<'a>, Refusal> {
    let event = root
        .get("event")
        .and_then(|node| node.get("ecspect"))
        .ok_or(Refusal::SourceContextIdentity)?;
    let results = event
        .get("permission_analysis")
        .and_then(RawNode::items)
        .ok_or(Refusal::SourceContextIdentity)?;
    if results.len() > 4096 {
        return Err(Refusal::OutputLimit);
    }
    let mut matched = None;
    if let Some(policy) = policy {
        let links = event
            .get("permission_policy_link")
            .and_then(RawNode::items)
            .ok_or(Refusal::SourceContextIdentity)?;
        if links.len() > 4096 {
            return Err(Refusal::OutputLimit);
        }
        for link in links {
            let policy_ref = link
                .get("policy_ref")
                .and_then(RawNode::string)
                .ok_or(Refusal::ContextShape)?;
            let native = resolve_pointer(root, policy_ref).ok_or(Refusal::ContextShape)?;
            if !policy.matches(native) {
                continue;
            }
            let reference = link
                .get("permission_ref")
                .and_then(RawNode::string)
                .ok_or(Refusal::ContextShape)?;
            let index = reference
                .strip_prefix(ANALYSIS)
                .and_then(|value| value.parse::<usize>().ok())
                .filter(|&index| reference == format!("{ANALYSIS}{index}"))
                .ok_or(Refusal::ContextShape)?;
            let result = resolve_pointer(root, reference).ok_or(Refusal::ContextShape)?;
            if matches_grants(root, result, source_grants)? {
                retain(
                    &mut matched,
                    Owner {
                        index,
                        result,
                        policy: Some((policy_ref, native)),
                    },
                )?;
            }
        }
    } else {
        for (index, result) in results.enumerate() {
            if matches_grants(root, result, source_grants)? {
                retain(
                    &mut matched,
                    Owner {
                        index,
                        result,
                        policy: None,
                    },
                )?;
            }
        }
    }
    matched.ok_or(Refusal::SourceContextIdentity)
}

fn retain<'a>(chosen: &mut Option<Owner<'a>>, candidate: Owner<'a>) -> Result<(), Refusal> {
    if chosen.is_some() {
        return Err(Refusal::SourceContextIdentity);
    }
    *chosen = Some(candidate);
    Ok(())
}

fn matches_grants(
    root: RawNode<'_>,
    result: RawNode<'_>,
    expected: Option<&[&str]>,
) -> Result<bool, Refusal> {
    let Some(expected) = expected else {
        return Ok(true);
    };
    let Some(references) = result.get("grant_refs") else {
        return Ok(false);
    };
    let references = references.items().ok_or(Refusal::ContextShape)?;
    if references.len() != expected.len() {
        return Ok(false);
    }
    for (reference, expected) in references.zip(expected) {
        let reference = reference.string().ok_or(Refusal::ContextShape)?;
        if !reference
            .strip_prefix(GRANTS)
            .is_some_and(|tail| !tail.contains('/'))
        {
            return Err(Refusal::ContextShape);
        }
        let grant = resolve_pointer(root, reference).ok_or(Refusal::ContextShape)?;
        let path = grant
            .get("value_ref")
            .and_then(RawNode::string)
            .ok_or(Refusal::ContextShape)?;
        if resolve_pointer(root, path).and_then(RawNode::string) != Some(*expected) {
            return Ok(false);
        }
    }
    Ok(true)
}

fn reported_text<'a>(node: RawNode<'a>, key: &str) -> Result<Option<&'a str>, Refusal> {
    node.get(key)
        .map(|value| {
            value
                .string()
                .filter(|value| !value.trim().is_empty())
                .ok_or(Refusal::SourceValue)
        })
        .transpose()
}
