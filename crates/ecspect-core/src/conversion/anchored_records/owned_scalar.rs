//! A reported scalar identity can own a native object through an inline reference.
use super::*;
use crate::validation::LinkedRecordValue;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::conversion) struct Rule {
    pub source: String,
    pub target_collection: String,
    scope: (String, String),
    pub(super) identity: String,
    reference: String,
    pub(super) binding: String,
    #[serde(default)]
    select_named_target: bool,
    pub(super) target_backlink: Option<String>,
}

pub(super) struct Prepared {
    pub(super) rule: Rule,
    pub(super) member: String,
}

impl Prepared {
    pub(super) fn compile(
        rule: Rule,
        source: (&str, &Value),
        owner: (&str, &[(&str, Option<&str>)]),
        native: &ValidationPlan,
    ) -> Result<Self, Error> {
        let member = rule
            .member(owner.0)
            .ok_or_else(|| invalid("scalar reference owner differs"))?;
        let attribute = &source.1["objects"][source.0]["attributes"][&rule.source];
        if !name(&rule.source)
            || !path(&rule.identity)
            || !path(&rule.scope.0)
            || !linked::label(&rule.scope.1)
            || !path(&rule.reference)
            || !path(&rule.binding)
            || !path(&rule.target_collection)
            || super::super::record_groups::overlaps(&rule.identity, &rule.scope.0)
            || super::super::record_groups::overlaps(owner.0, &rule.target_collection)
            || !super::super::source_text::scalar(source.1, attribute)
            || !native
                .object_selector(&rule.target_collection)?
                .admits_root_array()
            || !native.linked_record_value(owner.0, member, owner.1, LinkedRecordValue::Text)
        {
            return Err(invalid("scalar attachment source, owner or target differs"));
        }
        if let Some(backlink) = &rule.target_backlink {
            if rule.select_named_target
                || !path(backlink)
                || super::super::record_groups::overlaps(backlink, &rule.identity)
                || super::super::record_groups::overlaps(backlink, &rule.scope.0)
                || !native.linked_record_value(
                    &rule.target_collection,
                    backlink,
                    &[(rule.scope.0.as_str(), Some(rule.scope.1.as_str()))],
                    LinkedRecordValue::Text,
                )
            {
                return Err(invalid("scalar attachment backlink is not native"));
            }
            native.check_inline_record_backlink(
                &rule.binding,
                &rule.reference,
                &rule.target_collection,
                backlink,
                false,
            )?;
        } else if rule.select_named_target {
            native.check_selected_inline_record_target(
                &rule.binding,
                &rule.reference,
                &rule.target_collection,
            )?;
        } else {
            native.check_inline_record_construction(
                &rule.binding,
                &rule.reference,
                &rule.target_collection,
                false,
            )?;
        }
        let selectors = [(rule.scope.0.as_str(), Some(rule.scope.1.as_str()))];
        let bytes = serde_json::to_vec(&rule.scope.1)?;
        let scope = RawDocument::parse(&bytes)?;
        if !native.linked_record_value(
            &rule.target_collection,
            &rule.identity,
            &selectors,
            LinkedRecordValue::Text,
        ) || !native.linked_record_value(
            &rule.target_collection,
            &rule.scope.0,
            &selectors,
            LinkedRecordValue::Constant(scope.root()),
        ) {
            return Err(invalid("scalar attachment identity or scope is not native"));
        }
        let member = member.to_owned();
        Ok(Self { rule, member })
    }

    pub(super) fn existing<'a>(
        &self,
        document: &'a RawDocument<'_>,
        owner: &str,
        uid: Option<&str>,
    ) -> Result<Option<&'a str>, Refusal> {
        let Some(original_owner) = resolve_pointer(document.root(), owner) else {
            return Ok(None);
        };
        let (reference, uid) = match (fields::lookup(original_owner, &self.member)?, uid) {
            (None, None) => return Ok(None),
            (Some(_), None) => return Err(Refusal::TargetWithoutSource),
            (None, Some(_)) if self.rule.target_backlink.is_some() => return Ok(None),
            (None, Some(_)) => return Err(Refusal::Association),
            (Some(reference), Some(uid)) => (reference, uid),
        };
        let pointer = reference.string().ok_or(Refusal::Association)?;
        let pool = format!("/{}/", self.rule.target_collection.replace('.', "/"));
        let index = pointer.strip_prefix(&pool).ok_or(Refusal::Association)?;
        if index.is_empty() || !index.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(Refusal::Association);
        }
        let target = resolve_pointer(document.root(), pointer).ok_or(Refusal::Association)?;
        if fields::lookup(target, &self.rule.identity)?.and_then(|node| node.string()) != Some(uid)
            || fields::lookup(target, &self.rule.scope.0)?.and_then(|node| node.string())
                != Some(self.rule.scope.1.as_str())
        {
            return Err(Refusal::TargetConflict);
        }
        Ok(Some(pointer))
    }

    pub(super) fn encode(
        &self,
        uid: &str,
        owner: &str,
        budget: &mut usize,
    ) -> Result<String, Refusal> {
        let backlink = self.rule.target_backlink.as_deref();
        if let Some(path) = backlink {
            charge(
                budget,
                owner.len().saturating_mul(6).saturating_add(path.len()),
            )?;
        }
        let owner_json = backlink
            .map(|_| serde_json::to_vec(owner))
            .transpose()
            .map_err(|_| Refusal::Representation)?;
        let owner = owner_json
            .as_deref()
            .map(RawDocument::parse)
            .transpose()
            .map_err(|_| Refusal::OutputLimit)?;
        let backlink_path =
            backlink.map(|path| path.split('.').map(Segment::Key).collect::<Vec<_>>());
        charge(
            budget,
            uid.len().saturating_mul(6) + self.rule.identity.len() + self.rule.scope.0.len() + 256,
        )?;
        let identity = serde_json::to_vec(uid).map_err(|_| Refusal::Representation)?;
        let scope = serde_json::to_vec(&self.rule.scope.1).map_err(|_| Refusal::Representation)?;
        let identity = RawDocument::parse(&identity).map_err(|_| Refusal::OutputLimit)?;
        let scope = RawDocument::parse(&scope).map_err(|_| Refusal::OutputLimit)?;
        let empty = RawDocument::parse(b"{}").map_err(|_| Refusal::Representation)?;
        let identity_path = self
            .rule
            .identity
            .split('.')
            .map(Segment::Key)
            .collect::<Vec<_>>();
        let scope_path = self
            .rule
            .scope
            .0
            .split('.')
            .map(Segment::Key)
            .collect::<Vec<_>>();
        let mut edits = Vec::from([
            LocatedEdit {
                value: identity.root(),
                target: &identity_path,
            },
            LocatedEdit {
                value: scope.root(),
                target: &scope_path,
            },
        ]);
        if let (Some(document), Some(path)) = (&owner, &backlink_path) {
            edits.push(LocatedEdit {
                value: document.root(),
                target: path,
            });
        }
        edit::render_at(empty.root(), &edits)
            .map_err(|_| Refusal::Representation)?
            .ok_or(Refusal::OutputLimit)
    }
}

impl Rule {
    pub(in crate::conversion) fn member<'a>(&'a self, owner: &str) -> Option<&'a str> {
        self.reference.strip_prefix(owner)?.strip_prefix('.')
    }
}
