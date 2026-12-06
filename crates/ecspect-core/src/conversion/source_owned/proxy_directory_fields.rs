//! Reuse the native owned-record codec for the LDAP body of a selected Proxy User.
use super::*;
use crate::model::relations::ValueType;

const USER_POOL: &str = "event.ecspect.user_source_observation";
const USER_POINTER: &str = "/event/ecspect/user_source_observation";
const IDENTIFIERS: &[(&str, &str, bool)] = &[
    ("display_name", "directory_display_name_ref", false),
    ("employee_uid", "directory_employee_uid_ref", false),
    ("ldap_dn", "directory_distinguished_name_ref", false),
    ("email_addrs", "directory_email_refs", true),
];

pub struct ProxyDirectoryFields {
    source: source_presence::Plan,
    body: Node,
}

impl ProxyDirectoryFields {
    pub fn compile(
        declaration: Value,
        reference: &Value,
        native: &ValidationPlan,
    ) -> Result<Self, Error> {
        let declaration: Child = serde_json::from_value(declaration)?;
        if declaration.source != "ldap_person"
            || declaration.source_object != "ldap_person"
            || declaration.target != "user.directory"
            || declaration.array
            || !declaration.flatten
            || !declaration.source_omissions.is_empty()
        {
            return Err(invalid("Proxy LDAP body differs from its native owner"));
        }
        let mut references = Vec::new();
        let mut linked_members = vec![("manager".into(), "related_manager_ref".into())];
        for &(source, leaf, _) in IDENTIFIERS {
            let member = format!("user.{leaf}");
            native.check_reference_binding(
                &format!("reported_proxy_owner_{leaf}"),
                &format!("{USER_POOL}.{member}"),
                "related.user",
                Some(ValueType::String),
            )?;
            linked_members.push((source.into(), member));
        }
        let body = Node::compile(
            Body {
                directory_manager: false,
                source_omissions: Vec::new(),
                geographic: declaration.geographic,
                linked_members,
                advisories: declaration.advisories,
                integers: declaration.integers,
                timestamps: declaration.timestamps,
                fields: declaration.fields,
                children: declaration.children,
                constants: declaration.constants,
                enumerations: declaration.enumerations,
            },
            "ldap_person",
            USER_POOL,
            reference,
            native,
            &mut references,
            None,
        )?;
        if !references.is_empty() {
            return Err(invalid("Proxy LDAP body cannot write external value pools"));
        }
        Ok(Self {
            source: source_presence::Plan::compile_projection(reference, "ldap_person", &[])?,
            body,
        })
    }

    pub fn project(
        &self,
        native: &ValidationPlan,
        source: RawNode<'_>,
        context: &RawDocument<'_>,
        source_pointer: &str,
        relay_pointer: &str,
    ) -> Result<String, Refusal> {
        if source.get("manager").is_some() {
            return Err(Refusal::Representation);
        }
        self.project_root_fields(native, source, context, source_pointer, relay_pointer)
    }

    /// Keep the owner body and its manager occurrences in one validated candidate.
    pub fn project_with_managers(
        &self,
        native: &ValidationPlan,
        user: RawNode<'_>,
        context: &RawDocument<'_>,
        pointers: (&str, &str),
        mut render: impl FnMut(
            RawNode<'_>,
            &RawDocument<'_>,
            (&str, &str, &str),
            &mut Vec<Value>,
        ) -> Result<String, Refusal>,
    ) -> Result<String, Refusal> {
        let (source_pointer, relay_pointer) = pointers;
        let person = user.get("ldap_person").ok_or(Refusal::SourceValue)?;
        let directory_pointer = format!("{source_pointer}/ldap_person");
        let body =
            self.project_root_fields(native, person, context, &directory_pointer, relay_pointer)?;
        if person.get("manager").is_none() {
            return Ok(body);
        }
        let body = RawDocument::parse(body.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        let result = super::proxy_directory_managers::project_for_relay(
            user,
            &body,
            relay_pointer,
            |user, source, target, identifiers| {
                let source = format!("{source_pointer}{source}");
                render(user, &body, (&source, target, relay_pointer), identifiers)
            },
        )?;
        if !native
            .validate_raw(result.as_bytes())
            .map_err(|_| Refusal::Representation)?
            .structure_valid()
        {
            return Err(Refusal::TargetInvalid);
        }
        Ok(result)
    }

    fn project_root_fields(
        &self,
        native: &ValidationPlan,
        source: RawNode<'_>,
        context: &RawDocument<'_>,
        source_pointer: &str,
        relay_pointer: &str,
    ) -> Result<String, Refusal> {
        let root = context.root();
        let relay_index = occurrence_index(relay_pointer, "/related")?;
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
        let owner_index = occurrence_index(owner_pointer, USER_POINTER)?;
        let owner = resolve_pointer(root, owner_pointer).ok_or(Refusal::Association)?;
        if owner.get("context").and_then(RawNode::string) != Some("reported_proxy_owner")
            || owner.get("parent_ref").and_then(RawNode::string) != Some(relay_pointer)
        {
            return Err(Refusal::Association);
        }
        let user = owner.get("user").ok_or(Refusal::Association)?;
        if user.get("binding").and_then(RawNode::string) != Some("observed_identifiers") {
            return Err(Refusal::Association);
        }

        let encoded = self.render_body(source, context, source_pointer, owner_pointer)?;
        let body = RawDocument::parse(encoded.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        let empty = RawDocument::parse(b"{}").map_err(|_| Refusal::Representation)?;
        let directory = body
            .root()
            .get("user")
            .and_then(|value| value.get("directory"))
            .unwrap_or(empty.root());
        let prior = user.get("directory");
        if prior.is_some_and(|value| !value.same_value(directory)) {
            return Err(Refusal::TargetConflict);
        }
        let values = relay
            .get("user")
            .map(|node| texts(node, true))
            .transpose()?
            .unwrap_or_default();
        let mut identifiers =
            bind_identifiers(source, Some(user), relay_pointer, values.len(), |index| {
                values.get(index).copied()
            })?;
        identifiers
            .references
            .retain(|field, _| user.get(field).is_none());
        let refs_json =
            serde_json::to_vec(&identifiers.references).map_err(|_| Refusal::Representation)?;
        let refs = RawDocument::parse(&refs_json).map_err(|_| Refusal::OutputLimit)?;
        let pool_json = (!identifiers.additions.is_empty())
            .then(|| {
                serde_json::to_vec(
                    &values
                        .into_iter()
                        .chain(identifiers.additions)
                        .collect::<Vec<_>>(),
                )
            })
            .transpose()
            .map_err(|_| Refusal::Representation)?;
        let pool = pool_json
            .as_deref()
            .map(RawDocument::parse)
            .transpose()
            .map_err(|_| Refusal::OutputLimit)?;

        let user_field = |leaf| {
            use Segment::{Index, Key};
            [
                Key("event"),
                Key("ecspect"),
                Key("user_source_observation"),
                Index(owner_index),
                Key("user"),
                Key(leaf),
            ]
        };
        let directory_path = user_field("directory");
        let pool_path = [
            Segment::Key("related"),
            Segment::Index(relay_index),
            Segment::Key("user"),
        ];
        let appended = if let (Some(pool), Some(_)) = (&pool, relay.get("user")) {
            let edit = LocatedEdit {
                value: pool.root(),
                target: &pool_path,
            };
            Some(
                edit::render_text_appends_at(root, &[edit])
                    .map_err(|_| Refusal::ContextShape)?
                    .ok_or(Refusal::OutputLimit)?,
            )
        } else {
            None
        };
        let appended = appended
            .as_deref()
            .map(|value| RawDocument::parse(value.as_bytes()))
            .transpose()
            .map_err(|_| Refusal::OutputLimit)?;
        let refs = refs
            .root()
            .members()
            .ok_or(Refusal::Representation)?
            .map(|(key, value)| (user_field(key), value))
            .collect::<Vec<_>>();
        let mut edits = Vec::new();
        if prior.is_none() {
            edits.push(LocatedEdit {
                value: directory,
                target: &directory_path,
            });
        }
        if let (Some(pool), None) = (&pool, &appended) {
            edits.push(LocatedEdit {
                value: pool.root(),
                target: &pool_path,
            });
        }
        edits.extend(refs.iter().map(|(path, value)| LocatedEdit {
            value: *value,
            target: path,
        }));
        let candidate = edit::render_at(appended.as_ref().map_or(root, RawDocument::root), &edits)
            .map_err(|_| Refusal::ContextShape)?
            .ok_or(Refusal::OutputLimit)?;
        if !native
            .validate_raw(candidate.as_bytes())
            .map_err(|_| Refusal::Representation)?
            .structure_valid()
        {
            return Err(Refusal::TargetInvalid);
        }
        Ok(candidate)
    }

    /// Render a manager's LDAP fields before the occurrence tree is published.
    /// Each reference is verified on replay against the specific manager and relay.
    pub fn render_for_manager(
        &self,
        source: RawNode<'_>,
        context: &RawDocument<'_>,
        pointers: (&str, &str),
        relay_pointer: &str,
        mut user: Map<String, Value>,
        identifiers: &mut Vec<Value>,
    ) -> Result<String, Refusal> {
        let prior =
            resolve_pointer(context.root(), pointers.1).and_then(|record| record.get("user"));
        let directory = self.render_body(source, context, pointers.0, pointers.1)?;
        let pending = bind_identifiers(source, prior, relay_pointer, identifiers.len(), |index| {
            identifiers.get(index).and_then(Value::as_str)
        })?;
        user.extend(pending.references);
        let output = merge_manager_directory(&user, &directory)?;
        identifiers.extend(pending.additions.into_iter().map(Value::from));
        Ok(output)
    }

    /// Render directory fields only. The caller handles the reserved owner links.
    pub fn render_body(
        &self,
        source: RawNode<'_>,
        context: &RawDocument<'_>,
        source_pointer: &str,
        owner_pointer: &str,
    ) -> Result<String, Refusal> {
        self.source
            .validate(source)
            .map_err(|_| Refusal::SourceValue)?;
        let mut work = Construction {
            exact_fields: Vec::new(),
            advisories: Vec::new(),
            original: context.root(),
            pools: BTreeMap::new(),
            scalars: BTreeMap::new(),
            urls: urls::Pool::new(context.root()),
            fields: Vec::new(),
            references: Vec::new(),
            budget: BUDGET,
            records: 0,
        };
        let value = self
            .body
            .project(source, None, source_pointer, owner_pointer, &mut work)?;
        geographic::encode_record(&value, owner_pointer, &work.exact_fields)
    }
}

fn occurrence_index(pointer: &str, pool: &str) -> Result<usize, Refusal> {
    let tail = pointer
        .strip_prefix(pool)
        .and_then(|suffix| suffix.strip_prefix('/'))
        .ok_or(Refusal::Association)?;
    let index = tail.parse::<usize>().map_err(|_| Refusal::Association)?;
    if index >= 4096 || tail != index.to_string() {
        return Err(Refusal::Association);
    }
    Ok(index)
}

fn merge_manager_directory(user: &Map<String, Value>, body: &str) -> Result<String, Refusal> {
    let source = serde_json::to_vec(&serde_json::json!({"user": user}))
        .map_err(|_| Refusal::Representation)?;
    let source = RawDocument::parse(&source).map_err(|_| Refusal::OutputLimit)?;
    let body = RawDocument::parse(body.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
    let empty = RawDocument::parse(b"{}").map_err(|_| Refusal::Representation)?;
    let value = body
        .root()
        .get("user")
        .and_then(|user| user.get("directory"))
        .unwrap_or(empty.root());
    let edit = LocatedEdit {
        value,
        target: &[Segment::Key("user"), Segment::Key("directory")],
    };
    edit::render_at(source.root(), &[edit])
        .map_err(|_| Refusal::ContextShape)?
        .ok_or(Refusal::OutputLimit)
}

struct IdentifierEdits<'a> {
    additions: Vec<&'a str>,
    references: Map<String, Value>,
}

fn bind_identifiers<'a, 'pool>(
    source: RawNode<'a>,
    user: Option<RawNode<'_>>,
    relay_pointer: &str,
    count: usize,
    existing: impl Fn(usize) -> Option<&'pool str>,
) -> Result<IdentifierEdits<'a>, Refusal> {
    let mut budget = BUDGET;
    let mut additions = Vec::new();
    let pool = format!("{relay_pointer}/user");
    let mut links = Map::new();
    for &(member, field, array) in IDENTIFIERS {
        let prior = user.and_then(|user| user.get(field));
        let Some(source) = source.get(member) else {
            if prior.is_some() {
                return Err(Refusal::TargetWithoutSource);
            }
            continue;
        };
        let source = texts(source, array)?;
        let mut pointers = Vec::new();
        if let Some(prior) = prior {
            let prior = texts(prior, array)?;
            let mut used = BTreeSet::new();
            if prior.len() != source.len() {
                return Err(Refusal::TargetConflict);
            }
            for (pointer, value) in prior.into_iter().zip(source) {
                let index = occurrence_index(pointer, &pool)?;
                if index >= count || !used.insert(index) {
                    return Err(Refusal::Association);
                }
                if existing(index) != Some(value) {
                    return Err(Refusal::TargetConflict);
                }
                charge(&mut budget, pointer.len().saturating_mul(6) + 32)?;
                pointers.push(Value::from(pointer));
            }
        } else {
            if count
                .saturating_add(source.len())
                .saturating_add(additions.len())
                > 4096
            {
                return Err(Refusal::OutputLimit);
            }
            for value in source {
                charge(&mut budget, value.len().saturating_mul(6) + pool.len() + 64)?;
                pointers.push(Value::String(format!("{pool}/{}", count + additions.len())));
                additions.push(value);
            }
        }
        let reference = if array {
            Value::Array(pointers)
        } else {
            pointers.pop().ok_or(Refusal::Representation)?
        };
        links.insert(field.into(), reference);
    }
    Ok(IdentifierEdits {
        additions,
        references: links,
    })
}

fn texts(node: RawNode<'_>, array: bool) -> Result<Vec<&str>, Refusal> {
    if !array {
        return Ok(vec![node.string().ok_or(Refusal::SourceValue)?]);
    }
    let items = node.items().ok_or(Refusal::SourceValue)?;
    if items.len() > 4096 {
        return Err(Refusal::OutputLimit);
    }
    items
        .map(|value| value.string().ok_or(Refusal::SourceValue))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn allocates_distinct_email_occurrences_and_preserves_a_replay() -> Result<(), Error> {
        let source = RawDocument::parse(br#"{"email_addrs":["same@test","same@test"]}"#)?;
        let projected = bind_identifiers(source.root(), None, "/related/1", 1, |index| {
            ["existing"].get(index).copied()
        })
        .map_err(|reason| invalid(&format!("LDAP reference refused: {reason:?}")))?;
        assert_eq!(projected.additions, ["same@test", "same@test"]);
        assert_eq!(
            projected.references["directory_email_refs"],
            json!(["/related/1/user/1", "/related/1/user/2"])
        );

        let existing = |index| ["existing", "same@test", "same@test"].get(index).copied();
        let user = RawDocument::parse(
            br#"{"directory_email_refs":["/related/1/user/1","/related/1/user/2"]}"#,
        )?;
        let replay = bind_identifiers(source.root(), Some(user.root()), "/related/1", 3, existing)
            .map_err(|reason| invalid(&format!("LDAP reference replay refused: {reason:?}")))?;
        assert!(replay.additions.is_empty());
        assert_eq!(replay.references, projected.references);
        for invalid_user in [
            br#"{"directory_email_refs":["/related/0/user/1","/related/1/user/2"]}"#.as_slice(),
            br#"{"directory_email_refs":["/related/1/user/1","/related/1/user/1"]}"#.as_slice(),
        ] {
            let invalid_user = RawDocument::parse(invalid_user)?;
            assert!(matches!(
                bind_identifiers(
                    source.root(),
                    Some(invalid_user.root()),
                    "/related/1",
                    3,
                    existing
                ),
                Err(Refusal::Association)
            ));
        }
        Ok(())
    }

    #[test]
    fn manager_directory_keeps_exact_coordinate_tokens() -> Result<(), Error> {
        let user = Map::from_iter([("binding".into(), json!("observed_identifiers"))]);
        let body =
            r#"{"user":{"directory":{"location":{"point":[2.36000000000000000001,4.886e1]}}}}"#;
        let output = merge_manager_directory(&user, body)
            .map_err(|why| invalid(&format!("Manager LDAP body refused: {why:?}")))?;
        assert_eq!(
            output,
            r#"{"user":{"binding":"observed_identifiers","directory":{"location":{"point":[2.36000000000000000001,4.886e1]}}}}"#
        );
        Ok(())
    }
}
