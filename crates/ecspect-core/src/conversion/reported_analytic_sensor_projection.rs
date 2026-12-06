//! Project ordered reported sensor facts under one previously proved analytic.
use crate::{
    Error,
    conversion::{Refusal, enumeration},
    raw_document::{Kind, RawNode},
};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

const LIST: &str = "sensor_info_list";
const LAYER: &str = "sensor_layer_id";
const LABEL: &str = "sensor_layer";

pub(in crate::conversion) struct Prepared {
    pair: enumeration::Prepared,
    known: BTreeMap<u64, String>,
}

pub(super) struct Row {
    pub(super) value: Map<String, Value>,
    pub(super) fields: Vec<(&'static str, &'static str)>,
    pub(super) unconverted: Vec<String>,
}

impl Prepared {
    pub(in crate::conversion) fn compile(rule: &Value, source: &Value) -> Result<Self, Error> {
        let fields = source.as_object().ok_or_else(invalid)?;
        let layers = &rule["layers"];
        if rule["binding"] != "reported"
            || rule["text"] != json!({"name":"reported_name","uid":"reported_uid"})
            || rule["long"] != json!({"uid_numeric":"reported_uid_numeric"})
            || rule["require_uid_for_numeric"] != true
            || layers["source"] != LAYER
            || layers["label"] != LABEL
            || layers["reserved"] != json!([0, 99])
            || layers["require_label"] != json!([99])
            || layers["slots"]
                != json!({
                    "known":"layer","reserved":"unmapped_layer_code","label":"layer_label"
                })
            || source[LAYER]["requirement"] != "required"
            || [
                ("name", "string_t"),
                ("uid", "string_t"),
                ("uid_numeric", "long_t"),
            ]
            .into_iter()
            .any(|(name, kind)| source[name]["type"] != kind || source[name]["is_array"] == true)
        {
            return Err(invalid());
        }
        let known: BTreeMap<u64, String> = serde_json::from_value(layers["known"].clone())?;
        if known.keys().copied().ne(1..=7)
            || known.iter().any(|(code, target)| {
                source[LAYER]["enum"][code.to_string()]["caption"]
                    .as_str()
                    .is_none_or(|caption| caption.to_ascii_lowercase().replace(' ', "_") != *target)
            })
        {
            return Err(invalid());
        }
        let accepted = known.keys().copied().chain([0, 99]).collect();
        let pair = enumeration::Prepared::compile_pair(fields, LAYER, LABEL, accepted, true)?;
        Ok(Self { pair, known })
    }

    pub(super) fn project(
        &self,
        analytic: RawNode<'_>,
        owner: &str,
        mut budget: usize,
    ) -> Result<Option<Vec<Row>>, Refusal> {
        if analytic.kind() != Kind::Object {
            return Err(Refusal::SourceValue);
        }
        let Some(nodes) = analytic.get(LIST) else {
            return Ok(None);
        };
        let nodes = nodes.items().ok_or(Refusal::SourceValue)?;
        if nodes.len() > 4096 {
            return Err(Refusal::OutputLimit);
        }
        nodes
            .map(|node| self.row(node, owner, &mut budget))
            .collect::<Result<Vec<_>, _>>()
            .map(Some)
    }

    fn row(&self, node: RawNode<'_>, owner: &str, budget: &mut usize) -> Result<Row, Refusal> {
        let members = node.members().ok_or(Refusal::SourceValue)?;
        let code = node
            .get(LAYER)
            .and_then(RawNode::number)
            .and_then(|value| value.as_u64())
            .ok_or(Refusal::SourceValue)?;
        let label = text(node, LABEL)?;
        self.pair.check_pair(Some(code), label)?;
        let name = text(node, "name")?;
        let uid = text(node, "uid")?;
        let number = node
            .get("uid_numeric")
            .map(|value| {
                value
                    .number()
                    .and_then(|exact| exact.as_i64())
                    .ok_or(Refusal::SourceValue)
            })
            .transpose()?;
        if number.is_some() && uid.is_none() {
            return Err(Refusal::SourceValue);
        }
        charge(budget, owner.len().saturating_mul(6).saturating_add(160))?;
        let mut row = Row {
            value: Map::from_iter([
                ("native_binding".into(), Value::from("reported")),
                ("analytic_ref".into(), Value::from(owner)),
            ]),
            fields: Vec::new(),
            unconverted: Vec::new(),
        };
        let (target, value) = match self.known.get(&code) {
            Some(layer) => ("layer", Value::from(layer.as_str())),
            None => ("unmapped_layer_code", Value::from(code)),
        };
        row.put(LAYER, target, value);
        for (source, target, value) in [
            (LABEL, "layer_label", label),
            ("name", "reported_name", name),
            ("uid", "reported_uid", uid),
        ] {
            if let Some(value) = value {
                charge(budget, value.len().saturating_mul(6).saturating_add(64))?;
                row.put(source, target, Value::from(value));
            }
        }
        if let Some(number) = number {
            charge(budget, 64)?;
            row.put("uid_numeric", "reported_uid_numeric", Value::from(number));
        }
        for (field, _) in members {
            if !matches!(field, LAYER | LABEL | "name" | "uid" | "uid_numeric") {
                charge(budget, field.len().saturating_mul(2).saturating_add(32))?;
                row.unconverted
                    .push(format!("/{}", field.replace('~', "~0").replace('/', "~1")));
            }
        }
        Ok(row)
    }
}

impl Row {
    fn put(&mut self, source: &'static str, target: &'static str, value: Value) {
        self.value.insert(target.into(), value);
        self.fields.push((source, target));
    }
}

fn text<'a>(node: RawNode<'a>, field: &str) -> Result<Option<&'a str>, Refusal> {
    node.get(field)
        .map(|value| value.string().ok_or(Refusal::SourceValue))
        .transpose()
}

fn charge(budget: &mut usize, amount: usize) -> Result<(), Refusal> {
    *budget = budget.checked_sub(amount).ok_or(Refusal::OutputLimit)?;
    Ok(())
}

fn invalid() -> Error {
    Error::Invalid("Unexpected reported analytic sensor declaration or source shape".into())
}
