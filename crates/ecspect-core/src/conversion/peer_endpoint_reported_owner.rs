//! Typed reported owner facts, scoped to the endpoint that supplied them.
use super::super::{record_groups::timestamps, source_presence};
use super::{Error, RawNode, Refusal, ValidationPlan, Value, invalid, reported_details};
use crate::validation::LinkedRecordValue;

const POSITIONS: &[(&str, &str)] = &[
    ("owner", "owner"),
    ("owner.account", "owner.account"),
    ("owner.account.is_disabled", "owner.account.is_disabled"),
    ("owner.account.is_locked", "owner.account.is_locked"),
    (
        "owner.account.is_on_premises_sync_enabled",
        "owner.account.is_on_premises_sync_enabled",
    ),
    ("owner.account.labels", "owner.account.labels"),
    ("owner.account.name", "owner.account.name"),
    ("owner.account.tags", "owner.account.tags"),
    ("owner.account.tags[].name", "owner.account.tags.name"),
    ("owner.account.tags[].value", "owner.account.tags.value"),
    ("owner.account.tags[].values", "owner.account.tags.values"),
    ("owner.account.type", "owner.account.type"),
    ("owner.account.type_id", "owner.account.type_id"),
    ("owner.account.uid", "owner.account.uid"),
    ("owner.account.uid_numeric", "owner.account.uid_numeric"),
    ("owner.credential_uid", "owner.credential_uid"),
    ("owner.display_name", "owner.display_name"),
    ("owner.domain", "owner.domain"),
    ("owner.email_addr", "owner.email_addr"),
    ("owner.forward_addr", "owner.forward_addr"),
    ("owner.full_name", "owner.full_name"),
    ("owner.groups", "owner.groups"),
    ("owner.groups[].desc", "owner.groups.desc"),
    ("owner.groups[].domain", "owner.groups.domain"),
    ("owner.groups[].name", "owner.groups.name"),
    ("owner.groups[].privileges", "owner.groups.privileges"),
    ("owner.groups[].type", "owner.groups.type"),
    ("owner.groups[].uid", "owner.groups.uid"),
    ("owner.groups[].uid_alt", "owner.groups.uid_alt"),
    ("owner.groups[].uid_numeric", "owner.groups.uid_numeric"),
    ("owner.has_mfa", "owner.has_mfa"),
    ("owner.name", "owner.name"),
    ("owner.org", "owner.org"),
    ("owner.org.name", "owner.org.name"),
    ("owner.org.ou_name", "owner.org.ou_name"),
    ("owner.org.ou_uid", "owner.org.ou_uid"),
    ("owner.org.uid", "owner.org.uid"),
    ("owner.org.uid_numeric", "owner.org.uid_numeric"),
    ("owner.phone_number", "owner.phone_number"),
    (
        "owner.programmatic_credentials",
        "owner.programmatic_credentials",
    ),
    (
        "owner.programmatic_credentials[].last_used_time",
        "owner.programmatic_credentials.last_used_time",
    ),
    (
        "owner.programmatic_credentials[].last_used_time_dt",
        "owner.programmatic_credentials.last_used_time_dt",
    ),
    (
        "owner.programmatic_credentials[].type",
        "owner.programmatic_credentials.type",
    ),
    (
        "owner.programmatic_credentials[].uid",
        "owner.programmatic_credentials.uid",
    ),
    ("owner.risk_level", "owner.risk_level"),
    ("owner.risk_level_id", "owner.risk_level_id"),
    ("owner.risk_score", "owner.risk_score"),
    ("owner.risk_score", "owner.risk_score_decimal"),
    ("owner.type", "owner.type"),
    ("owner.type_id", "owner.type_id"),
    ("owner.uid", "owner.uid"),
    ("owner.uid_alt", "owner.uid_alt"),
    ("owner.uid_numeric", "owner.uid_numeric"),
];
const DECIMAL: LinkedRecordValue<'static> = LinkedRecordValue::IntegerDecimal {
    max_bytes: reported_details::MAX_DECIMAL_BYTES,
};
const KEY_VALUE_OBJECT: &[(&str, LinkedRecordValue<'static>)] = &[
    ("name", LinkedRecordValue::Text),
    ("value", LinkedRecordValue::Text),
    ("values", LinkedRecordValue::TextArray),
];
const GROUP: &[(&str, LinkedRecordValue<'static>)] = &[
    ("desc", LinkedRecordValue::Text),
    ("domain", LinkedRecordValue::Text),
    ("name", LinkedRecordValue::Text),
    ("privileges", LinkedRecordValue::TextArray),
    ("type", LinkedRecordValue::Text),
    ("uid", LinkedRecordValue::Text),
    ("uid_alt", LinkedRecordValue::Text),
    ("uid_numeric", LinkedRecordValue::Integer),
];
const PROGRAMMATIC_CREDENTIAL: &[(&str, LinkedRecordValue<'static>)] = &[
    ("last_used_time", LinkedRecordValue::Integer),
    ("last_used_time_dt", LinkedRecordValue::Text),
    ("type", LinkedRecordValue::Text),
    ("uid", LinkedRecordValue::Text),
];
const DOMAINS: &[(&str, LinkedRecordValue<'static>)] = &[
    ("owner.account.is_disabled", LinkedRecordValue::Boolean),
    ("owner.account.is_locked", LinkedRecordValue::Boolean),
    (
        "owner.account.is_on_premises_sync_enabled",
        LinkedRecordValue::Boolean,
    ),
    ("owner.account.labels", LinkedRecordValue::TextArray),
    ("owner.account.name", LinkedRecordValue::Text),
    ("owner.account.type", LinkedRecordValue::Text),
    ("owner.account.type_id", LinkedRecordValue::Integer),
    ("owner.account.uid", LinkedRecordValue::Text),
    ("owner.account.uid_numeric", LinkedRecordValue::Integer),
    ("owner.credential_uid", LinkedRecordValue::Text),
    ("owner.display_name", LinkedRecordValue::Text),
    ("owner.domain", LinkedRecordValue::Text),
    ("owner.email_addr", LinkedRecordValue::Text),
    ("owner.forward_addr", LinkedRecordValue::Text),
    ("owner.full_name", LinkedRecordValue::Text),
    ("owner.has_mfa", LinkedRecordValue::Boolean),
    ("owner.name", LinkedRecordValue::Text),
    ("owner.org.name", LinkedRecordValue::Text),
    ("owner.org.ou_name", LinkedRecordValue::Text),
    ("owner.org.ou_uid", LinkedRecordValue::Text),
    ("owner.org.uid", LinkedRecordValue::Text),
    ("owner.org.uid_numeric", LinkedRecordValue::Integer),
    ("owner.phone_number", LinkedRecordValue::Text),
    ("owner.risk_level", LinkedRecordValue::Text),
    ("owner.risk_level_id", LinkedRecordValue::Integer),
    ("owner.risk_score", LinkedRecordValue::Integer),
    ("owner.risk_score_decimal", DECIMAL),
    ("owner.type", LinkedRecordValue::Text),
    ("owner.type_id", LinkedRecordValue::Integer),
    ("owner.uid", LinkedRecordValue::Text),
    ("owner.uid_alt", LinkedRecordValue::Text),
    ("owner.uid_numeric", LinkedRecordValue::Integer),
    (
        "owner.account.tags",
        LinkedRecordValue::ObjectArray(KEY_VALUE_OBJECT),
    ),
    ("owner.groups", LinkedRecordValue::ObjectArray(GROUP)),
    (
        "owner.programmatic_credentials",
        LinkedRecordValue::ObjectArray(PROGRAMMATIC_CREDENTIAL),
    ),
];
const CREDENTIAL_TIME: [&str; 2] = ["last_used_time", "last_used_time_dt"];

pub(super) fn placements() -> impl Iterator<Item = (&'static str, &'static str)> {
    POSITIONS.iter().copied()
}

pub(super) struct Plan {
    source: source_presence::Plan,
    credential_time: timestamps::Prepared,
}

impl Plan {
    pub(super) fn compile(reference: &Value) -> Result<Self, Error> {
        let attr = &reference["objects"]["network_endpoint"]["attributes"]["owner"];
        if attr["object_type"] != "user"
            || attr["type"] != "object_t"
            || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
        {
            return Err(invalid("reported peer owner source authority differs"));
        }
        let source = source_presence::Plan::compile_projection(
            reference,
            "user",
            &[
                ("user", "uid_numeric", "uid"),
                ("account", "uid_numeric", "uid"),
                ("group", "uid_numeric", "uid"),
                ("organization", "uid_numeric", "uid"),
            ],
        )?;
        let credential_time = timestamps::Prepared::compile_sources(
            CREDENTIAL_TIME,
            reference,
            "programmatic_credential",
        )?;
        Ok(Self {
            source,
            credential_time,
        })
    }

    pub(super) fn validate(&self, source: RawNode<'_>) -> Result<(), Refusal> {
        self.source
            .validate(source)
            .map_err(|_| Refusal::SourceValue)
    }

    pub(super) fn collect_admitted(
        &self,
        source: RawNode<'_>,
        output: &mut reported_details::Report,
    ) -> Result<(), Refusal> {
        if let Some(credentials) = source
            .get("programmatic_credentials")
            .and_then(RawNode::items)
        {
            for credential in credentials {
                self.credential_time.supplied(CREDENTIAL_TIME, credential)?;
            }
        }
        let value = reported_details::typed_object(
            source,
            "owner",
            &mut output.nested_pairs,
            &["ldap_person"],
        )?;
        output.values.insert("owner".into(), value);
        Ok(())
    }
}

pub(super) fn validate_native(
    native: &ValidationPlan,
    selectors: &[(&str, Option<&str>)],
) -> Result<(), Error> {
    if DOMAINS.iter().any(|(path, domain)| {
        !native.linked_record_value(
            super::POOL,
            &format!("{}.{path}", reported_details::OWNER),
            selectors,
            *domain,
        )
    }) {
        return Err(invalid("reported peer owner needs typed native authority"));
    }
    Ok(())
}
