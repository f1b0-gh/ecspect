//! Attach records to the already projected relay User.
use super::{
    AnchoredLinkedRecord, Refusal,
    anchored_records::{owned_attachments, owned_scalar},
};
use crate::{
    Error,
    raw_document::{Limits, RawDocument, RawNode},
    validation::{ValidationPlan, resolve_pointer},
};
use serde_json::Value;

pub struct ReportedOwnerGroups {
    plan: owned_attachments::Plan,
    owns_credentials: bool,
}

impl ReportedOwnerGroups {
    pub fn compile(
        declaration: Value,
        reference: &Value,
        class: &str,
        native: &ValidationPlan,
    ) -> Result<Self, Error> {
        Self::compile_attachments(
            vec![serde_json::from_value(declaration)?],
            Vec::new(),
            reference,
            class,
            native,
        )
    }

    pub fn compile_with_credentials(
        groups: Value,
        uid_only: Value,
        detailed: Value,
        reference: &Value,
        class: &str,
        native: &ValidationPlan,
    ) -> Result<Self, Error> {
        Self::compile_attachments(
            vec![
                serde_json::from_value(groups)?,
                serde_json::from_value(detailed)?,
            ],
            vec![serde_json::from_value(uid_only)?],
            reference,
            class,
            native,
        )
    }

    fn compile_attachments(
        records: Vec<AnchoredLinkedRecord>,
        scalars: Vec<owned_scalar::Rule>,
        reference: &Value,
        class: &str,
        native: &ValidationPlan,
    ) -> Result<Self, Error> {
        let proxy = &reference["classes"][class]["attributes"]["proxy"];
        let user = &reference["objects"]["network_proxy"]["attributes"]["owner"];
        for (binding, owner) in [(proxy, "network_proxy"), (user, "user")] {
            if binding["type"] != "object_t"
                || binding["object_type"] != owner
                || !matches!(binding.get("is_array"), None | Some(Value::Bool(false)))
            {
                return Err(Error::Invalid(
                    "Expected the pinned scalar Proxy User route".into(),
                ));
            }
        }
        let owns_credentials = !scalars.is_empty();
        let plan = owned_attachments::Plan::compile(
            records,
            scalars,
            ("user", "proxy.owner", class),
            (
                "event.ecspect.user_source_observation",
                &[("context", Some("reported_proxy_owner"))],
            ),
            reference,
            native,
        )?;
        Ok(Self {
            plan,
            owns_credentials,
        })
    }

    pub fn owns_credentials(&self) -> bool {
        self.owns_credentials
    }

    pub fn project<'doc>(
        &self,
        native: &ValidationPlan,
        context: &'doc RawDocument<'doc>,
        occurrences: impl IntoIterator<Item = (RawNode<'doc>, &'doc str, &'doc str)>,
    ) -> Result<String, Refusal> {
        let original = context.root();
        let mut transaction = self.plan.transaction(native, context, None, true)?;
        let mut fields = Vec::new();
        let mut remaining = Limits::default().max_bytes;
        for (relay, source_pointer, related_pointer) in occurrences {
            let Some(user) = relay.get("owner") else {
                continue;
            };
            let metadata = resolve_pointer(original, related_pointer)
                .and_then(|row| row.get("ecspect"))
                .and_then(|extensions| extensions.get("proxy"))
                .ok_or(Refusal::Association)?;
            if metadata.get("context").and_then(RawNode::string) != Some("proxy_address") {
                return Err(Refusal::Association);
            }
            let pointer = metadata
                .get("owner_user_ref")
                .and_then(RawNode::string)
                .ok_or(Refusal::Association)?;
            let target = resolve_pointer(original, pointer).ok_or(Refusal::Association)?;
            if target.get("context").and_then(RawNode::string) != Some("reported_proxy_owner")
                || target.get("parent_ref").and_then(RawNode::string) != Some(related_pointer)
            {
                return Err(Refusal::Association);
            }
            transaction.project(
                user,
                (&format!("{source_pointer}/owner"), pointer),
                false,
                &mut fields,
                &mut remaining,
            )?;
        }
        let base = context
            .write_compact()
            .map_err(|_| Refusal::Representation)?;
        let (candidate, _) = transaction.publish(native, base)?;
        if !native
            .validate_raw(candidate.as_bytes())
            .map_err(|_| Refusal::Representation)?
            .structure_valid()
        {
            return Err(Refusal::TargetInvalid);
        }
        Ok(candidate)
    }
}
