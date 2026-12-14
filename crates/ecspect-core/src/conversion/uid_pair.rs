//! Preserve a reported UID and its signed numeric companion without coercion.
use super::{Error, Refusal, SingletonUidPairRule, SourceObjectSelector, invalid};
use crate::{
    packages::retirement::observe,
    raw_document::{Kind, RawNode},
    validation::{LinkedRecordValue, ValidationPlan},
};
use serde_json::Value;

fn scalar(attr: &Value, kind: &str) -> bool {
    attr["type"] == kind
        && matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
        && attr.get("enum").is_none()
        && matches!(
            attr["requirement"].as_str(),
            Some("required" | "recommended" | "optional")
        )
}

pub(super) fn pair_attributes(attrs: &Value) -> bool {
    scalar(&attrs["uid"], "string_t") && scalar(&attrs["uid_numeric"], "long_t")
}

pub(super) fn anchored_pair_attributes(reference: &Value, attrs: &Value) -> bool {
    super::source_text::scalar(reference, &attrs["uid"]) && scalar(&attrs["uid_numeric"], "long_t")
}

/// Shared exact UID-pair domain and companion checks, without projection.
pub(super) fn checked_values(
    owner: RawNode<'_>,
    uid_required: bool,
    numeric_required: bool,
) -> Result<[Option<RawNode<'_>>; 2], Refusal> {
    let uid = owner.get("uid");
    let numeric = owner.get("uid_numeric");
    if uid.is_some_and(|v| v.string().is_none())
        || numeric.is_some_and(|v| v.number().and_then(|n| n.as_i64()).is_none())
        || (uid.is_none() && (uid_required || numeric.is_some()))
        || (numeric.is_none() && numeric_required)
    {
        return Err(Refusal::SourceValue);
    }
    Ok([uid, numeric])
}

pub(super) fn check_source<'a>(
    r: &SingletonUidPairRule,
    reference: &'a Value,
    class: &str,
) -> Result<&'a Value, Error> {
    check_source_mode(r, reference, class, true)
}
pub(super) fn check_source_mode<'a>(
    r: &SingletonUidPairRule,
    reference: &'a Value,
    class: &str,
    singleton: bool,
) -> Result<&'a Value, Error> {
    let selector = SourceObjectSelector::from_reference(
        reference,
        class,
        &r.object_path().collect::<Vec<_>>(),
    )?;
    let attrs = &reference["objects"][&r.source_object]["attributes"];
    if (singleton && !selector.is_singleton())
        || selector.object_type() != r.source_object
        || !pair_attributes(attrs)
    {
        return Err(invalid(
            "UID pair requires scalar source owners and the declared string uid / long uid_numeric pair",
        ));
    }
    Ok(attrs)
}

pub(super) fn check_target(r: &SingletonUidPairRule, plan: &ValidationPlan) -> Result<(), Error> {
    let (owner, _) = r
        .target_path
        .rsplit_once('.')
        .ok_or_else(|| invalid("UID pair target owner missing"))?;
    let (numeric_owner, _) = r
        .target_numeric_path
        .rsplit_once('.')
        .ok_or_else(|| invalid("numeric UID target owner missing"))?;
    let admitted = if r.raw_carrier().is_some() {
        // The two complete paths are declared; the shared record may admit a
        // text array at the UID leaf. This operation emits scalar text and the
        // projection refuses an existing value of a different shape.
        plan.linked_record_value("", &r.target_path, &[], LinkedRecordValue::Text)
            && plan.linked_record_value("", &r.target_numeric_path, &[], LinkedRecordValue::RawLong)
    } else {
        owner == numeric_owner
            && plan.object_selector(owner)?.is_singleton()
            && plan.singleton_scalar(&r.target_path, true)
            && plan.singleton_scalar(&r.target_numeric_path, false)
    };
    if !admitted {
        return Err(invalid(
            "UID pair requires two scalar typed leaves under the same unconditional scalar owner",
        ));
    }
    Ok(())
}

pub(super) struct Prepared {
    path: Vec<(String, bool, bool)>,
    source_identities: Vec<(usize, String)>,
    uid_required: bool,
    numeric_required: bool,
    presence: super::source_presence::Plan,
    target_owner: Vec<String>,
    target_uid: String,
    target_numeric: Option<String>,
}
impl Prepared {
    pub(super) fn compile(
        r: &SingletonUidPairRule,
        reference: &Value,
        class: &str,
    ) -> Result<Self, Error> {
        Self::compile_mode(r, reference, class, true)
    }
    pub(super) fn compile_object(
        r: &super::ObjectUidPairRule,
        reference: &Value,
        class: &str,
    ) -> Result<Self, Error> {
        if r.reference_witnesses.len() > 32 {
            return Err(invalid("bounded UID reference witnesses required"));
        }
        let mut prepared = Self::compile_mode(&r.scalar_spec(), reference, class, false)?;
        for witness in &r.reference_witnesses {
            let depth = prepared
                .path
                .len()
                .checked_sub(witness.source_depth)
                .filter(|depth| *depth > 0)
                .ok_or_else(|| invalid("UID reference witness ancestor missing"))?;
            prepared
                .source_identities
                .push((depth, witness.source_field.clone()));
        }
        Ok(prepared)
    }
    fn compile_mode(
        r: &SingletonUidPairRule,
        reference: &Value,
        class: &str,
        singleton: bool,
    ) -> Result<Self, Error> {
        let attrs = check_source_mode(r, reference, class, singleton)?;
        let presence = super::source_presence::Plan::compile(
            &reference["objects"],
            &r.source_object,
            &["uid", "uid_numeric"],
        )?;
        let mut path = Vec::new();
        let mut parent_attrs = &reference["classes"][class]["attributes"];
        for key in r.object_path() {
            let attr = &parent_attrs[key];
            if !matches!(
                attr["requirement"].as_str(),
                Some("required" | "recommended" | "optional")
            ) {
                return Err(invalid(
                    "UID owner path requires an explicit presence policy",
                ));
            }
            path.push((
                key.to_owned(),
                attr["requirement"] == "required",
                attr["is_array"] == true,
            ));
            let name = attr["object_type"]
                .as_str()
                .ok_or_else(|| invalid("missing UID source owner"))?;
            parent_attrs = &reference["objects"][name]["attributes"];
        }
        let (owner, leaf) = r
            .target_path
            .rsplit_once('.')
            .ok_or_else(|| invalid("UID target owner missing"))?;
        let (numeric_owner, numeric) = r
            .target_numeric_path
            .rsplit_once('.')
            .ok_or_else(|| invalid("numeric UID owner missing"))?;
        Ok(Self {
            path,
            source_identities: Vec::new(),
            uid_required: attrs["uid"]["requirement"] == "required",
            numeric_required: attrs["uid_numeric"]["requirement"] == "required",
            presence,
            target_owner: owner.split('.').map(str::to_owned).collect(),
            target_uid: leaf.into(),
            target_numeric: (owner == numeric_owner).then(|| numeric.into()),
        })
    }
    fn owner<'a>(&self, mut root: RawNode<'a>) -> Result<Option<RawNode<'a>>, Refusal> {
        for (key, required, array) in &self.path {
            if *array {
                return Err(Refusal::SourceValue);
            }
            if root.kind() != Kind::Object {
                return Err(Refusal::SourceValue);
            }
            let Some(child) = root.get(key) else {
                return if *required {
                    Err(Refusal::SourceValue)
                } else {
                    Ok(None)
                };
            };
            if child.kind() != Kind::Object {
                return Err(Refusal::SourceValue);
            }
            root = child;
        }
        Ok(Some(root))
    }
    pub(super) fn values<'a>(
        &self,
        root: RawNode<'a>,
    ) -> Result<[Option<RawNode<'a>>; 2], Refusal> {
        let Some(owner) = self.owner(root)? else {
            return Ok([None, None]);
        };
        self.values_at(owner)
    }
    pub(super) fn values_at<'a>(
        &self,
        owner: RawNode<'a>,
    ) -> Result<[Option<RawNode<'a>>; 2], Refusal> {
        self.presence
            .validate(owner)
            .map_err(|_| Refusal::SourceValue)?;
        checked_values(owner, self.uid_required, self.numeric_required)
    }
    pub(super) fn check_owner(
        &self,
        source: RawNode<'_>,
        base: RawNode<'_>,
    ) -> Result<(), Refusal> {
        let [uid, numeric] = self.values(source)?;
        if uid.is_none() && numeric.is_none() {
            return Ok(());
        }
        let path = self
            .target_owner
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>();
        let Some(owner) = observe(base, &path).node else {
            return Ok(());
        };
        self.check_owner_at(uid, numeric, owner)
    }
    pub(super) fn check_occurrence(
        &self,
        source: RawNode<'_>,
        target: RawNode<'_>,
    ) -> Result<(), Refusal> {
        let [uid, numeric] = self.values_at(source)?;
        self.check_owner_at(uid, numeric, target)
    }
    fn check_owner_at(
        &self,
        uid: Option<RawNode<'_>>,
        numeric: Option<RawNode<'_>>,
        owner: RawNode<'_>,
    ) -> Result<(), Refusal> {
        if uid.is_none() && numeric.is_none() {
            return Ok(());
        }
        let members = owner.members().ok_or(Refusal::Representation)?;
        if members.into_iter().all(|(name, _)| {
            name == self.target_uid || Some(name) == self.target_numeric.as_deref()
        }) {
            return Ok(());
        }
        let left = uid
            .and_then(|n| n.string())
            .filter(|v| !v.trim().is_empty())
            .ok_or(Refusal::ContextRequirement)?;
        let right = owner
            .get(&self.target_uid)
            .and_then(|n| n.string())
            .filter(|v| !v.trim().is_empty())
            .ok_or(Refusal::ContextRequirement)?;
        if left != right {
            return Err(Refusal::TargetConflict);
        }
        Ok(())
    }
    pub(super) fn validate_occurrences(&self, root: RawNode<'_>) -> Result<(), Refusal> {
        self.walk(root, 0, &mut 0)
    }
    fn walk(&self, node: RawNode<'_>, depth: usize, visited: &mut usize) -> Result<(), Refusal> {
        *visited += 1;
        if *visited > crate::raw_document::Limits::default().max_nodes
            || node.kind() != Kind::Object
        {
            return Err(Refusal::SourceValue);
        }
        // A present reference owner still needs its identity when its optional
        // descendants are absent or empty. Validate before traversing that edge.
        for (_, field) in self
            .source_identities
            .iter()
            .filter(|(owner, _)| *owner == depth)
        {
            if node
                .get(field)
                .and_then(|value| value.string())
                .filter(|text| !text.is_empty())
                .is_none()
            {
                return Err(Refusal::SourceValue);
            }
        }
        let Some((key, required, array)) = self.path.get(depth) else {
            return self.values_at(node).map(|_| ());
        };
        let Some(child) = node.get(key) else {
            return if *required {
                Err(Refusal::SourceValue)
            } else {
                Ok(())
            };
        };
        if *array {
            for item in child.items().ok_or(Refusal::SourceValue)? {
                self.walk(item, depth + 1, visited)?;
            }
            Ok(())
        } else {
            self.walk(child, depth + 1, visited)
        }
    }
}

#[cfg(test)]
mod anchored_pair_tests {
    use super::*;

    #[test]
    fn uid_pair_uses_the_pinned_scalar_text_alias() {
        use serde_json::json;

        let mut reference = json!({"dictionary":{"types":{"attributes":{
            "resource_uid_t":{"type":"string_t"}
        }}}});
        let attrs = json!({
            "uid":{"type":"resource_uid_t","requirement":"recommended"},
            "uid_numeric":{"type":"long_t","requirement":"optional"}
        });
        assert!(anchored_pair_attributes(&reference, &attrs));
        assert!(!pair_attributes(&attrs));
        let mut array = attrs.clone();
        array["uid"]["is_array"] = json!(true);
        assert!(!anchored_pair_attributes(&reference, &array));
        reference["dictionary"]["types"]["attributes"]["resource_uid_t"]["type"] = json!("long_t");
        assert!(!anchored_pair_attributes(&reference, &attrs));
    }
}
