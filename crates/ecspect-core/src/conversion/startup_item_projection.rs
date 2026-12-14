//! Project the reported primary startup item and retain its enum evidence.
use super::{
    Error, FreshRecordGroup, FreshRecordPreconditions, Refusal, SourceObjectSelector,
    anchored_records::{FreshLinkedRecordResult, RecordPair},
    hash, invalid,
};
use crate::{
    packages::transition::edit::{Edit, render},
    raw_document::{Limits, RawDocument, RawNode},
    validation::{ValidationPlan, resolve_pointer},
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(crate) const KEY: &str = "reported_startup_item";
pub(super) const SOURCE: &str = "startup_item";
pub(super) const TARGETS: [&str; 3] = ["entity.name", "entity.sub_type", "ecspect.target.startup"];
const PREFIX: &str = "/ecspect/target/startup";
const CLASS: &str = "startup_item_query";
const RESERVED: &str = "records/startup_item_query_reported";
const CLASS_POINTER: &str = "/event/ecspect/source_schema/classification/schema_class";
const CODES: [(&str, &str, bool); 4] = [
    ("start_type_id", "start_type", false),
    ("run_state_id", "run_state", false),
    ("type_id", "type", false),
    ("run_mode_ids", "run_modes", true),
];
const MEMBERS: [&str; 9] = [
    "name",
    "start_type_id",
    "start_type",
    "run_state_id",
    "run_state",
    "type_id",
    "type",
    "run_mode_ids",
    "run_modes",
];

pub(crate) fn declared(group: &FreshRecordGroup) -> Result<Option<&Value>, Error> {
    let Some(value) = group.records.get(KEY) else {
        return Ok(None);
    };
    if group.id != KEY
        || group
            .records
            .as_object()
            .is_none_or(|fields| fields.len() != 1)
        || value.as_object().is_none_or(|fields| fields.len() != 2)
    {
        return Err(invalid(
            "Startup Item requires a distinct construction group",
        ));
    }
    Ok(Some(value))
}

pub(super) fn descriptions(reference: &Value) -> Result<BTreeMap<String, String>, Error> {
    let mut output = BTreeMap::new();
    let description = |attribute: &Value| {
        attribute["description"]
            .as_str()
            .filter(|value| !value.is_empty())
            .map(String::from)
            .ok_or_else(|| invalid("Missing pinned Startup Item description"))
    };
    output.insert(
        SOURCE.into(),
        description(&reference["classes"][CLASS]["attributes"][SOURCE])?,
    );
    for member in MEMBERS {
        output.insert(
            format!("{SOURCE}.{member}"),
            description(&reference["objects"][SOURCE]["attributes"][member])?,
        );
    }
    Ok(output)
}

struct Table(BTreeMap<u64, String>);

impl Table {
    fn compile(
        value: &Value,
        id: &Value,
        label: &Value,
        sibling: &str,
        array: bool,
    ) -> Result<Self, Error> {
        let rows = value
            .as_array()
            .ok_or_else(|| invalid("Missing startup enum table"))?;
        let source = id["enum"]
            .as_object()
            .ok_or_else(|| invalid("Missing pinned startup enum"))?;
        if id["type"] != "integer_t"
            || label["type"] != "string_t"
            || (id["is_array"] == true) != array
            || (label["is_array"] == true) != array
            || id["sibling"] != sibling
            || source.len() != rows.len() + 2
            || source
                .get("0")
                .is_none_or(|value| value["caption"] != "Unknown")
            || source
                .get("99")
                .is_none_or(|value| value["caption"] != "Other")
        {
            return Err(invalid("Unexpected OCSF startup ID and label domains"));
        }
        let mut table = BTreeMap::new();
        for row in rows {
            let code = row["code"]
                .as_u64()
                .ok_or_else(|| invalid("Invalid startup enum code"))?;
            let native = row["value"]
                .as_str()
                .ok_or_else(|| invalid("Missing native startup enum value"))?;
            if matches!(code, 0 | 99)
                || !row["caption"].is_string()
                || id["enum"][code.to_string()]["caption"] != row["caption"]
                || table.insert(code, native.into()).is_some()
            {
                return Err(invalid("Startup projection differs from pinned OCSF enum"));
            }
        }
        Ok(Self(table))
    }

    fn value(&self, code: u64) -> Result<Option<&str>, Refusal> {
        if matches!(code, 0 | 99) {
            return Ok(None);
        }
        self.0
            .get(&code)
            .map(String::as_str)
            .map(Some)
            .ok_or(Refusal::SourceValue)
    }
}

pub(super) struct Prepared {
    source: SourceObjectSelector,
    start: Table,
    state: Table,
    kind: Table,
    modes: Table,
}

fn text<'a>(node: RawNode<'a>, key: &str) -> Result<Option<&'a str>, Refusal> {
    node.get(key)
        .map(|value| value.string().ok_or(Refusal::SourceValue))
        .transpose()
}

fn code(value: RawNode<'_>) -> Result<u64, Refusal> {
    value
        .number()
        .and_then(|value| value.as_u64())
        .ok_or(Refusal::SourceValue)
}

fn optional_code(
    source: RawNode<'_>,
    key: &str,
    label: Option<&str>,
) -> Result<Option<u64>, Refusal> {
    let value = source.get(key).map(code).transpose()?;
    if value == Some(99) && label.is_none_or(|label| label.trim().is_empty()) {
        return Err(Refusal::SourceValue);
    }
    Ok(value)
}

#[derive(Default)]
struct Proposed {
    values: BTreeMap<String, Value>,
    evidence: Vec<RecordPair>,
    legacy: Vec<(String, String, Value)>,
}

impl Proposed {
    fn put(&mut self, field: &str, value: Value, member: Option<&str>) {
        self.values.insert(field.into(), value);
        if let Some(member) = member {
            self.evidence
                .push(pair(format!("/{SOURCE}/{member}"), field));
        }
    }

    fn scalar_enum(
        &mut self,
        source: RawNode<'_>,
        table: &Table,
        field: &str,
    ) -> Result<(), Refusal> {
        let id = format!("{field}_id");
        let label = text(source, field)?;
        let target = format!("{PREFIX}/source_{field}");
        if let Some(code) = optional_code(source, &id, label)? {
            if let Some(value) = table.value(code)? {
                self.put(&target, json!(value), Some(&id));
                self.legacy
                    .push((format!("{PREFIX}/{field}"), target.clone(), json!(value)));
            } else {
                self.put(&format!("{target}_unmapped_code"), json!(code), Some(&id));
            }
        }
        if let Some(label) = label {
            self.put(&format!("{target}_label"), json!(label), Some(field));
        }
        Ok(())
    }

    fn kind(&mut self, source: RawNode<'_>, table: &Table) -> Result<(), Refusal> {
        let label = text(source, "type")?;
        let id = optional_code(source, "type_id", label)?;
        let mut tuple = Vec::new();
        if let Some(code) = id {
            if let Some(value) = table.value(code)? {
                tuple.push(value);
                self.legacy.push((
                    "/entity/sub_type".into(),
                    "/entity/sub_type".into(),
                    json!(value),
                ));
                self.evidence
                    .push(pair(format!("/{SOURCE}/type_id"), "/entity/sub_type"));
            } else {
                self.put(
                    &format!("{PREFIX}/source_type_unmapped_code"),
                    json!(code),
                    Some("type_id"),
                );
            }
        }
        let layout = match (tuple.is_empty(), label) {
            (true, None) => return Ok(()),
            (true, Some(_)) => "label",
            (false, None) => "kind",
            (false, Some(_)) => "kind_label",
        };
        tuple.extend(label);
        self.put(&format!("{PREFIX}/source_type_layout"), json!(layout), None);
        self.put("/entity/sub_type", json!(tuple), label.map(|_| "type"));
        Ok(())
    }

    fn modes(&mut self, source: RawNode<'_>, table: &Table) -> Result<(), Refusal> {
        let labels = source
            .get("run_modes")
            .map(|list| {
                let list = list.items().ok_or(Refusal::SourceValue)?;
                if list.len() > 4096 {
                    return Err(Refusal::OutputLimit);
                }
                list.map(|item| item.string().ok_or(Refusal::SourceValue))
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?;
        let id_target = format!("{PREFIX}/run_mode_observations");
        if let Some(ids) = source.get("run_mode_ids") {
            let ids = ids.items().ok_or(Refusal::SourceValue)?;
            if ids.len() > 4096 {
                return Err(Refusal::OutputLimit);
            }
            if labels
                .as_ref()
                .is_some_and(|labels| labels.len() != ids.len())
            {
                return Err(Refusal::SourceValue);
            }
            let mut observed = Vec::new();
            let mut native = Vec::new();
            for (index, item) in ids.enumerate() {
                let id = code(item)?;
                let (leaf, value) = match table.value(id)? {
                    Some(kind) => {
                        native.push(kind);
                        ("kind", json!(kind))
                    }
                    None => {
                        if id == 99
                            && labels
                                .as_ref()
                                .and_then(|labels| labels.get(index))
                                .is_none_or(|label| label.trim().is_empty())
                        {
                            return Err(Refusal::SourceValue);
                        }
                        ("unmapped_code", json!(id))
                    }
                };
                observed.push(json!({(leaf): value}));
                self.evidence.push(pair(
                    format!("/{SOURCE}/run_mode_ids/{index}"),
                    &format!("{id_target}/{index}/{leaf}"),
                ));
            }
            if native.len() == observed.len() {
                self.legacy.push((
                    format!("{PREFIX}/run_modes"),
                    id_target.clone(),
                    json!(native),
                ));
            }
            self.put(&id_target, json!(observed), Some("run_mode_ids"));
        }
        if let Some(labels) = labels {
            self.put(
                &format!("{PREFIX}/run_mode_labels"),
                json!(labels),
                Some("run_modes"),
            );
        }
        Ok(())
    }
}

fn pair(source: String, target: &str) -> RecordPair {
    RecordPair {
        source,
        target: target.into(),
    }
}

impl Prepared {
    pub(super) fn compile(
        declaration: &Value,
        reference: &Value,
        class: &str,
        routes: &[ValidationPlan],
    ) -> Result<Self, Error> {
        let source = SourceObjectSelector::from_reference(reference, class, &[SOURCE])?;
        let attributes = &reference["objects"][SOURCE]["attributes"];
        if class != CLASS
            || !source.is_singleton()
            || source.object_type() != SOURCE
            || reference["classes"][CLASS]["attributes"][SOURCE]["requirement"] != "required"
            || attributes["name"]["requirement"] != "required"
            || attributes["name"]["type"] != "string_t"
            || attributes["start_type_id"]["requirement"] != "required"
            || routes.is_empty()
        {
            return Err(invalid("Unexpected Startup Item source or route"));
        }
        for route in routes {
            if !route.object_selector("entity")?.is_scalar_leaf() {
                return Err(invalid("Startup Item requires the primary scalar entity"));
            }
        }
        let [start, state, kind, modes] = CODES.map(|(id, label, array)| {
            Table::compile(
                &declaration["enum_tables"][id],
                &attributes[id],
                &attributes[label],
                label,
                array,
            )
        });
        Ok(Self {
            source,
            start: start?,
            state: state?,
            kind: kind?,
            modes: modes?,
        })
    }

    pub(super) fn project(
        &self,
        (source, original): (&[u8], &[u8]),
        staged: &str,
        proof: &FreshRecordPreconditions,
        native: &ValidationPlan,
    ) -> Result<FreshLinkedRecordResult, Refusal> {
        if source.len().max(original.len()).max(staged.len()) > Limits::default().max_bytes {
            return Err(Refusal::OutputLimit);
        }
        if hash(source) != proof.source_sha256 || hash(original) != proof.context_sha256 {
            return Err(Refusal::Association);
        }
        let source = RawDocument::parse(source).map_err(|_| Refusal::SourceValue)?;
        let original = RawDocument::parse(original).map_err(|_| Refusal::ContextShape)?;
        let staged = RawDocument::parse(staged.as_bytes()).map_err(|_| Refusal::ContextShape)?;
        if !original.root().same_value(staged.root()) {
            return Err(Refusal::ContextShape);
        }
        if native.sources().any(|source| source.id == RESERVED)
            && resolve_pointer(staged.root(), CLASS_POINTER).and_then(RawNode::string)
                != Some(CLASS)
        {
            return Err(Refusal::SourceContextIdentity);
        }
        let selected = self
            .source
            .select(&source)
            .map_err(|_| Refusal::SourceValue)?;
        let [item] = selected.occurrences.as_slice() else {
            return Err(Refusal::SourceValue);
        };
        let item = item.value;
        let name = text(item, "name")?.ok_or(Refusal::SourceValue)?;
        if item.get("start_type_id").is_none() {
            return Err(Refusal::SourceValue);
        }
        let mut out = Proposed::default();
        out.put("/entity/name", json!(name), Some("name"));
        out.put(&format!("{PREFIX}/source_layout"), json!("reported"), None);
        out.scalar_enum(item, &self.start, "start_type")?;
        out.scalar_enum(item, &self.state, "run_state")?;
        out.kind(item, &self.kind)?;
        out.modes(item, &self.modes)?;
        let (candidate, relocations) = out.apply(staged.root())?;
        let document =
            RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        if !native.validate(&document).structure_valid() {
            return Err(Refusal::TargetInvalid);
        }
        let mut unconverted = Vec::new();
        for (field, _) in item.members().ok_or(Refusal::SourceValue)? {
            if !MEMBERS.contains(&field) {
                unconverted.push(format!(
                    "/{SOURCE}/{}",
                    field.replace('~', "~0").replace('/', "~1")
                ));
            }
        }
        Ok(FreshLinkedRecordResult {
            candidate_sha256: hash(candidate.as_bytes()),
            candidate,
            source_sha256: proof.source_sha256.clone(),
            context_sha256: proof.context_sha256.clone(),
            roots: vec![pair(format!("/{SOURCE}"), "/entity")],
            fields: out.evidence,
            references: Vec::new(),
            source_advisories: Vec::new(),
            context_relocations: relocations,
            unconverted_source_paths: unconverted,
            absent: Vec::new(),
            empty_collections: Vec::new(),
        })
    }
}

impl Proposed {
    fn apply(&self, root: RawNode<'_>) -> Result<(String, Vec<RecordPair>), Refusal> {
        let layout = format!("{PREFIX}/source_layout");
        let mut remove = BTreeMap::new();
        let mut relocations = Vec::new();
        let legacy = resolve_pointer(root, &layout).and_then(RawNode::string) != Some("reported");
        if legacy {
            if let Some(value) = resolve_pointer(root, &layout) {
                if value.string() != Some("legacy") {
                    return Err(Refusal::TargetConflict);
                }
                remove.insert(layout, value);
            }
            let old = [
                format!("{PREFIX}/start_type"),
                format!("{PREFIX}/run_state"),
                format!("{PREFIX}/run_modes"),
                "/entity/sub_type".into(),
            ];
            for path in old {
                let Some(existing) = resolve_pointer(root, &path) else {
                    continue;
                };
                let (_, target, expected) = self
                    .legacy
                    .iter()
                    .find(|row| row.0 == path)
                    .ok_or(Refusal::TargetConflict)?;
                let bytes = serde_json::to_vec(expected).map_err(|_| Refusal::Representation)?;
                let expected = RawDocument::parse(&bytes).map_err(|_| Refusal::Representation)?;
                if !existing.same_value(expected.root()) {
                    return Err(Refusal::TargetConflict);
                }
                relocations.push(pair(path.clone(), target));
                remove.insert(path, existing);
            }
        }
        let data = serde_json::to_vec(&self.values).map_err(|_| Refusal::Representation)?;
        let data = RawDocument::parse(&data).map_err(|_| Refusal::OutputLimit)?;
        let members = data.root().members().ok_or(Refusal::Representation)?;
        let removals = remove
            .keys()
            .map(|path| path[1..].split('/').collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let mut edits = removals
            .iter()
            .zip(remove.values())
            .map(|(path, value)| Edit {
                value: *value,
                source: path,
                target: path,
                create: false,
                remove: true,
            })
            .collect::<Vec<_>>();
        let inserts = members
            .filter_map(|(path, value)| match resolve_pointer(root, path) {
                Some(_) if remove.contains_key(path) => Some(Ok((path, value))),
                Some(existing) if existing.same_value(value) => None,
                Some(_) => Some(Err(Refusal::TargetConflict)),
                None => Some(Ok((path, value))),
            })
            .map(|pair| pair.map(|(path, value)| (path[1..].split('/').collect::<Vec<_>>(), value)))
            .collect::<Result<Vec<_>, _>>()?;
        edits.extend(inserts.iter().map(|(path, value)| Edit {
            value: *value,
            source: path,
            target: path,
            create: true,
            remove: false,
        }));
        let output = render(root, &edits)
            .map_err(|_| Refusal::TargetConflict)?
            .ok_or(Refusal::OutputLimit)?;
        Ok((output, relocations))
    }
}
