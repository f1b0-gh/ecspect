//! Exact decimal facts from original JSON number tokens, without binary rounding.
//!
//! Values retain a written coefficient and an arbitrary-width decimal scale.
//! Even a very large exponent never expands into a power-of-ten-sized value.
use num_bigint::{BigInt, BigUint, Sign};
use serde_json::value::RawValue;
use std::{
    cmp::Ordering,
    hash::{Hash, Hasher},
    sync::OnceLock,
};

/// A canonical mathematical decimal value, independent of its source spelling.
///
/// The original token remains the caller's responsibility. This type imposes no
/// finite binary-reader domain; it accepts every syntactically valid JSON number.
#[derive(Clone, Debug)]
pub struct ExactDecimal {
    negative: bool,
    digits: Box<str>,
    scale: BigInt,
    // Arithmetic is needed only by multipleOf. Reused schema divisors retain
    // their parsed coefficient; comparisons and bounded accessors never need it.
    coefficient: OnceLock<Option<BigUint>>,
}

impl ExactDecimal {
    /// Construct an exact signed integer without JSON encoding or parsing.
    pub fn from_i64(value: i64) -> Self {
        let mut exact = Self::from_u64(value.unsigned_abs());
        exact.negative = value < 0;
        exact
    }

    /// Construct an exact unsigned integer without binary floating-point rounding.
    pub fn from_u64(value: u64) -> Self {
        let text = value.to_string();
        let digits = if value == 0 {
            "0"
        } else {
            text.trim_end_matches('0')
        };
        Self {
            negative: false,
            digits: digits.into(),
            scale: BigInt::from(text.len() - digits.len()),
            coefficient: OnceLock::new(),
        }
    }

    /// Export an exact numeric token for generated metadata, not its source spelling.
    ///
    /// Bounded integers use ordinary decimal notation; other values retain a
    /// compact coefficient and exponent. No binary float conversion or expansion
    /// proportional to the exponent's magnitude is performed.
    ///
    /// # Errors
    /// Returns an error if the generated token cannot be represented as raw JSON.
    pub fn to_raw_json_number(&self) -> Result<Box<RawValue>, crate::Error> {
        let text = if let Some(value) = self.as_i64() {
            value.to_string()
        } else if let Some(value) = self.as_u64() {
            value.to_string()
        } else {
            self.canonical_token()
        };
        Ok(RawValue::from_string(text)?)
    }

    /// Versioned ASCII key whose binary lexical order is mathematical order.
    /// This is derived comparison data, never the original number spelling.
    /// Compare only keys produced by this format, without locale/case folding.
    /// No decimal power is expanded. Work and storage follow written digits.
    ///
    /// Returns None if the key exceeds max_bytes or allocation/length conversion
    /// fails. The adjusted exponent's temporary decimal string is separate from
    /// the output bound, so this is not a combined working-memory limit.
    pub fn order_key(&self, max_bytes: usize) -> Option<String> {
        if self.is_zero() {
            return (max_bytes >= 3).then(|| "d11".to_owned());
        }
        // Values sharing adjusted exponent compare by their normalized digits,
        // with virtual trailing zeros. A low terminator handles prefix digits.
        let adjusted = (&self.scale + BigInt::from(self.digits.len())).to_string();
        let exponent_negative = adjusted.starts_with('-');
        let magnitude = adjusted.strip_prefix('-').unwrap_or(&adjusted);
        let width = u64::try_from(magnitude.len()).ok()?;
        let length = 3_usize
            .checked_add(1 + 16 + 1)?
            .checked_add(magnitude.len())?
            .checked_add(self.digits.len())?;
        if length > max_bytes {
            return None;
        }
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(length).ok()?;
        bytes.extend_from_slice(if self.negative { b"d10" } else { b"d12" });
        bytes.push(if exponent_negative { b'0' } else { b'1' });
        // Fixed-width length first permits arbitrary-width exponent magnitudes.
        let length_key = if exponent_negative {
            u64::MAX - width
        } else {
            width
        };
        bytes.extend_from_slice(format!("{length_key:016x}").as_bytes());
        for byte in magnitude.bytes() {
            bytes.push(if exponent_negative {
                b'9' - (byte - b'0')
            } else {
                byte
            });
        }
        bytes.extend_from_slice(self.digits.as_bytes());
        bytes.push(b'!');
        if self.negative {
            // Reflect the printable alphabet !..f to reverse the entire
            // magnitude order, including its coefficient terminator.
            for byte in bytes.iter_mut().skip(3) {
                *byte = 135_u8.checked_sub(*byte)?;
            }
        }
        String::from_utf8(bytes).ok()
    }

    /// Stable exact mathematical spelling for comparison keys, never the original
    /// evidence token. Zero is `0`; nonzero values use a normalized coefficient
    /// and decimal exponent. Even enormous exponents are not expanded into zeros.
    pub fn canonical_token(&self) -> String {
        if self.is_zero() {
            "0".into()
        } else {
            format!(
                "{}{}e{}",
                if self.negative { "-" } else { "" },
                self.digits,
                self.scale
            )
        }
    }
    /// Select a number from an already syntax-checked raw JSON value.
    pub fn from_raw_number(raw: &RawValue) -> Option<Self> {
        let text = raw.get();
        if !matches!(text.as_bytes().first(), Some(b'-' | b'0'..=b'9')) {
            return None;
        }
        let negative = text.starts_with('-');
        let unsigned = text.strip_prefix('-').unwrap_or(text);
        let (mantissa, exponent) = unsigned.split_once(['e', 'E']).unwrap_or((unsigned, "0"));
        let fraction = mantissa.split_once('.').map_or(0, |(_, tail)| tail.len());
        let digits: String = mantissa
            .bytes()
            .filter(|b| *b != b'.')
            .map(char::from)
            .collect();
        let significant = digits.trim_start_matches('0');
        if significant.is_empty() {
            return Some(Self {
                negative: false,
                digits: "0".into(),
                scale: BigInt::from(0),
                coefficient: OnceLock::new(),
            });
        }
        let trimmed = significant.trim_end_matches('0');
        let zeros = significant.len() - trimmed.len();
        let scale = exponent.parse::<BigInt>().ok()? - BigInt::from(fraction) + BigInt::from(zeros);
        Some(Self {
            negative,
            digits: trimmed.into(),
            scale,
            coefficient: OnceLock::new(),
        })
    }

    /// Whether the original value is mathematically integral.
    pub fn is_integer(&self) -> bool {
        self.is_zero() || self.scale.sign() != Sign::Minus
    }

    /// Canonical sign; every spelling of zero is nonnegative.
    pub(crate) fn is_negative(&self) -> bool {
        self.negative
    }

    /// Compare a Nickel rational to a decimal export without expanding its scale.
    pub(crate) fn equals_rational(
        &self,
        negative: bool,
        numerator: &str,
        denominator: &str,
    ) -> bool {
        let Some(denominator) = BigUint::parse_bytes(denominator.as_bytes(), 10) else {
            return false;
        };
        if denominator == BigUint::from(0_u8) {
            return false;
        }
        if self.is_zero() {
            return numerator == "0";
        }
        if self.negative != negative {
            return false;
        }
        let Some(coefficient) = self.coefficient() else {
            return false;
        };
        let product = (coefficient * denominator).to_string();
        let significant = product.trim_end_matches('0');
        let numerator_digits = numerator.trim_end_matches('0');
        significant == numerator_digits
            && &self.scale + BigInt::from(product.len() - significant.len())
                == BigInt::from(numerator.len() - numerator_digits.len())
    }

    /// Return the exact signed value only when it is an integer in i64's domain.
    pub fn as_i64(&self) -> Option<i64> {
        if self.negative {
            let magnitude = self.bounded_magnitude(1_u128 << 63)?;
            if magnitude == 1_u128 << 63 {
                Some(i64::MIN)
            } else {
                i64::try_from(magnitude).ok().map(|value| -value)
            }
        } else {
            i64::try_from(self.bounded_magnitude(i64::MAX as u128)?).ok()
        }
    }

    /// Return the exact unsigned value only when it is an integer in u64's domain.
    pub fn as_u64(&self) -> Option<u64> {
        if self.negative {
            return None;
        }
        u64::try_from(self.bounded_magnitude(u128::from(u64::MAX))?).ok()
    }

    /// Canonical integer text; refuse fractions or output exceeding the caller's bound.
    /// Convert the scale only to a bounded machine count, never a power of ten.
    pub(crate) fn integer_text(&self, max_bytes: usize) -> Option<String> {
        if !self.is_integer() {
            return None;
        }
        let zeros = usize::try_from(&self.scale).ok()?;
        let length = self
            .digits
            .len()
            .checked_add(zeros)?
            .checked_add(usize::from(self.negative))?;
        if length > max_bytes {
            return None;
        }
        let mut text = String::new();
        text.try_reserve_exact(length).ok()?;
        if self.negative {
            text.push('-');
        }
        text.push_str(&self.digits);
        text.extend(std::iter::repeat_n('0', zeros));
        Some(text)
    }

    /// Return the absolute integer value only when its magnitude fits u128.
    pub fn as_u128_magnitude(&self) -> Option<u128> {
        self.bounded_magnitude(u128::MAX)
    }

    /// Check a positive integral scale without binary rounding or exponent expansion.
    /// ECS currently uses integral scaling factors. Work is linear in written digits.
    pub(crate) fn scaled_integer_in_i64_range(&self, factor: u64) -> bool {
        if self.is_zero() || factor == 0 {
            return true;
        }
        let mut reversed = Vec::with_capacity(self.digits.len().saturating_add(20));
        let mut carry = 0_u128;
        for byte in self.digits.bytes().rev() {
            let product = u128::from(byte - b'0') * u128::from(factor) + carry;
            reversed.push(b'0' + (product % 10) as u8);
            carry = product / 10;
        }
        while carry > 0 {
            reversed.push(b'0' + (carry % 10) as u8);
            carry /= 10;
        }
        let zeros = reversed.iter().take_while(|byte| **byte == b'0').count();
        let digits: String = reversed[zeros..]
            .iter()
            .rev()
            .map(|byte| char::from(*byte))
            .collect();
        let scaled = Self {
            negative: self.negative,
            digits: digits.into(),
            scale: &self.scale + BigInt::from(zeros),
            coefficient: OnceLock::new(),
        };
        let boundary = Self {
            negative: self.negative,
            digits: if self.negative {
                "9223372036854775808"
            } else {
                "9223372036854775807"
            }
            .into(),
            scale: BigInt::from(0),
            coefficient: OnceLock::new(),
        };
        if self.negative {
            scaled >= boundary
        } else {
            scaled <= boundary
        }
    }

    /// Test exact divisibility by a positive decimal value.
    ///
    /// Zero and negative divisors return false defensively. Modular
    /// exponentiation keeps storage proportional to the written inputs.
    pub fn is_multiple_of(&self, positive_divisor: &Self) -> bool {
        if positive_divisor.negative || positive_divisor.is_zero() {
            return false;
        }
        if self.is_zero() {
            return true;
        }
        let delta = &self.scale - &positive_divisor.scale;
        // A normalized nonzero coefficient has no factor ten, so it cannot
        // cancel even one additional power of ten in the denominator.
        let Some(delta) = delta.to_biguint() else {
            return false;
        };
        let Some(divisor) = positive_divisor.coefficient() else {
            return false;
        };
        if *divisor == BigUint::from(1_u8) {
            return true;
        }
        let Some(coefficient) = self.coefficient() else {
            return false;
        };
        let remainder = coefficient % divisor;
        if remainder == BigUint::from(0_u8) {
            return true;
        }
        (remainder * BigUint::from(10_u8).modpow(&delta, divisor)) % divisor == BigUint::from(0_u8)
    }

    fn is_zero(&self) -> bool {
        &*self.digits == "0"
    }

    fn coefficient(&self) -> Option<&BigUint> {
        self.coefficient
            .get_or_init(|| BigUint::parse_bytes(self.digits.as_bytes(), 10))
            .as_ref()
    }

    fn bounded_magnitude(&self, limit: u128) -> Option<u128> {
        if self.is_zero() {
            return Some(0);
        }
        if !self.is_integer()
            || BigInt::from(self.digits.len()) + &self.scale > BigInt::from(limit.to_string().len())
        {
            return None;
        }
        // The magnitude-length check bounds both the coefficient and the scale
        // before any primitive conversion or power of ten is materialized.
        let scale = u32::try_from(&self.scale).ok()?;
        self.digits
            .parse::<u128>()
            .ok()?
            .checked_mul(10_u128.checked_pow(scale)?)
            .filter(|value| *value <= limit)
    }

    fn magnitude_cmp(&self, other: &Self) -> Ordering {
        let order = (BigInt::from(self.digits.len()) + &self.scale)
            .cmp(&(BigInt::from(other.digits.len()) + &other.scale));
        if order != Ordering::Equal {
            return order;
        }
        let width = self.digits.len().max(other.digits.len());
        self.digits
            .bytes()
            .chain(std::iter::repeat(b'0'))
            .take(width)
            .cmp(
                other
                    .digits
                    .bytes()
                    .chain(std::iter::repeat(b'0'))
                    .take(width),
            )
    }
}

impl PartialEq for ExactDecimal {
    fn eq(&self, other: &Self) -> bool {
        self.negative == other.negative && self.digits == other.digits && self.scale == other.scale
    }
}

impl Eq for ExactDecimal {}

impl Hash for ExactDecimal {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (&self.negative, &self.digits, &self.scale).hash(state);
    }
}

impl Ord for ExactDecimal {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.is_zero(), other.is_zero()) {
            (true, true) => return Ordering::Equal,
            (true, false) => {
                return if other.negative {
                    Ordering::Greater
                } else {
                    Ordering::Less
                };
            }
            (false, true) => {
                return if self.negative {
                    Ordering::Less
                } else {
                    Ordering::Greater
                };
            }
            (false, false) => {}
        }
        if self.negative != other.negative {
            return self.negative.cmp(&other.negative).reverse();
        }
        let magnitude = self.magnitude_cmp(other);
        if self.negative {
            magnitude.reverse()
        } else {
            magnitude
        }
    }
}

impl PartialOrd for ExactDecimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod scaled_range_tests {
    use super::ExactDecimal;
    use crate::Error;
    use serde_json::value::RawValue;

    #[test]
    fn scaled_range_uses_exact_decimal_bounds_without_expanding_exponents() -> Result<(), Error> {
        for (token, factor, expected) in [
            ("-9223372036854775.808", 1000, true),
            ("-9223372036854775.809", 1000, false),
            ("9223372036854775.807", 1000, true),
            ("9223372036854775.808", 1000, false),
            ("-9.223372036854775808e15", 1000, true),
            ("9.223372036854775808e15", 1000, false),
            ("3074457345618258602", 3, true),
            ("3074457345618258603", 3, false),
            ("-3074457345618258603", 3, false),
            ("0.5", u64::MAX, false),
            ("-0.5", u64::MAX, true),
            ("-0e10000000000000000000000", 1000, true),
            ("1e-10000000000000000000000", 1000, true),
            ("1e10000000000000000000000", 1000, false),
            ("-1e10000000000000000000000", 1000, false),
        ] {
            let raw: &RawValue = serde_json::from_str(token)?;
            let exact = ExactDecimal::from_raw_number(raw)
                .ok_or_else(|| Error::Invalid("number required".into()))?;
            assert_eq!(
                exact.scaled_integer_in_i64_range(factor),
                expected,
                "{token} * {factor}"
            );
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "json_schema_number_tests.rs"]
mod export_tests;
