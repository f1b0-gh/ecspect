//! Check the exporter and JSON reader against Nickel's exact rational values.
//! Export visibility remains Nickel's responsibility; inspect only emitted keys.
use crate::{Error, json_number::ExactDecimal};
use nickel_lang::Expr;
use serde_json::{Value, value::RawValue};

pub(crate) fn check(source: &Expr, exported: &Value) -> Result<(), Error> {
    let mut pending = vec![(source.clone(), exported, String::new())];
    while let Some((source, exported, path)) = pending.pop() {
        let invalid = || Error::Invalid(format!("numeric precision cannot be preserved at {path}"));
        match exported {
            Value::Number(value) => {
                let number = source.as_number().ok_or_else(invalid)?;
                // Most catalogue values are small integers. Avoid bigint parsing
                // for these without allowing float-based integer coercion.
                if let (Some(a), Some(b)) = (number.as_i64(), value.as_i64())
                    && a == b
                {
                    continue;
                }
                let token = value.to_string();
                let raw: &RawValue = serde_json::from_str(&token)?;
                let exact = ExactDecimal::from_raw_number(raw).ok_or_else(invalid)?;
                let (numerator, denominator) = number.as_rational();
                // Nickel's rational accessor returns unsigned magnitudes. Its
                // nearest float preserves the sign even for overflow/underflow.
                if !exact.equals_rational(
                    number.as_f64().is_sign_negative(),
                    &numerator,
                    &denominator,
                ) {
                    return Err(invalid());
                }
            }
            Value::Object(values) => {
                let record = source.as_record().ok_or_else(invalid)?;
                let mut seen = 0;
                for (name, child) in record.iter() {
                    if let Some(value) = values.get(name) {
                        let child = child.ok_or_else(invalid)?;
                        let key = name.replace('~', "~0").replace('/', "~1");
                        pending.push((child, value, format!("{path}/{key}")));
                        seen += 1;
                    }
                }
                if seen != values.len() {
                    return Err(invalid());
                }
            }
            Value::Array(values) => {
                let array = source.as_array().ok_or_else(invalid)?;
                if array.len() != values.len() {
                    return Err(invalid());
                }
                for (i, (child, value)) in array.iter().zip(values).enumerate() {
                    pending.push((child, value, format!("{path}/{i}")));
                }
            }
            _ => {}
        }
    }
    Ok(())
}
