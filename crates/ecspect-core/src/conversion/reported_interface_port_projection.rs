//! Render native slots after the route has established the source and target owners.
use crate::{Error, conversion::Refusal, raw_document::RawNode};
use serde_json::{Map, Value};

#[path = "reported_interface_open_ports.rs"]
mod open_ports;

pub(super) struct Slots {
    port: String,
    protocol_name: String,
    signed_protocol: String,
    decimal_protocol: String,
}

pub(super) struct Output {
    pub(super) values: Vec<Map<String, Value>>,
    pub(super) fields: Vec<(String, String)>,
    pub(super) unconverted: Vec<String>,
}

impl Slots {
    pub(super) fn compile(fields: Value) -> Result<Self, Error> {
        let port = &fields["port"];
        if port["minimum"].as_u64() != Some(0)
            || port["maximum"].as_u64() != Some(u64::from(u16::MAX))
            || port["required"].as_bool() != Some(true)
        {
            return Err(Error::Invalid("Unexpected source port domain".into()));
        }
        let names = [
            &port["target"],
            &fields["protocol_name"]["target"],
            &fields["protocol_num"]["signed_long"],
            &fields["protocol_num"]["exact_decimal"],
        ];
        let mut slots = Vec::new();
        for value in names {
            let slot = value
                .as_str()
                .filter(|text| {
                    !text.is_empty()
                        && text.len() <= 64
                        && text.bytes().all(|c| c.is_ascii_lowercase() || c == b'_')
                })
                .ok_or_else(|| Error::Invalid("Invalid native interface-port slot".into()))?;
            if slots.contains(&slot) {
                return Err(Error::Invalid(
                    "Overlapping native interface-port slots".into(),
                ));
            }
            slots.push(slot);
        }
        let [port, protocol_name, signed_protocol, decimal_protocol] = slots.as_slice() else {
            return Err(Error::Invalid(
                "Incomplete native interface-port slots".into(),
            ));
        };
        Ok(Self {
            port: (*port).into(),
            protocol_name: (*protocol_name).into(),
            signed_protocol: (*signed_protocol).into(),
            decimal_protocol: (*decimal_protocol).into(),
        })
    }

    pub(super) fn render(
        &self,
        owner: RawNode<'_>,
        source: &str,
        target: &str,
        budget: &mut usize,
    ) -> Result<Option<Output>, Refusal> {
        let Some(items) = open_ports::read(owner)? else {
            return Ok(None);
        };
        let mut remaining = *budget;
        charge(
            &mut remaining,
            source
                .len()
                .saturating_add(target.len())
                .saturating_add(160),
        )?;
        let source = format!("{source}/open_ports");
        let target = format!("{target}/open_ports");
        let mut fields = vec![(source.clone(), target.clone())];
        let mut values = Vec::new();
        let mut unconverted = Vec::new();
        for (index, item) in items.enumerate() {
            let item = item?;
            charge(
                &mut remaining,
                source
                    .len()
                    .saturating_add(target.len())
                    .saturating_add(192),
            )?;
            let from = format!("{source}/{index}");
            let to = format!("{target}/{index}");
            fields.push((from.clone(), to.clone()));
            let mut record = Map::new();
            let mut emit = |source_key: &str, slot: &str, value, budget: &mut usize| {
                charge(
                    budget,
                    from.len() + to.len() + source_key.len() + slot.len() * 2 + 96,
                )?;
                fields.push((format!("{from}/{source_key}"), format!("{to}/{slot}")));
                record.insert(slot.into(), value);
                Ok::<_, Refusal>(())
            };
            emit("port", &self.port, item.port.into(), &mut remaining)?;
            if let Some(name) = item.protocol_name {
                charge(&mut remaining, name.len().saturating_mul(6))?;
                emit(
                    "protocol_name",
                    &self.protocol_name,
                    name.into(),
                    &mut remaining,
                )?;
            }
            match item.protocol_num {
                None => {}
                Some(open_ports::ProtocolNumber::Signed(value)) => {
                    emit(
                        "protocol_num",
                        &self.signed_protocol,
                        value.into(),
                        &mut remaining,
                    )?;
                }
                Some(open_ports::ProtocolNumber::Exact(value)) => {
                    let decimal = value
                        .integer_text(remaining.min(32_766))
                        .ok_or(Refusal::OutputLimit)?;
                    charge(&mut remaining, decimal.len())?;
                    emit(
                        "protocol_num",
                        &self.decimal_protocol,
                        decimal.into(),
                        &mut remaining,
                    )?;
                }
            }
            for name in item.unconverted() {
                charge(
                    &mut remaining,
                    from.len() + name.len().saturating_mul(2) + 32,
                )?;
                unconverted.push(format!(
                    "{from}/{}",
                    name.replace('~', "~0").replace('/', "~1")
                ));
            }
            values.push(record);
        }
        *budget = remaining;
        Ok(Some(Output {
            values,
            fields,
            unconverted,
        }))
    }
}

fn charge(budget: &mut usize, amount: usize) -> Result<(), Refusal> {
    *budget = budget.checked_sub(amount).ok_or(Refusal::OutputLimit)?;
    Ok(())
}

#[cfg(test)]
#[path = "reported_interface_port_projection_tests.rs"]
mod tests;
