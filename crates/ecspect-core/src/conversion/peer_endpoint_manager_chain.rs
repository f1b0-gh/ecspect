//! The closest reported LDAP manager comes first, independently for each peer.
use super::{Error, RawNode, Refusal, ValidationPlan, invalid, reported_details};
use crate::validation::LinkedRecordValue;

const POSITIONS: &[(&str, &str)] = &[
    ("owner.ldap_person.manager", "owner_manager_chain"),
    ("owner.ldap_person.manager", "owner_manager_chain.owner"),
    (
        "owner.ldap_person.manager.account",
        "owner_manager_chain.owner.account",
    ),
    (
        "owner.ldap_person.manager.account.is_disabled",
        "owner_manager_chain.owner.account.is_disabled",
    ),
    (
        "owner.ldap_person.manager.account.is_locked",
        "owner_manager_chain.owner.account.is_locked",
    ),
    (
        "owner.ldap_person.manager.account.is_on_premises_sync_enabled",
        "owner_manager_chain.owner.account.is_on_premises_sync_enabled",
    ),
    (
        "owner.ldap_person.manager.account.labels",
        "owner_manager_chain.owner.account.labels",
    ),
    (
        "owner.ldap_person.manager.account.name",
        "owner_manager_chain.owner.account.name",
    ),
    (
        "owner.ldap_person.manager.account.tags",
        "owner_manager_chain.owner.account.tags",
    ),
    (
        "owner.ldap_person.manager.account.tags[].name",
        "owner_manager_chain.owner.account.tags.name",
    ),
    (
        "owner.ldap_person.manager.account.tags[].value",
        "owner_manager_chain.owner.account.tags.value",
    ),
    (
        "owner.ldap_person.manager.account.tags[].values",
        "owner_manager_chain.owner.account.tags.values",
    ),
    (
        "owner.ldap_person.manager.account.type",
        "owner_manager_chain.owner.account.type",
    ),
    (
        "owner.ldap_person.manager.account.type_id",
        "owner_manager_chain.owner.account.type_id",
    ),
    (
        "owner.ldap_person.manager.account.uid",
        "owner_manager_chain.owner.account.uid",
    ),
    (
        "owner.ldap_person.manager.account.uid_numeric",
        "owner_manager_chain.owner.account.uid_numeric",
    ),
    (
        "owner.ldap_person.manager.credential_uid",
        "owner_manager_chain.owner.credential_uid",
    ),
    (
        "owner.ldap_person.manager.display_name",
        "owner_manager_chain.owner.display_name",
    ),
    (
        "owner.ldap_person.manager.domain",
        "owner_manager_chain.owner.domain",
    ),
    (
        "owner.ldap_person.manager.email_addr",
        "owner_manager_chain.owner.email_addr",
    ),
    (
        "owner.ldap_person.manager.forward_addr",
        "owner_manager_chain.owner.forward_addr",
    ),
    (
        "owner.ldap_person.manager.full_name",
        "owner_manager_chain.owner.full_name",
    ),
    (
        "owner.ldap_person.manager.groups",
        "owner_manager_chain.owner.groups",
    ),
    (
        "owner.ldap_person.manager.groups[].desc",
        "owner_manager_chain.owner.groups.desc",
    ),
    (
        "owner.ldap_person.manager.groups[].domain",
        "owner_manager_chain.owner.groups.domain",
    ),
    (
        "owner.ldap_person.manager.groups[].name",
        "owner_manager_chain.owner.groups.name",
    ),
    (
        "owner.ldap_person.manager.groups[].privileges",
        "owner_manager_chain.owner.groups.privileges",
    ),
    (
        "owner.ldap_person.manager.groups[].type",
        "owner_manager_chain.owner.groups.type",
    ),
    (
        "owner.ldap_person.manager.groups[].uid",
        "owner_manager_chain.owner.groups.uid",
    ),
    (
        "owner.ldap_person.manager.groups[].uid_alt",
        "owner_manager_chain.owner.groups.uid_alt",
    ),
    (
        "owner.ldap_person.manager.groups[].uid_numeric",
        "owner_manager_chain.owner.groups.uid_numeric",
    ),
    (
        "owner.ldap_person.manager.has_mfa",
        "owner_manager_chain.owner.has_mfa",
    ),
    (
        "owner.ldap_person.manager.name",
        "owner_manager_chain.owner.name",
    ),
    (
        "owner.ldap_person.manager.org",
        "owner_manager_chain.owner.org",
    ),
    (
        "owner.ldap_person.manager.org.name",
        "owner_manager_chain.owner.org.name",
    ),
    (
        "owner.ldap_person.manager.org.ou_name",
        "owner_manager_chain.owner.org.ou_name",
    ),
    (
        "owner.ldap_person.manager.org.ou_uid",
        "owner_manager_chain.owner.org.ou_uid",
    ),
    (
        "owner.ldap_person.manager.org.uid",
        "owner_manager_chain.owner.org.uid",
    ),
    (
        "owner.ldap_person.manager.org.uid_numeric",
        "owner_manager_chain.owner.org.uid_numeric",
    ),
    (
        "owner.ldap_person.manager.phone_number",
        "owner_manager_chain.owner.phone_number",
    ),
    (
        "owner.ldap_person.manager.programmatic_credentials",
        "owner_manager_chain.owner.programmatic_credentials",
    ),
    (
        "owner.ldap_person.manager.programmatic_credentials[].last_used_time",
        "owner_manager_chain.owner.programmatic_credentials.last_used_time",
    ),
    (
        "owner.ldap_person.manager.programmatic_credentials[].last_used_time_dt",
        "owner_manager_chain.owner.programmatic_credentials.last_used_time_dt",
    ),
    (
        "owner.ldap_person.manager.programmatic_credentials[].type",
        "owner_manager_chain.owner.programmatic_credentials.type",
    ),
    (
        "owner.ldap_person.manager.programmatic_credentials[].uid",
        "owner_manager_chain.owner.programmatic_credentials.uid",
    ),
    (
        "owner.ldap_person.manager.risk_level",
        "owner_manager_chain.owner.risk_level",
    ),
    (
        "owner.ldap_person.manager.risk_level_id",
        "owner_manager_chain.owner.risk_level_id",
    ),
    (
        "owner.ldap_person.manager.risk_score",
        "owner_manager_chain.owner.risk_score",
    ),
    (
        "owner.ldap_person.manager.risk_score",
        "owner_manager_chain.owner.risk_score_decimal",
    ),
    (
        "owner.ldap_person.manager.type",
        "owner_manager_chain.owner.type",
    ),
    (
        "owner.ldap_person.manager.type_id",
        "owner_manager_chain.owner.type_id",
    ),
    (
        "owner.ldap_person.manager.uid",
        "owner_manager_chain.owner.uid",
    ),
    (
        "owner.ldap_person.manager.uid_alt",
        "owner_manager_chain.owner.uid_alt",
    ),
    (
        "owner.ldap_person.manager.uid_numeric",
        "owner_manager_chain.owner.uid_numeric",
    ),
    (
        "owner.ldap_person.manager.ldap_person",
        "owner_manager_chain.owner_directory",
    ),
    (
        "owner.ldap_person.manager.ldap_person.cost_center",
        "owner_manager_chain.owner_directory.cost_center",
    ),
    (
        "owner.ldap_person.manager.ldap_person.department",
        "owner_manager_chain.owner_directory.department",
    ),
    (
        "owner.ldap_person.manager.ldap_person.display_name",
        "owner_manager_chain.owner_directory.display_name",
    ),
    (
        "owner.ldap_person.manager.ldap_person.employee_uid",
        "owner_manager_chain.owner_directory.employee_uid",
    ),
    (
        "owner.ldap_person.manager.ldap_person.given_name",
        "owner_manager_chain.owner_directory.given_name",
    ),
    (
        "owner.ldap_person.manager.ldap_person.job_title",
        "owner_manager_chain.owner_directory.job_title",
    ),
    (
        "owner.ldap_person.manager.ldap_person.ldap_cn",
        "owner_manager_chain.owner_directory.ldap_cn",
    ),
    (
        "owner.ldap_person.manager.ldap_person.ldap_dn",
        "owner_manager_chain.owner_directory.ldap_dn",
    ),
    (
        "owner.ldap_person.manager.ldap_person.office_location",
        "owner_manager_chain.owner_directory.office_location",
    ),
    (
        "owner.ldap_person.manager.ldap_person.phone_number",
        "owner_manager_chain.owner_directory.phone_number",
    ),
    (
        "owner.ldap_person.manager.ldap_person.surname",
        "owner_manager_chain.owner_directory.surname",
    ),
    (
        "owner.ldap_person.manager.ldap_person.email_addrs",
        "owner_manager_chain.owner_directory.email_addrs",
    ),
    (
        "owner.ldap_person.manager.ldap_person.labels",
        "owner_manager_chain.owner_directory.labels",
    ),
    (
        "owner.ldap_person.manager.ldap_person.created_time",
        "owner_manager_chain.owner_directory.created_time",
    ),
    (
        "owner.ldap_person.manager.ldap_person.deleted_time",
        "owner_manager_chain.owner_directory.deleted_time",
    ),
    (
        "owner.ldap_person.manager.ldap_person.hire_time",
        "owner_manager_chain.owner_directory.hire_time",
    ),
    (
        "owner.ldap_person.manager.ldap_person.last_login_time",
        "owner_manager_chain.owner_directory.last_login_time",
    ),
    (
        "owner.ldap_person.manager.ldap_person.leave_time",
        "owner_manager_chain.owner_directory.leave_time",
    ),
    (
        "owner.ldap_person.manager.ldap_person.modified_time",
        "owner_manager_chain.owner_directory.modified_time",
    ),
    (
        "owner.ldap_person.manager.ldap_person.created_time_dt",
        "owner_manager_chain.owner_directory.created_time_dt",
    ),
    (
        "owner.ldap_person.manager.ldap_person.deleted_time_dt",
        "owner_manager_chain.owner_directory.deleted_time_dt",
    ),
    (
        "owner.ldap_person.manager.ldap_person.hire_time_dt",
        "owner_manager_chain.owner_directory.hire_time_dt",
    ),
    (
        "owner.ldap_person.manager.ldap_person.last_login_time_dt",
        "owner_manager_chain.owner_directory.last_login_time_dt",
    ),
    (
        "owner.ldap_person.manager.ldap_person.leave_time_dt",
        "owner_manager_chain.owner_directory.leave_time_dt",
    ),
    (
        "owner.ldap_person.manager.ldap_person.modified_time_dt",
        "owner_manager_chain.owner_directory.modified_time_dt",
    ),
    (
        "owner.ldap_person.manager.ldap_person.tags",
        "owner_manager_chain.owner_directory.tags",
    ),
    (
        "owner.ldap_person.manager.ldap_person.tags[].name",
        "owner_manager_chain.owner_directory.tags.name",
    ),
    (
        "owner.ldap_person.manager.ldap_person.tags[].value",
        "owner_manager_chain.owner_directory.tags.value",
    ),
    (
        "owner.ldap_person.manager.ldap_person.tags[].values",
        "owner_manager_chain.owner_directory.tags.values",
    ),
    (
        "owner.ldap_person.manager.ldap_person.location",
        "owner_manager_chain.owner_directory.location",
    ),
    (
        "owner.ldap_person.manager.ldap_person.location.is_on_premises",
        "owner_manager_chain.owner_directory.location.is_on_premises",
    ),
    (
        "owner.ldap_person.manager.ldap_person.location.city",
        "owner_manager_chain.owner_directory.location.city",
    ),
    (
        "owner.ldap_person.manager.ldap_person.location.continent",
        "owner_manager_chain.owner_directory.location.continent",
    ),
    (
        "owner.ldap_person.manager.ldap_person.location.country",
        "owner_manager_chain.owner_directory.location.country",
    ),
    (
        "owner.ldap_person.manager.ldap_person.location.desc",
        "owner_manager_chain.owner_directory.location.desc",
    ),
    (
        "owner.ldap_person.manager.ldap_person.location.geohash",
        "owner_manager_chain.owner_directory.location.geohash",
    ),
    (
        "owner.ldap_person.manager.ldap_person.location.isp",
        "owner_manager_chain.owner_directory.location.isp",
    ),
    (
        "owner.ldap_person.manager.ldap_person.location.postal_code",
        "owner_manager_chain.owner_directory.location.postal_code",
    ),
    (
        "owner.ldap_person.manager.ldap_person.location.provider",
        "owner_manager_chain.owner_directory.location.provider",
    ),
    (
        "owner.ldap_person.manager.ldap_person.location.region",
        "owner_manager_chain.owner_directory.location.region",
    ),
    (
        "owner.ldap_person.manager.ldap_person.location.coordinates",
        "owner_manager_chain.owner_directory.location.point",
    ),
    (
        "owner.ldap_person.manager.ldap_person.location.lat",
        "owner_manager_chain.owner_directory.location.point",
    ),
    (
        "owner.ldap_person.manager.ldap_person.location.long",
        "owner_manager_chain.owner_directory.location.point",
    ),
    (
        "owner.ldap_person.manager.ldap_person.location.lat",
        "owner_manager_chain.owner_directory.location.latitude_decimal",
    ),
    (
        "owner.ldap_person.manager.ldap_person.location.long",
        "owner_manager_chain.owner_directory.location.longitude_decimal",
    ),
];
const CHAIN: &str = "owner_manager_chain";

pub(super) fn placements() -> impl Iterator<Item = (&'static str, &'static str)> {
    POSITIONS.iter().copied()
}

/// This starts with a source occurrence whose entire recursive owner tree
/// already passed the source-presence plan and its depth/field bounds.
pub(super) fn collect(
    mut user: RawNode<'_>,
    prepared: &reported_details::Prepared,
    output: &mut reported_details::Report,
) -> Result<(), Refusal> {
    let mut origin = String::from("owner");
    while let Some(manager) = user.get("ldap_person").and_then(|ldap| ldap.get("manager")) {
        origin.push_str("/ldap_person/manager");
        let index = output.owner_manager_chain.len();
        if index == 0 {
            output.nested_pairs.push((origin.clone(), CHAIN.into()));
        }
        let target = format!("{CHAIN}/{index}");
        let mut record = reported_details::Report::default();
        prepared.collect_owner(manager, &mut record)?;
        let encoded = record.encoded()?.ok_or(Refusal::Representation)?;
        for (from, to) in record.nested_pairs {
            let suffix = from.strip_prefix("owner").ok_or(Refusal::Representation)?;
            output
                .nested_pairs
                .push((format!("{origin}{suffix}"), format!("{target}/{to}")));
        }
        for path in record.unconverted_paths {
            let suffix = path.strip_prefix("owner").ok_or(Refusal::Representation)?;
            output.unconverted_paths.push(format!("{origin}{suffix}"));
        }
        output.owner_manager_chain.push(encoded);
        user = manager;
    }
    Ok(())
}

pub(super) fn validate_native(
    native: &ValidationPlan,
    selectors: &[(&str, Option<&str>)],
) -> Result<(), Error> {
    let members = [
        ("owner.name", LinkedRecordValue::Text),
        ("owner.uid", LinkedRecordValue::Text),
        ("owner_directory.department", LinkedRecordValue::Text),
        (
            "owner_directory.location.point",
            LinkedRecordValue::GeoPoint,
        ),
    ];
    if !native.linked_record_value(
        super::POOL,
        &format!("{}.{CHAIN}", reported_details::OWNER),
        selectors,
        LinkedRecordValue::ObjectArray(&members),
    ) {
        return Err(invalid(
            "reported peer manager chain needs typed native authority",
        ));
    }
    Ok(())
}
