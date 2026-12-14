//! Exact temporal values; semantic source/target authority belongs to the binding.

use chrono::{DateTime, Datelike, SecondsFormat, Utc};
use std::fmt;

/// A value refusal, before any target document is modified.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    SourceType,
    Syntax,
    MissingOffset,
    UnknownOffset,
    LeapSecond,
    Precision,
    Range,
    Conflict,
    NegativeDuration,
    DurationOverflow,
    WindowOrder,
    WindowDuration,
    Parse(chrono::ParseError),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::SourceType => "expected exact signed integer epoch/duration or textual datetime",
            Self::Syntax => "expected bounded RFC 3339 timestamp",
            Self::MissingOffset => "timestamp requires an explicit UTC offset",
            Self::UnknownOffset => "unknown UTC offset cannot establish an instant",
            Self::LeapSecond => "leap second is outside this conversion's epoch domain",
            Self::Precision => "timestamp is not exactly representable in milliseconds",
            Self::Range => "timestamp is outside UTC years 0001 through 9999",
            Self::Conflict => "epoch and textual timestamps disagree",
            Self::NegativeDuration => "duration must be nonnegative",
            Self::DurationOverflow => "duration does not fit signed 64-bit nanoseconds",
            Self::WindowOrder => "temporal window ends before it starts",
            Self::WindowDuration => "duration differs from the temporal window",
            Self::Parse(_) => "invalid timestamp calendar or offset",
        })
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Parse(source) => Some(source),
            _ => None,
        }
    }
}

fn in_range(value: DateTime<Utc>) -> Result<DateTime<Utc>, Error> {
    if !(1..=9999).contains(&value.year()) {
        return Err(Error::Range);
    }
    Ok(value)
}

fn from_text(text: &str) -> Result<DateTime<Utc>, Error> {
    // Check the full fraction before Chrono can truncate subnanosecond digits.
    // This grammar also excludes Chrono's accepted space separator.
    if !text.is_ascii()
        || !(19..=64).contains(&text.len())
        || !text.bytes().take(19).enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            10 => matches!(b, b'T' | b't'),
            13 | 16 => b == b':',
            _ => b.is_ascii_digit(),
        })
    {
        return Err(Error::Syntax);
    }
    let tail = text.get(19..).ok_or(Error::Syntax)?;
    let (fraction, offset) = if let Some(digits) = tail.strip_prefix('.') {
        let count = digits.bytes().take_while(u8::is_ascii_digit).count();
        if count == 0 {
            return Err(Error::Syntax);
        }
        digits.split_at(count)
    } else {
        ("", tail)
    };
    if offset.is_empty() {
        return Err(Error::MissingOffset);
    }
    if offset == "-00:00" {
        return Err(Error::UnknownOffset);
    }
    if !matches!(offset, "Z" | "z")
        && !(offset.len() == 6
            && offset.bytes().enumerate().all(|(i, b)| match i {
                0 => matches!(b, b'+' | b'-'),
                3 => b == b':',
                _ => b.is_ascii_digit(),
            }))
    {
        return Err(Error::Syntax);
    }
    if text.get(17..19) == Some("60") {
        return Err(Error::LeapSecond);
    }
    if text.starts_with("0000-") {
        return Err(Error::Range);
    }
    if fraction.trim_end_matches('0').len() > 3 {
        return Err(Error::Precision);
    }
    in_range(
        DateTime::parse_from_rfc3339(text)
            .map_err(Error::Parse)?
            .with_timezone(&Utc),
    )
}

/// Resolve independently optional epoch milliseconds and RFC 3339 text.
pub(crate) fn text_epoch_millis(text: &str) -> Result<i64, Error> {
    Ok(from_text(text)?.timestamp_millis())
}

/// Resolve independently optional epoch milliseconds and RFC 3339 text.
/// Both present must agree exactly; no default instant or timezone is invented.
/// The result is UTC with exactly three fractional digits. Nonzero submillisecond
/// precision, leap seconds, unknown offsets and years outside 0001–9999 refuse.
pub fn timestamp_millis(epoch: Option<i64>, text: Option<&str>) -> Result<Option<String>, Error> {
    let epoch = epoch
        .map(|value| {
            DateTime::from_timestamp_millis(value)
                .ok_or(Error::Range)
                .and_then(in_range)
        })
        .transpose()?;
    let text = text.map(from_text).transpose()?;
    if let (Some(epoch), Some(text)) = (epoch, text)
        && epoch != text
    {
        return Err(Error::Conflict);
    }
    Ok(epoch
        .or(text)
        .map(|value| value.to_rfc3339_opts(SecondsFormat::Millis, true)))
}

/// Scale a source duration explicitly declared in milliseconds, without wrapping.
/// Its meaning and suitability for an ECS destination remain binding decisions.
pub fn duration_nanos(value: i64) -> Result<i64, Error> {
    if value < 0 {
        return Err(Error::NegativeDuration);
    }
    value.checked_mul(1_000_000).ok_or(Error::DurationOverflow)
}

/// Check only supplied projected ECS facts; never infer a missing boundary or duration.
/// The dates have the same exact millisecond domain as `timestamp_millis`.
pub(super) fn window_nanos(
    start: Option<&str>,
    end: Option<&str>,
    duration: Option<i64>,
) -> Result<(), Error> {
    let (Some(start), Some(end)) = (start, end) else {
        return Ok(());
    };
    let start = from_text(start)?.timestamp_millis();
    let end = from_text(end)?.timestamp_millis();
    if end < start {
        return Err(Error::WindowOrder);
    }
    if let Some(duration) = duration {
        // A valid date range can exceed i64 nanoseconds. Keep its difference wide;
        // it may be admitted without duration, but must never wrap into a match.
        let elapsed = i128::from(end)
            .checked_sub(i128::from(start))
            .and_then(|value| value.checked_mul(1_000_000))
            .ok_or(Error::DurationOverflow)?;
        if elapsed != i128::from(duration) {
            return Err(Error::WindowDuration);
        }
    }
    Ok(())
}

/// Read optional source leaves without treating null as absence or rounding JSON numbers.
pub fn timestamp_fields(
    epoch: Option<crate::raw_document::RawNode<'_>>,
    text: Option<crate::raw_document::RawNode<'_>>,
) -> Result<Option<String>, Error> {
    let epoch = epoch.map(exact_integer).transpose()?;
    let text = text
        .map(|v| v.string().ok_or(Error::SourceType))
        .transpose()?;
    timestamp_millis(epoch, text)
}

/// Read one explicitly present duration before exact unit conversion.
pub fn duration_field(value: crate::raw_document::RawNode<'_>) -> Result<i64, Error> {
    duration_nanos(exact_integer(value)?)
}

fn exact_integer(value: crate::raw_document::RawNode<'_>) -> Result<i64, Error> {
    value
        .number()
        .and_then(|n| n.as_i64())
        .ok_or(Error::SourceType)
}
