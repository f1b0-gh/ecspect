//! Project groups and credentials for the exact manager occurrence in a Proxy relay.
use super::{
    AnchoredLinkedRecord, Error, RawDocument, RawNode, RecordPair, Refusal, ValidationPlan,
    invalid, owned_attachments, owned_scalar, proxy_directory_managers,
};
use serde_json::Value;

const USERS: &str = "event.ecspect.user_source_observation";
const USER_POINTER: &str = "/event/ecspect/user_source_observation";

pub struct ProxyManagerAttachments {
    plan: owned_attachments::Plan,
}

impl ProxyManagerAttachments {
    pub fn compile(
        groups: Value,
        credential_uid: Value,
        programmatic_credentials: Value,
        reference: &Value,
        class: &str,
        native: &ValidationPlan,
    ) -> Result<Self, Error> {
        let objects = &reference["objects"];
        for (binding, target) in [
            (
                &reference["classes"][class]["attributes"]["proxy"],
                "network_proxy",
            ),
            (&objects["network_proxy"]["attributes"]["owner"], "user"),
            (&objects["user"]["attributes"]["ldap_person"], "ldap_person"),
            (&objects["ldap_person"]["attributes"]["manager"], "user"),
        ] {
            if binding["type"] != "object_t"
                || binding["object_type"] != target
                || !matches!(binding.get("is_array"), None | Some(Value::Bool(false)))
            {
                return Err(invalid("Expected the pinned scalar Proxy manager route"));
            }
        }
        let records = [groups, programmatic_credentials]
            .into_iter()
            .map(serde_json::from_value::<AnchoredLinkedRecord>)
            .collect::<Result<Vec<_>, _>>()?;
        let scalar = serde_json::from_value::<owned_scalar::Rule>(credential_uid)?;
        let plan = owned_attachments::Plan::compile(
            records,
            vec![scalar],
            ("user", "proxy.owner.ldap_person.manager", class),
            (USERS, &[("context", Some("proxy_related_manager"))]),
            reference,
            native,
        )?;
        Ok(Self { plan })
    }

    pub fn project(
        &self,
        native: &ValidationPlan,
        raw_user: RawNode<'_>,
        context: &RawDocument<'_>,
        pointers: (&str, &str),
    ) -> Result<String, Refusal> {
        let owners = proxy_directory_managers::attachment_owners(raw_user, context, pointers.1)?;
        let base = context
            .write_compact()
            .map_err(|_| Refusal::Representation)?;
        if owners.len() == 1 {
            return Ok(base);
        }
        let mut transaction = self.plan.transaction(native, context, None, true)?;
        let mut fields = Vec::<RecordPair>::new();
        let mut budget = super::BUDGET;
        for owner in owners.iter().skip(1) {
            let source = format!("{}{}", pointers.0, owner.source_pointer);
            let target = format!("{USER_POINTER}/{}", owner.index);
            transaction.project(
                owner.source,
                (&source, &target),
                false,
                &mut fields,
                &mut budget,
            )?;
        }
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
