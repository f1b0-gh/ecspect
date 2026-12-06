//! Decode the one shared Nickel configuration for all reported Proxy routes.
use super::super::{Error, FreshRecordGroup, RawFingerprintRule, Rule, invalid};
use serde::Deserialize;
use serde_json::Value;

const OPERATION: &str = "reported_network_proxy";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Declaration {
    fingerprint: Rule,
    attachments: Value,
    groups: Value,
    credentials: Credentials,
    organizations: Value,
    directory: Value,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Credentials {
    pub(super) uid: Value,
    pub(super) programmatic: Value,
}

pub(super) struct Configuration {
    pub(super) fingerprint: Box<RawFingerprintRule>,
    pub(super) attachments: Value,
    pub(super) groups: Value,
    pub(super) credentials: Credentials,
    pub(super) organizations: Value,
    pub(super) directory: Value,
}

impl Configuration {
    pub(super) fn from_group(group: &FreshRecordGroup) -> Result<Option<Self>, Error> {
        let Some(value) = group.records.get(OPERATION) else {
            return Ok(None);
        };
        if group.id != OPERATION
            || group
                .records
                .as_object()
                .is_none_or(|fields| fields.len() != 1)
        {
            return Err(invalid(
                "reported Proxy requires its own fresh-record group",
            ));
        }
        let declaration: Declaration = serde_json::from_value(value.clone())?;
        let Rule::RawDataFingerprint(fingerprint) = declaration.fingerprint else {
            return Err(invalid("reported Proxy requires a raw fingerprint rule"));
        };
        if ![
            &declaration.attachments,
            &declaration.groups,
            &declaration.credentials.uid,
            &declaration.credentials.programmatic,
            &declaration.directory,
        ]
        .into_iter()
        .all(Value::is_object)
            || declaration
                .organizations
                .as_array()
                .is_none_or(|rows| rows.len() != 2)
        {
            return Err(invalid(
                "reported Proxy component configuration has the wrong shape",
            ));
        }
        Ok(Some(Self {
            fingerprint,
            attachments: declaration.attachments,
            groups: declaration.groups,
            credentials: declaration.credentials,
            organizations: declaration.organizations,
            directory: declaration.directory,
        }))
    }
}
