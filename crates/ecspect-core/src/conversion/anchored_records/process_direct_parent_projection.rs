//! Construct the direct parent inside the Process write transaction.
use super::{linked::identity, *};
use crate::{
    conversion::{ObjectTextSourceEncoding, source_presence},
    raw_document::RawNode,
    validation::LinkedRecordValue,
};

pub(crate) const SOURCE: &str = "parent_process";
pub(crate) const TARGET: &str = "parent";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Parent {
    pub(crate) fields: Vec<RecordField>,
    pub(crate) integers: Vec<AnchoredRecordInteger>,
    pub(crate) date_pairs: Vec<AnchoredLinkedDatePair>,
    pub(crate) identity: AnchoredLinkedIdentity,
    #[serde(default)]
    pub(super) container_projection: Option<process_container_projection::Rule>,
    #[serde(default)]
    pub(super) linked_records: Vec<AnchoredLinkedRecord>,
}

pub(super) struct Prepared {
    fields: fields::Prepared,
    dates: Vec<linked::PreparedDatePair>,
    presence: source_presence::Plan,
    identity_required: (bool, bool, bool),
    pub(super) linked_records: Vec<linked::Prepared>,
}

impl Parent {
    pub(super) fn members(&self) -> impl Iterator<Item = &str> {
        ["uid", "uid_numeric", "cpid"]
            .into_iter()
            .chain(self.fields.iter().map(|field| field.source.as_str()))
            .chain(self.integers.iter().map(|field| field.source.as_str()))
            .chain(
                self.container_projection
                    .iter()
                    .map(|_| process_container_projection::SOURCE),
            )
            .chain(
                self.linked_records
                    .iter()
                    .map(|record| record.source.as_str()),
            )
            .chain(
                self.date_pairs
                    .iter()
                    .flat_map(AnchoredLinkedDatePair::sources),
            )
    }

    pub(super) fn compile(
        &self,
        reference: &Value,
        class: &str,
        native: &ValidationPlan,
    ) -> Result<Prepared, Error> {
        let process = &reference["objects"]["process"];
        let attrs = &process["attributes"];
        let parent = &attrs[SOURCE];
        let owner = "process.parent";
        let targets = self
            .fields
            .iter()
            .map(|field| field.target.as_str())
            .chain(
                self.integers
                    .iter()
                    .flat_map(|field| field.targets().map(String::as_str)),
            )
            .chain(self.date_pairs.iter().map(|pair| pair.target.as_str()))
            .chain(self.identity.targets())
            .collect::<Vec<_>>();
        let members = self.members().collect::<Vec<_>>();
        let overlaps = crate::conversion::record_groups::overlaps;
        if parent["object_type"] != "process"
            || parent["type"] != "object_t"
            || !matches!(parent.get("is_array"), None | Some(Value::Bool(false)))
            || !matches!(
                &self.identity,
                AnchoredLinkedIdentity::Tuple {
                    alternate_uuid: true,
                    ..
                }
            )
            || self.identity.alternate() != Some("cpid")
            || !native.object_selector(owner)?.is_scalar_leaf()
            || targets.len() > 32
            || members.len() > 32
            || targets.iter().enumerate().any(|(index, target)| {
                !path(target) || targets[..index].iter().any(|other| overlaps(target, other))
            })
            || members.iter().enumerate().any(|(index, member)| {
                !path(member) || members[..index].iter().any(|other| overlaps(member, other))
            })
        {
            return Err(invalid("Unexpected Process parent source or native shape"));
        }
        if let Some(container) = &self.container_projection {
            container.check(reference, owner, native)?;
        }
        identity::check(Some(&self.identity))?;
        let identity_required = identity::required(Some(&self.identity), attrs, reference)?;
        identity::check_targets(Some(&self.identity), native, owner, &[])?;
        for rule in &self.integers {
            integers::check_source_rule(rule)?;
        }
        integers::prepare_rules(
            &self.integers,
            attrs
                .as_object()
                .ok_or_else(|| invalid("Missing Process attributes"))?,
        )?;
        integers::check_target_rules(&self.integers, owner, native)?;
        for field in &self.fields {
            let kind = match field.source_encoding {
                ObjectTextSourceEncoding::Text => LinkedRecordValue::Text,
                ObjectTextSourceEncoding::JsonValue {
                    object_only: true, ..
                } if native.admits_owner_json_value(owner, &field.target, &[], true) => {
                    LinkedRecordValue::Text
                }
                _ => return Err(invalid("Unsupported Process parent field encoding")),
            };
            if !native.linked_record_value(owner, &field.target, &[], kind) {
                return Err(invalid(
                    "Process parent has no declared native field carrier",
                ));
            }
        }
        let dates = self
            .date_pairs
            .iter()
            .map(|pair| {
                if !native.linked_record_value(
                    owner,
                    &pair.target,
                    &[],
                    LinkedRecordValue::NativeDatePair,
                ) {
                    return Err(invalid("Process parent date pair is missing"));
                }
                pair.compile(reference, "process")
            })
            .collect::<Result<_, Error>>()?;
        let linked_records = self
            .linked_records
            .iter()
            .map(|record| {
                linked::Prepared::compile_fresh(
                    record,
                    ("process", "process.parent_process"),
                    (owner, &[]),
                    reference,
                    class,
                    std::slice::from_ref(native),
                )
            })
            .collect::<Result<_, Error>>()?;
        Ok(Prepared {
            linked_records,
            fields: fields::Prepared::compile_members(
                &self.fields,
                "process",
                "process.parent_process",
                &members,
                reference,
                class,
            )?,
            dates,
            presence: source_presence::Plan::compile_with_record_domains(reference, "process")?,
            identity_required,
        })
    }

    fn write_identity(
        &self,
        record: RawNode<'_>,
        required: (bool, bool, bool),
        pointers: (&str, &str),
        output: (&mut Map<String, Value>, &mut Vec<RecordPair>),
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        let (values, pairs) = output;
        for rule in &self.integers {
            integers::build(rule, record, pointers, (values, pairs), budget)?;
        }
        if identity::write(
            Some(&self.identity),
            required,
            record,
            pointers,
            (values, pairs),
            budget,
        )?
        .is_some()
        {
            return Err(Refusal::Representation);
        }
        Ok(())
    }

    pub(super) fn write(
        &self,
        prepared: &Prepared,
        process: RawNode<'_>,
        pointers: (&str, &str),
        output: (
            &mut Map<String, Value>,
            &mut Vec<RecordPair>,
            &mut Vec<String>,
        ),
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        let Some(record) = process.get(SOURCE) else {
            return Ok(());
        };
        prepared
            .presence
            .validate(record)
            .map_err(|_| Refusal::SourceValue)?;
        let (values, fields, missing) = output;
        let source = format!("{}/{}", pointers.0, SOURCE);
        let target = format!("{}/{}", pointers.1, TARGET);
        let owner = (source.as_str(), target.as_str());
        let mut members = Map::new();
        identity::add_pair(SOURCE, TARGET, pointers, fields, budget)?;
        prepared.fields.build_fields(
            &self.fields,
            record,
            owner,
            (&mut members, fields),
            budget,
        )?;
        self.write_identity(
            record,
            prepared.identity_required,
            owner,
            (&mut members, fields),
            budget,
        )?;
        for (pair, date) in self.date_pairs.iter().zip(&prepared.dates) {
            pair.write(date, record, owner, (&mut members, fields), budget)?;
        }
        fields::unconverted_members(
            &self.members().collect::<Vec<_>>(),
            record,
            "",
            &source,
            missing,
            budget,
        )?;
        for (path, value) in members {
            charge(budget, TARGET.len() + path.len() + 1)?;
            values.insert(format!("{TARGET}.{path}"), value);
        }
        Ok(())
    }
}
