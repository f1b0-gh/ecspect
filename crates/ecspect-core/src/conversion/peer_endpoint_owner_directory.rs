//! Typed directory facts scoped to the endpoint's reported owner.
use super::super::record_groups::timestamps;
use super::{
    Error, RawNode, Refusal, ValidationPlan, Value, invalid, reported_details, reported_location,
};
use crate::validation::LinkedRecordValue;
use serde_json::value::{RawValue, to_raw_value};

const POSITIONS: &[(&str, &str)] = &[
    ("owner.ldap_person", "owner_directory"),
    (
        "owner.ldap_person.cost_center",
        "owner_directory.cost_center",
    ),
    ("owner.ldap_person.department", "owner_directory.department"),
    (
        "owner.ldap_person.display_name",
        "owner_directory.display_name",
    ),
    (
        "owner.ldap_person.employee_uid",
        "owner_directory.employee_uid",
    ),
    ("owner.ldap_person.given_name", "owner_directory.given_name"),
    ("owner.ldap_person.job_title", "owner_directory.job_title"),
    ("owner.ldap_person.ldap_cn", "owner_directory.ldap_cn"),
    ("owner.ldap_person.ldap_dn", "owner_directory.ldap_dn"),
    (
        "owner.ldap_person.office_location",
        "owner_directory.office_location",
    ),
    (
        "owner.ldap_person.phone_number",
        "owner_directory.phone_number",
    ),
    ("owner.ldap_person.surname", "owner_directory.surname"),
    (
        "owner.ldap_person.email_addrs",
        "owner_directory.email_addrs",
    ),
    ("owner.ldap_person.labels", "owner_directory.labels"),
    (
        "owner.ldap_person.created_time",
        "owner_directory.created_time",
    ),
    (
        "owner.ldap_person.deleted_time",
        "owner_directory.deleted_time",
    ),
    ("owner.ldap_person.hire_time", "owner_directory.hire_time"),
    (
        "owner.ldap_person.last_login_time",
        "owner_directory.last_login_time",
    ),
    ("owner.ldap_person.leave_time", "owner_directory.leave_time"),
    (
        "owner.ldap_person.modified_time",
        "owner_directory.modified_time",
    ),
    (
        "owner.ldap_person.created_time_dt",
        "owner_directory.created_time_dt",
    ),
    (
        "owner.ldap_person.deleted_time_dt",
        "owner_directory.deleted_time_dt",
    ),
    (
        "owner.ldap_person.hire_time_dt",
        "owner_directory.hire_time_dt",
    ),
    (
        "owner.ldap_person.last_login_time_dt",
        "owner_directory.last_login_time_dt",
    ),
    (
        "owner.ldap_person.leave_time_dt",
        "owner_directory.leave_time_dt",
    ),
    (
        "owner.ldap_person.modified_time_dt",
        "owner_directory.modified_time_dt",
    ),
    ("owner.ldap_person.tags", "owner_directory.tags"),
    ("owner.ldap_person.tags[].name", "owner_directory.tags.name"),
    (
        "owner.ldap_person.tags[].value",
        "owner_directory.tags.value",
    ),
    (
        "owner.ldap_person.tags[].values",
        "owner_directory.tags.values",
    ),
    ("owner.ldap_person.location", "owner_directory.location"),
    (
        "owner.ldap_person.location.is_on_premises",
        "owner_directory.location.is_on_premises",
    ),
    (
        "owner.ldap_person.location.city",
        "owner_directory.location.city",
    ),
    (
        "owner.ldap_person.location.continent",
        "owner_directory.location.continent",
    ),
    (
        "owner.ldap_person.location.country",
        "owner_directory.location.country",
    ),
    (
        "owner.ldap_person.location.desc",
        "owner_directory.location.desc",
    ),
    (
        "owner.ldap_person.location.geohash",
        "owner_directory.location.geohash",
    ),
    (
        "owner.ldap_person.location.isp",
        "owner_directory.location.isp",
    ),
    (
        "owner.ldap_person.location.postal_code",
        "owner_directory.location.postal_code",
    ),
    (
        "owner.ldap_person.location.provider",
        "owner_directory.location.provider",
    ),
    (
        "owner.ldap_person.location.region",
        "owner_directory.location.region",
    ),
    (
        "owner.ldap_person.location.coordinates",
        "owner_directory.location.point",
    ),
    (
        "owner.ldap_person.location.lat",
        "owner_directory.location.point",
    ),
    (
        "owner.ldap_person.location.long",
        "owner_directory.location.point",
    ),
    (
        "owner.ldap_person.location.lat",
        "owner_directory.location.latitude_decimal",
    ),
    (
        "owner.ldap_person.location.long",
        "owner_directory.location.longitude_decimal",
    ),
];
const DOMAINS: &[(&str, LinkedRecordValue<'static>)] = &[
    ("owner_directory.cost_center", LinkedRecordValue::Text),
    ("owner_directory.department", LinkedRecordValue::Text),
    ("owner_directory.display_name", LinkedRecordValue::Text),
    ("owner_directory.employee_uid", LinkedRecordValue::Text),
    ("owner_directory.given_name", LinkedRecordValue::Text),
    ("owner_directory.job_title", LinkedRecordValue::Text),
    ("owner_directory.ldap_cn", LinkedRecordValue::Text),
    ("owner_directory.ldap_dn", LinkedRecordValue::Text),
    ("owner_directory.office_location", LinkedRecordValue::Text),
    ("owner_directory.phone_number", LinkedRecordValue::Text),
    ("owner_directory.surname", LinkedRecordValue::Text),
    ("owner_directory.email_addrs", LinkedRecordValue::TextArray),
    ("owner_directory.labels", LinkedRecordValue::TextArray),
    ("owner_directory.created_time", LinkedRecordValue::Integer),
    ("owner_directory.deleted_time", LinkedRecordValue::Integer),
    ("owner_directory.hire_time", LinkedRecordValue::Integer),
    (
        "owner_directory.last_login_time",
        LinkedRecordValue::Integer,
    ),
    ("owner_directory.leave_time", LinkedRecordValue::Integer),
    ("owner_directory.modified_time", LinkedRecordValue::Integer),
    ("owner_directory.created_time_dt", LinkedRecordValue::Text),
    ("owner_directory.deleted_time_dt", LinkedRecordValue::Text),
    ("owner_directory.hire_time_dt", LinkedRecordValue::Text),
    (
        "owner_directory.last_login_time_dt",
        LinkedRecordValue::Text,
    ),
    ("owner_directory.leave_time_dt", LinkedRecordValue::Text),
    ("owner_directory.modified_time_dt", LinkedRecordValue::Text),
    (
        "owner_directory.tags",
        LinkedRecordValue::ObjectArray(&[
            ("name", LinkedRecordValue::Text),
            ("value", LinkedRecordValue::Text),
            ("values", LinkedRecordValue::TextArray),
        ]),
    ),
];
const TIMES: [[&str; 2]; 6] = [
    ["created_time", "created_time_dt"],
    ["deleted_time", "deleted_time_dt"],
    ["hire_time", "hire_time_dt"],
    ["last_login_time", "last_login_time_dt"],
    ["leave_time", "leave_time_dt"],
    ["modified_time", "modified_time_dt"],
];

pub(super) fn placements() -> impl Iterator<Item = (&'static str, &'static str)> {
    POSITIONS.iter().copied()
}

pub(super) struct Plan(Vec<timestamps::Prepared>);

#[derive(serde::Serialize)]
struct Directory<'a> {
    #[serde(flatten)]
    fields: &'a Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    location: Option<&'a RawValue>,
}

impl Plan {
    pub(super) fn compile(reference: &Value) -> Result<Self, Error> {
        let objects = &reference["objects"];
        for (attr, object) in [
            (&objects["user"]["attributes"]["ldap_person"], "ldap_person"),
            (
                &objects["ldap_person"]["attributes"]["location"],
                "location",
            ),
            (&objects["ldap_person"]["attributes"]["manager"], "user"),
        ] {
            if attr["object_type"] != object
                || attr["type"] != "object_t"
                || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
            {
                return Err(invalid("reported peer directory source authority differs"));
            }
        }
        let times = TIMES
            .into_iter()
            .map(|pair| timestamps::Prepared::compile_sources(pair, reference, "ldap_person"))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self(times))
    }

    pub(super) fn collect(
        &self,
        source: RawNode<'_>,
        geography: &reported_location::Plan,
        report: &mut reported_details::Report,
    ) -> Result<Box<RawValue>, Refusal> {
        const SOURCE: &str = "owner/ldap_person";
        const TARGET: &str = "owner_directory";
        for (pair, plan) in TIMES.into_iter().zip(&self.0) {
            plan.supplied(pair, source)?;
        }
        let mut pairs = Vec::new();
        let value =
            reported_details::typed_object(source, "", &mut pairs, &["manager", "location"])?;
        report.nested_pairs.extend(
            pairs
                .into_iter()
                .map(|(from, to)| (format!("{SOURCE}{from}"), format!("{TARGET}{to}"))),
        );

        let location = if let Some(node) = source.get("location") {
            let mut pairs = Vec::new();
            let mut excluded = Vec::new();
            let location = geography.collect(node, &mut pairs, &mut excluded)?;
            report
                .nested_pairs
                .extend(pairs.into_iter().map(|(from, to)| {
                    (
                        format!("{SOURCE}/{}", from.replace('.', "/")),
                        format!("{TARGET}/{}", to.replace('.', "/")),
                    )
                }));
            report
                .unconverted_paths
                .extend(excluded.into_iter().map(|path| format!("{SOURCE}/{path}")));
            Some(location)
        } else {
            None
        };
        to_raw_value(&Directory {
            fields: &value,
            location: location.as_deref(),
        })
        .map_err(|_| Refusal::Representation)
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
        return Err(invalid(
            "reported peer directory needs typed native authority",
        ));
    }
    reported_location::validate_native(native, selectors, "owner_directory.")
}
