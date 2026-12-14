//! Project one source-owned SMB DCE/RPC record without changing its interface owner.
use crate::{
    conversion::{
        Refusal,
        anchored_records::{
            RecordPair,
            integers::{self, AnchoredIntegerDecimal, AnchoredRecordInteger},
        },
    },
    raw_document::{Kind, RawNode},
};
use serde_json::{Map, Value};

const ROOT: (&str, &str) = ("/dce_rpc", "/event/ecspect/dce_rpc");
const INTERFACE: (&str, &str) = ("/dce_rpc/rpc_interface", "/event/ecspect/dce_rpc/interface");

pub(super) struct Projection {
    pub(super) value: Value,
    pub(super) fields: Vec<RecordPair>,
    pub(super) unconverted: Vec<String>,
}

pub(super) fn project(source: RawNode<'_>, budget: usize) -> Result<Option<Projection>, Refusal> {
    let Some(rpc) = source.get("dce_rpc") else {
        return Ok(None);
    };
    let interface = rpc.get("rpc_interface").ok_or(Refusal::SourceValue)?;
    let flags = rpc
        .get("flags")
        .and_then(RawNode::items)
        .ok_or(Refusal::SourceValue)?;
    let mut output = Output {
        remaining: budget,
        fields: Vec::new(),
        unconverted: Vec::new(),
    };
    let mut native = output.record(
        rpc,
        ROOT,
        &[("command", false), ("command_response", false)],
        &[("opnum", "opnum_decimal")],
        &["flags", "rpc_interface"],
    )?;
    let interface = output.record(
        interface,
        INTERFACE,
        &[("uuid", true), ("version", true)],
        &[
            ("ack_reason", "ack_reason_decimal"),
            ("ack_result", "ack_result_decimal"),
        ],
        &[],
    )?;
    let mut values = Vec::new();
    output.pair(ROOT, "flags")?;
    for (index, flag) in flags.enumerate() {
        let text = flag.string().ok_or(Refusal::SourceValue)?;
        output.charge(text.len().saturating_mul(6).saturating_add(32))?;
        output.pair(ROOT, &format!("flags/{index}"))?;
        values.push(Value::from(text));
    }
    native.insert("flags".into(), Value::Array(values));
    native.insert("interface".into(), Value::Object(interface));
    output.charge(INTERFACE.0.len() + INTERFACE.1.len() + 64)?;
    output.fields.push(RecordPair {
        source: INTERFACE.0.into(),
        target: INTERFACE.1.into(),
    });
    Ok(Some(Projection {
        value: Value::Object(native),
        fields: output.fields,
        unconverted: output.unconverted,
    }))
}

struct Output {
    remaining: usize,
    fields: Vec<RecordPair>,
    unconverted: Vec<String>,
}

impl Output {
    fn charge(&mut self, length: usize) -> Result<(), Refusal> {
        self.remaining = self
            .remaining
            .checked_sub(length)
            .ok_or(Refusal::OutputLimit)?;
        Ok(())
    }

    fn pair(&mut self, paths: (&str, &str), tail: &str) -> Result<(), Refusal> {
        self.charge(paths.0.len() + paths.1.len() + tail.len().saturating_mul(2) + 64)?;
        self.fields.push(RecordPair {
            source: format!("{}/{tail}", paths.0),
            target: format!("{}/{tail}", paths.1),
        });
        Ok(())
    }

    fn record(
        &mut self,
        node: RawNode<'_>,
        paths: (&str, &str),
        text: &[(&str, bool)],
        numbers: &[(&str, &str)],
        nested: &[&str],
    ) -> Result<Map<String, Value>, Refusal> {
        if node.kind() != Kind::Object {
            return Err(Refusal::SourceValue);
        }
        let mut values = Map::new();
        for &(name, required) in text {
            match node.get(name) {
                Some(value) => {
                    let value = value.string().ok_or(Refusal::SourceValue)?;
                    self.charge(value.len().saturating_mul(6).saturating_add(32))?;
                    self.pair(paths, name)?;
                    values.insert(name.into(), Value::from(value));
                }
                None if required => return Err(Refusal::SourceValue),
                None => {}
            }
        }
        for &(name, decimal) in numbers {
            let rule = AnchoredRecordInteger {
                source: name.into(),
                target: name.into(),
                integer_t: true,
                port_t: false,
                enum_codes: Vec::new(),
                nonnegative: false,
                decimal: Some(AnchoredIntegerDecimal {
                    target: decimal.into(),
                    max_bytes: 32_766,
                }),
            };
            integers::build(
                &rule,
                node,
                paths,
                (&mut values, &mut self.fields),
                &mut self.remaining,
            )?;
        }
        let members = node.members().ok_or(Refusal::SourceValue)?;
        for (name, _) in members {
            if !nested.contains(&name)
                && !text.iter().any(|field| field.0 == name)
                && !numbers.iter().any(|field| field.0 == name)
            {
                self.charge(paths.0.len() + name.len().saturating_mul(2) + 32)?;
                let name = name.replace('~', "~0").replace('/', "~1");
                self.unconverted.push(format!("{}/{name}", paths.0));
            }
        }
        Ok(values)
    }
}

#[cfg(test)]
#[path = "reported_smb_dce_rpc_projection_tests.rs"]
mod tests;
