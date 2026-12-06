//! Write a bounded manager chain after its Proxy User has been associated.
use super::{BUDGET, Refusal, charge, compact, manager_chain, original_owner_path};
use crate::{
    packages::transition::edit::{self, LocatedEdit, Segment},
    raw_document::{Kind, RawDocument, RawNode},
    validation::resolve_pointer,
};
use serde_json::Value;
use std::collections::BTreeSet;

const USERS: &str = "/event/ecspect/user_source_observation";
const POOL: &[Segment<'_>] = &[
    Segment::Key("event"),
    Segment::Key("ecspect"),
    Segment::Key("user_source_observation"),
];

/// Stage the manager tree and the identifiers on its original Proxy relay.
/// The caller renders each User and validates the complete returned event.
pub(crate) fn project_for_relay(
    raw_user: RawNode<'_>,
    context: &RawDocument<'_>,
    relay_pointer: &str,
    mut render_user: impl FnMut(RawNode<'_>, &str, &str, &mut Vec<Value>) -> Result<String, Refusal>,
) -> Result<String, Refusal> {
    let root = context.root();
    let (relay, owner) = relay_owner(root, relay_pointer)?;
    let original = relay.get("user");
    let mut remaining = BUDGET;
    let mut identifiers = match original {
        None => Vec::new(),
        Some(values) => values
            .items()
            .ok_or(Refusal::ContextShape)?
            .map(|value| {
                let text = value.string().ok_or(Refusal::ContextShape)?;
                charge(&mut remaining, text.len().saturating_mul(6) + 32)?;
                Ok(Value::String(text.into()))
            })
            .collect::<Result<Vec<_>, _>>()?,
    };
    let original_count = identifiers.len();
    if original_count > 4096 {
        return Err(Refusal::OutputLimit);
    }
    let candidate = project_managers(raw_user, context, owner, |user, source, target| {
        let body = render_user(user, source, target, &mut identifiers)?;
        verify_manager_identifiers(&body, relay_pointer, &identifiers)?;
        Ok(body)
    })?;
    if identifiers.len() > 4096 {
        return Err(Refusal::OutputLimit);
    }
    let old = original.and_then(RawNode::items).into_iter().flatten();
    if identifiers.len() < original_count
        || old
            .zip(&identifiers)
            .any(|(before, after)| before.string() != after.as_str())
    {
        return Err(Refusal::TargetConflict);
    }
    if identifiers.len() == original_count {
        return Ok(candidate);
    }
    let candidate = RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
    let encoded = serde_json::to_string(&identifiers).map_err(|_| Refusal::Representation)?;
    let encoded = RawDocument::parse(encoded.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
    let mut path = original_owner_path(root, relay_pointer)?;
    path.push(Segment::Key("user"));
    let edit = LocatedEdit {
        value: encoded.root(),
        target: &path,
    };
    if original.is_some() {
        edit::render_text_appends_at(candidate.root(), &[edit])
    } else {
        edit::render_at(candidate.root(), &[edit])
    }
    .map_err(|_| Refusal::ContextShape)?
    .ok_or(Refusal::OutputLimit)
}

fn relay_owner<'a>(
    root: RawNode<'a>,
    relay_pointer: &str,
) -> Result<(RawNode<'a>, usize), Refusal> {
    let relay_path = original_owner_path(root, relay_pointer)?;
    if !matches!(
        relay_path.as_slice(),
        [Segment::Key("related"), Segment::Index(_)]
    ) {
        return Err(Refusal::Association);
    }
    let relay = resolve_pointer(root, relay_pointer).ok_or(Refusal::Association)?;
    let proxy = relay
        .get("ecspect")
        .and_then(|value| value.get("proxy"))
        .ok_or(Refusal::Association)?;
    if proxy.get("context").and_then(RawNode::string) != Some("proxy_address") {
        return Err(Refusal::Association);
    }
    let owner_pointer = proxy
        .get("owner_user_ref")
        .and_then(RawNode::string)
        .ok_or(Refusal::Association)?;
    let owner_path = original_owner_path(root, owner_pointer)?;
    let [prefix @ .., Segment::Index(owner)] = owner_path.as_slice() else {
        return Err(Refusal::Association);
    };
    if prefix != POOL
        || resolve_pointer(root, owner_pointer).is_none_or(|owner| {
            owner.get("context").and_then(RawNode::string) != Some("reported_proxy_owner")
                || owner.get("parent_ref").and_then(RawNode::string) != Some(relay_pointer)
        })
    {
        return Err(Refusal::Association);
    }

    Ok((relay, *owner))
}

/// Resolve the manager occurrences from the source and the finished direct User tree.
pub(in crate::conversion) fn attachment_owners<'a>(
    user: RawNode<'a>,
    context: &RawDocument<'_>,
    relay_pointer: &str,
) -> Result<Vec<manager_chain::Occurrence<'a>>, Refusal> {
    let root = context.root();
    let (_, owner) = relay_owner(root, relay_pointer)?;
    let users = resolve_pointer(root, USERS).ok_or(Refusal::Association)?;
    manager_chain::plan_scoped(
        user,
        Some(users),
        USERS,
        manager_chain::Root::Replay(owner),
        4096,
        &manager_chain::PROXY,
    )
}

fn verify_manager_identifiers(
    body: &str,
    relay_pointer: &str,
    identifiers: &[Value],
) -> Result<(), Refusal> {
    let body = RawDocument::parse(body.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
    let user = body
        .root()
        .get("user")
        .filter(|value| value.kind() == Kind::Object)
        .ok_or(Refusal::ContextShape)?;
    let pool = format!("{relay_pointer}/user/");
    let index = |reference: RawNode<'_>| {
        let tail = reference
            .string()
            .and_then(|path| path.strip_prefix(&pool))
            .ok_or(Refusal::Association)?;
        let index = tail.parse::<usize>().map_err(|_| Refusal::Association)?;
        if tail != index.to_string() || identifiers.get(index).and_then(Value::as_str).is_none() {
            return Err(Refusal::Association);
        }
        Ok(index)
    };
    for field in [
        "uid_ref",
        "name_ref",
        "alternate_uid_ref",
        "numeric_uid_ref",
        "full_name_ref",
        "display_name_ref",
        "email_ref",
        "directory_employee_uid_ref",
        "directory_distinguished_name_ref",
        "directory_display_name_ref",
    ] {
        if let Some(value) = user.get(field) {
            index(value)?;
        }
    }
    if let Some(value) = user.get("directory_email_refs") {
        let mut seen = BTreeSet::new();
        for value in value.items().ok_or(Refusal::ContextShape)? {
            if !seen.insert(index(value)?) {
                return Err(Refusal::Association);
            }
        }
    }
    Ok(())
}

/// Render and stage the references together. The caller selects the root and
/// validates the complete candidate after any other User projections. The
/// renderer supplies the User fields before the manager links are added.
pub(crate) fn project_managers(
    raw_user: RawNode<'_>,
    context: &RawDocument<'_>,
    owner_index: usize,
    mut render_user: impl FnMut(RawNode<'_>, &str, &str) -> Result<String, Refusal>,
) -> Result<String, Refusal> {
    let root = context.root();
    let users = resolve_pointer(root, USERS).ok_or(Refusal::Association)?;
    let owner = users.at(owner_index).ok_or(Refusal::Association)?;
    if owner.get("context").and_then(RawNode::string) != Some("reported_proxy_owner") {
        return Err(Refusal::Association);
    }
    if owner.get("related_manager_ref").is_some() || owner.get("directory_manager_ref").is_some() {
        return Err(Refusal::TargetConflict);
    }
    let replay = owner.get(manager_chain::PROXY.edge).is_some();
    let mode = if replay {
        manager_chain::Root::Replay(owner_index)
    } else {
        manager_chain::Root::Attach(owner_index)
    };
    let chain = manager_chain::plan_scoped(
        raw_user,
        Some(users),
        USERS,
        mode,
        4096,
        &manager_chain::PROXY,
    )?;
    let first = chain.first().ok_or(Refusal::Representation)?;
    let Some(next) = first.manager else {
        return compact(root);
    };
    let mut budget = BUDGET;
    let mut records = Vec::new();
    for row in &chain[1..] {
        let parent = row.parent.ok_or(Refusal::Association)?;
        let target = format!("{USERS}/{}", row.index);
        let body = render_user(row.source, &row.source_pointer, &target)?;
        charge(&mut budget, body.len() + target.len() + 256)?;
        let body = RawDocument::parse(body.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        let expected = manager_body(body.root(), parent, row.manager)?;
        if replay {
            let actual = users.at(row.index).ok_or(Refusal::Association)?;
            let expected =
                RawDocument::parse(expected.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
            if !actual.same_value(expected.root()) {
                return Err(Refusal::TargetConflict);
            }
        } else {
            records.push(expected);
        }
    }
    if replay {
        return compact(root);
    }

    let encoded =
        serde_json::to_string(&format!("{USERS}/{next}")).map_err(|_| Refusal::Representation)?;
    let next = RawDocument::parse(encoded.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
    let documents = records
        .iter()
        .map(|record| RawDocument::parse(record.as_bytes()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| Refusal::OutputLimit)?;
    let appends = documents
        .iter()
        .map(|document| LocatedEdit {
            value: document.root(),
            target: POOL,
        })
        .collect::<Vec<_>>();
    let owner_path = [
        POOL[0],
        POOL[1],
        POOL[2],
        Segment::Index(owner_index),
        Segment::Key(manager_chain::PROXY.edge),
    ];
    let root_link = LocatedEdit {
        value: next.root(),
        target: &owner_path,
    };
    edit::render_at_and_append_objects(root, &[root_link], &appends)
        .map_err(|_| Refusal::ContextShape)?
        .ok_or(Refusal::OutputLimit)
}

fn manager_body(
    body: RawNode<'_>,
    parent: usize,
    manager: Option<usize>,
) -> Result<String, Refusal> {
    if body.kind() != Kind::Object || body.get(manager_chain::PROXY.edge).is_some() {
        return Err(Refusal::Representation);
    }
    let role_json =
        serde_json::to_string(manager_chain::PROXY.role).map_err(|_| Refusal::Representation)?;
    let role = RawDocument::parse(role_json.as_bytes()).map_err(|_| Refusal::Representation)?;
    let parent_json =
        serde_json::to_string(&format!("{USERS}/{parent}")).map_err(|_| Refusal::Representation)?;
    let parent = RawDocument::parse(parent_json.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
    let next_json = manager
        .map(|index| serde_json::to_string(&format!("{USERS}/{index}")))
        .transpose()
        .map_err(|_| Refusal::Representation)?;
    let next = next_json
        .as_deref()
        .map(|json| RawDocument::parse(json.as_bytes()))
        .transpose()
        .map_err(|_| Refusal::OutputLimit)?;
    let mut edits = Vec::from([
        LocatedEdit {
            value: role.root(),
            target: &[Segment::Key("context")],
        },
        LocatedEdit {
            value: parent.root(),
            target: &[Segment::Key("parent_ref")],
        },
    ]);
    if let Some(next) = &next {
        edits.push(LocatedEdit {
            value: next.root(),
            target: &[Segment::Key(manager_chain::PROXY.edge)],
        });
    }
    edit::render_at(body, &edits)
        .map_err(|_| Refusal::ContextShape)?
        .ok_or(Refusal::OutputLimit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;

    #[test]
    fn manager_values_extend_only_the_selected_existing_relay() -> Result<(), Error> {
        let context = RawDocument::parse(
            br#"{
            "event":{"ecspect":{"user_source_observation":[
                {"context":"reported_proxy_owner","parent_ref":"/related/0"},
                {"context":"reported_proxy_owner","parent_ref":"/related/1"}
            ]}},
            "related":[
                {"user":["existing"],"ecspect":{"proxy":{"context":"proxy_address",
                    "owner_user_ref":"/event/ecspect/user_source_observation/0"}}},
                {"user":["existing"],"ecspect":{"proxy":{"context":"proxy_address",
                    "owner_user_ref":"/event/ecspect/user_source_observation/1"}}}
            ]
        }"#,
        )?;
        let raw =
            RawDocument::parse(br#"{"uid":"same","ldap_person":{"manager":{"uid":"manager"}}}"#)?;
        let render = |source: RawNode<'_>, _: &str, _: &str, user: &mut Vec<Value>| {
            let uid = source
                .get("uid")
                .and_then(RawNode::string)
                .ok_or(Refusal::SourceValue)?;
            let index = user
                .iter()
                .position(|value| value.as_str() == Some(uid))
                .unwrap_or_else(|| {
                    user.push(Value::String(uid.into()));
                    user.len() - 1
                });
            serde_json::to_string(
                &serde_json::json!({"user":{"uid_ref":format!("/related/1/user/{index}")}}),
            )
            .map_err(|_| Refusal::Representation)
        };
        let output = project_for_relay(raw.root(), &context, "/related/1", render)
            .map_err(|why| Error::Invalid(format!("Local manager refused: {why:?}")))?;
        let projected = RawDocument::parse(output.as_bytes())?;
        let root = projected.root();
        let claims = attachment_owners(raw.root(), &projected, "/related/1")
            .map_err(|why| Error::Invalid(format!("Manager claims refused: {why:?}")))?;
        assert_eq!(claims.len(), 2);
        assert_eq!(claims[0].index, 1);
        assert_eq!(claims[1].index, 2);
        assert_eq!(claims[1].parent, Some(1));
        assert_eq!(claims[1].source_pointer, "/ldap_person/manager");
        assert!(matches!(
            attachment_owners(raw.root(), &projected, "/related/0"),
            Err(Refusal::TargetConflict)
        ));
        assert_eq!(
            resolve_pointer(root, "/related/0/user/0").and_then(RawNode::string),
            Some("existing")
        );
        assert!(resolve_pointer(root, "/related/0/user/1").is_none());
        assert_eq!(
            resolve_pointer(root, "/related/1/user/1").and_then(RawNode::string),
            Some("manager")
        );
        assert_eq!(
            resolve_pointer(root, &format!("{USERS}/2/user/uid_ref")).and_then(RawNode::string),
            Some("/related/1/user/1")
        );
        assert_eq!(
            project_for_relay(raw.root(), &projected, "/related/1", render)
                .map_err(|why| Error::Invalid(format!("Local replay refused: {why:?}")))?,
            output
        );

        let crossed = output.replace(
            "\"parent_ref\":\"/related/1\"",
            "\"parent_ref\":\"/related/0\"",
        );
        let crossed = RawDocument::parse(crossed.as_bytes())?;
        assert!(matches!(
            project_for_relay(raw.root(), &crossed, "/related/1", render),
            Err(Refusal::Association)
        ));
        let crossed_manager =
            project_for_relay(raw.root(), &context, "/related/1", |_, _, _, _| {
                Ok(r#"{"user":{"uid_ref":"/related/0/user/0"}}"#.into())
            });
        assert!(matches!(crossed_manager, Err(Refusal::Association)));
        let duplicated = project_for_relay(raw.root(), &context, "/related/1", |_, _, _, _| {
            Ok(
                r#"{"user":{"directory_email_refs":["/related/1/user/0","/related/1/user/0"]}}"#
                    .into(),
            )
        });
        assert!(matches!(duplicated, Err(Refusal::Association)));
        Ok(())
    }

    #[test]
    fn appends_a_whole_manager_chain_and_rejects_an_edited_replay() -> Result<(), Error> {
        let context = RawDocument::parse(br#"{"event":{"ecspect":{"user_source_observation":[
            {"context":"reported_proxy_owner"},{"context":"unrelated","point":2.36000000000000000001}
        ]}}}"#)?;
        let input = RawDocument::parse(
            br#"{"uid":"same","ldap_person":{"manager":{
            "uid":"same","ldap_person":{"manager":{"uid":"same"}}
        }}}"#,
        )?;
        let apply = |context: &RawDocument<'_>| {
            project_managers(input.root(), context, 0, |source, _, _| {
                let uid = source
                    .get("uid")
                    .and_then(RawNode::string)
                    .ok_or(Refusal::SourceValue)?;
                serde_json::to_string(&serde_json::json!({"user":{"reported_uid":uid}}))
                    .map_err(|_| Refusal::Representation)
            })
        };
        let output =
            apply(&context).map_err(|why| Error::Invalid(format!("Append refused: {why:?}")))?;
        let candidate = RawDocument::parse(output.as_bytes())?;
        let users = resolve_pointer(candidate.root(), USERS)
            .ok_or_else(|| Error::Invalid("Missing User pool".into()))?;
        for (index, link, expected) in [
            (0, "proxy_manager_ref", 2),
            (2, "parent_ref", 0),
            (2, "proxy_manager_ref", 3),
            (3, "parent_ref", 2),
        ] {
            assert_eq!(
                users
                    .at(index)
                    .and_then(|row| row.get(link))
                    .and_then(RawNode::string),
                Some(format!("{USERS}/{expected}").as_str())
            );
        }
        assert_eq!(
            users
                .at(1)
                .and_then(|row| row.get("point"))
                .and_then(RawNode::number_token),
            Some("2.36000000000000000001")
        );
        assert_eq!(
            apply(&candidate).map_err(|why| Error::Invalid(format!("Replay refused: {why:?}")))?,
            output
        );

        let changed = output.replacen(
            "\"reported_uid\":\"same\"",
            "\"reported_uid\":\"different\"",
            1,
        );
        assert!(matches!(
            apply(&RawDocument::parse(changed.as_bytes())?),
            Err(Refusal::TargetConflict)
        ));
        let legacy = output.replacen("\"proxy_related_manager\"", "\"related_manager\"", 1);
        assert!(matches!(
            apply(&RawDocument::parse(legacy.as_bytes())?),
            Err(Refusal::Association)
        ));
        Ok(())
    }
}
