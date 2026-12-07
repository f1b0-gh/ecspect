//! Plan recursive LDAP user occurrences without guessing from user identifiers.
use crate::{
    conversion::Refusal,
    raw_document::{Kind, RawNode},
};
use std::collections::BTreeSet;

pub enum Root {
    Append,
    Attach(usize),
    Replay(usize),
}

pub struct Layout {
    pub edge: &'static str,
    pub role: &'static str,
}

const STANDARD: Layout = Layout {
    edge: "related_manager_ref",
    role: "related_manager",
};

pub const PROXY: Layout = Layout {
    edge: "proxy_manager_ref",
    role: "proxy_related_manager",
};

pub struct Occurrence<'a> {
    pub source: RawNode<'a>,
    pub source_pointer: String,
    pub index: usize,
    pub parent: Option<usize>,
    pub manager: Option<usize>,
}

/// The caller has already admitted the original root binding and source record.
/// Each new manager is an occurrence, even when every reported UID is identical.
pub fn plan<'a>(
    source: RawNode<'a>,
    existing: Option<RawNode<'_>>,
    pool_pointer: &str,
    root: Root,
    record_limit: usize,
) -> Result<Vec<Occurrence<'a>>, Refusal> {
    plan_scoped(
        source,
        existing,
        pool_pointer,
        root,
        record_limit,
        &STANDARD,
    )
}

pub fn plan_scoped<'a>(
    mut source: RawNode<'a>,
    existing: Option<RawNode<'_>>,
    pool_pointer: &str,
    root: Root,
    record_limit: usize,
    layout: &Layout,
) -> Result<Vec<Occurrence<'a>>, Refusal> {
    let count = existing
        .map(|pool| {
            pool.items()
                .map(|items| items.len())
                .ok_or(Refusal::Association)
        })
        .transpose()?
        .unwrap_or_default();
    let replay = matches!(root, Root::Replay(_));
    let attach = matches!(root, Root::Attach(_));
    let mut index = match root {
        Root::Append => count,
        Root::Attach(index) => {
            let selected = existing
                .and_then(|pool| pool.at(index))
                .filter(|value| value.kind() == Kind::Object)
                .ok_or(Refusal::Association)?;
            if selected.get(layout.edge).is_some() {
                return Err(Refusal::TargetConflict);
            }
            index
        }
        Root::Replay(index) if index < count => index,
        Root::Replay(_) => return Err(Refusal::Association),
    };
    let mut parent = None;
    let mut source_pointer = String::new();
    let mut records = Vec::new();
    let mut used = BTreeSet::new();
    loop {
        if records.len() >= record_limit || index >= record_limit {
            return Err(Refusal::OutputLimit);
        }
        if source.kind() != Kind::Object {
            return Err(Refusal::SourceValue);
        }
        let next_source = match source.get("ldap_person") {
            Some(directory) if directory.kind() == Kind::Object => directory.get("manager"),
            Some(_) => return Err(Refusal::SourceValue),
            None => None,
        };
        let manager = if replay {
            if !used.insert(index) {
                return Err(Refusal::Association);
            }
            let current = existing
                .and_then(|pool| pool.at(index))
                .filter(|value| value.kind() == Kind::Object)
                .ok_or(Refusal::Association)?;
            if let Some(parent) = parent {
                let previous = format!("{pool_pointer}/{parent}");
                if current.get("context").and_then(RawNode::string) != Some(layout.role)
                    || current.get("parent_ref").and_then(RawNode::string)
                        != Some(previous.as_str())
                {
                    return Err(Refusal::Association);
                }
            }
            match (next_source, current.get(layout.edge)) {
                (None, None) => None,
                (Some(_), Some(reference)) => Some(resolve(reference, pool_pointer, count)?),
                _ => return Err(Refusal::TargetConflict),
            }
        } else {
            next_source.map(|_| {
                if attach && parent.is_none() {
                    count
                } else {
                    index.saturating_add(1)
                }
            })
        };
        records.push(Occurrence {
            source,
            source_pointer: source_pointer.clone(),
            index,
            parent,
            manager,
        });
        match (next_source, manager) {
            (Some(next), Some(to)) => {
                source_pointer.push_str("/ldap_person/manager");
                source = next;
                parent = Some(index);
                index = to;
            }
            (None, None) => return Ok(records),
            _ => return Err(Refusal::Representation),
        }
    }
}

fn resolve(reference: RawNode<'_>, pool: &str, count: usize) -> Result<usize, Refusal> {
    let suffix = reference
        .string()
        .and_then(|path| path.strip_prefix(pool))
        .and_then(|path| path.strip_prefix('/'))
        .ok_or(Refusal::Association)?;
    let index = suffix.parse::<usize>().map_err(|_| Refusal::Association)?;
    if index >= count || suffix != index.to_string() {
        return Err(Refusal::Association);
    }
    Ok(index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Error, raw_document::RawDocument};

    const POOL: &str = "/event/ecspect/user_source_observation";
    const SOURCE: &[u8] = br#"{"uid":"same","ldap_person":{"manager":{"uid":"same","ldap_person":{"manager":{"uid":"same"}}}}}"#;

    #[test]
    fn repeated_source_ids_keep_distinct_manager_occurrences() -> Result<(), Error> {
        let input = RawDocument::parse(SOURCE)?;
        let decoy = RawDocument::parse(b"[{}]")?;
        let rows = plan(input.root(), Some(decoy.root()), POOL, Root::Append, 4096)
            .map_err(|reason| Error::Invalid(format!("Fresh chain refused: {reason:?}")))?;
        let links: Vec<_> = rows
            .iter()
            .map(|row| (row.index, row.parent, row.manager))
            .collect();
        assert_eq!(
            links,
            [
                (1, None, Some(2)),
                (2, Some(1), Some(3)),
                (3, Some(2), None)
            ]
        );
        assert_eq!(
            rows[2].source_pointer,
            "/ldap_person/manager/ldap_person/manager"
        );
        assert!(
            rows.iter()
                .all(|row| row.source.get("uid").and_then(RawNode::string) == Some("same"))
        );
        assert!(matches!(
            plan(input.root(), Some(decoy.root()), POOL, Root::Append, 3),
            Err(Refusal::OutputLimit)
        ));
        Ok(())
    }

    #[test]
    fn attaches_after_the_full_pool_from_an_existing_root() -> Result<(), Error> {
        let input = RawDocument::parse(SOURCE)?;
        let context =
            RawDocument::parse(br#"[{"context":"reported_proxy_owner"},{"context":"decoy"}]"#)?;
        let rows = plan(
            input.root(),
            Some(context.root()),
            POOL,
            Root::Attach(0),
            4096,
        )
        .map_err(|why| Error::Invalid(format!("Manager attachment refused: {why:?}")))?;
        assert_eq!(
            rows.iter()
                .map(|row| (row.index, row.parent, row.manager))
                .collect::<Vec<_>>(),
            [
                (0, None, Some(2)),
                (2, Some(0), Some(3)),
                (3, Some(2), None)
            ],
        );
        assert!(matches!(
            plan(input.root(), Some(context.root()), POOL, Root::Attach(0), 3),
            Err(Refusal::OutputLimit)
        ));
        let occupied = RawDocument::parse(
            br#"[{"context":"reported_proxy_owner","related_manager_ref":"/unknown/1"}]"#,
        )?;
        assert!(matches!(
            plan(
                input.root(),
                Some(occupied.root()),
                POOL,
                Root::Attach(0),
                4096
            ),
            Err(Refusal::TargetConflict)
        ));
        Ok(())
    }

    #[test]
    fn replay_follows_explicit_positions_and_refuses_wrong_parent() -> Result<(), Error> {
        let input = RawDocument::parse(SOURCE)?;
        let context = format!(
            r#"[
            {{"context":"related_manager","parent_ref":"{POOL}/1"}},
            {{"context":"related_manager","parent_ref":"{POOL}/3","related_manager_ref":"{POOL}/0"}},
            {{"context":"related_manager","parent_ref":"{POOL}/3"}},
            {{"context":"finding_assignee","related_manager_ref":"{POOL}/1"}}
        ]"#
        );
        let valid = RawDocument::parse(context.as_bytes())?;
        let rows = plan(
            input.root(),
            Some(valid.root()),
            POOL,
            Root::Replay(3),
            4096,
        )
        .map_err(|reason| Error::Invalid(format!("Exact replay refused: {reason:?}")))?;
        assert_eq!(
            rows.iter().map(|row| row.index).collect::<Vec<_>>(),
            [3, 1, 0]
        );
        let wrong = context.replace(&format!("{POOL}/0"), &format!("{POOL}/2"));
        let wrong = RawDocument::parse(wrong.as_bytes())?;
        assert!(matches!(
            plan(
                input.root(),
                Some(wrong.root()),
                POOL,
                Root::Replay(3),
                4096
            ),
            Err(Refusal::Association)
        ));
        let shorter = RawDocument::parse(br#"{"uid":"same"}"#)?;
        assert!(matches!(
            plan(
                shorter.root(),
                Some(valid.root()),
                POOL,
                Root::Replay(3),
                4096
            ),
            Err(Refusal::TargetConflict)
        ));
        Ok(())
    }
}
