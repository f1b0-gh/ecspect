//! Conservative text projections. Unsupported syntax is never returned as a parsed value.
use super::super::{HeaderPart, MailboxPart, SpfIdentity, ValueSelector};
use std::net::IpAddr;

type Result<T> = std::result::Result<T, &'static str>;

// Splitting respects quotes, quoted pairs and bounded comments. The same grammar
// protects semicolons in parameter values and commas in mailbox display names.
fn split(input: &str, separator: char) -> Result<Vec<&str>> {
    let (mut quote, mut escape, mut comments, mut start) = (false, false, 0usize, 0);
    let mut parts = Vec::new();
    for (i, c) in input.char_indices() {
        if escape {
            escape = false;
            continue;
        }
        if c == '\\' && (quote || comments > 0) {
            escape = true;
            continue;
        }
        if comments > 0 {
            if c == '(' {
                comments += 1;
                if comments > 16 {
                    return Err("text_depth");
                }
            }
            if c == ')' {
                comments -= 1;
            }
            continue;
        }
        if c == '"' {
            quote = !quote;
            continue;
        }
        if !quote {
            if c == '(' {
                comments = 1;
            } else if c == ')' {
                return Err("malformed_text");
            } else if c == separator || (separator == ' ' && c == '\t') {
                parts.push(&input[start..i]);
                start = i + c.len_utf8();
            }
        }
    }
    if quote || escape || comments > 0 {
        return Err("malformed_text");
    }
    parts.push(&input[start..]);
    Ok(parts)
}

fn uncomment(input: &str) -> Result<String> {
    split(input, '\0')?;
    let (mut quote, mut escape, mut depth) = (false, false, 0);
    let mut out = String::new();
    for c in input.chars() {
        if escape {
            if depth == 0 {
                out.push(c);
            }
            escape = false;
            continue;
        }
        if c == '\\' && (quote || depth > 0) {
            if depth == 0 {
                out.push(c);
            }
            escape = true;
            continue;
        }
        if depth > 0 {
            if c == '(' {
                depth += 1;
            }
            if c == ')' {
                depth -= 1;
            }
            continue;
        }
        if c == '"' {
            quote = !quote;
            out.push(c);
        } else if c == '(' && !quote {
            depth = 1;
            out.push(' ');
        } else {
            out.push(c);
        }
    }
    Ok(out)
}
fn unquote(input: &str) -> Result<String> {
    let input = input.trim();
    if !input.starts_with('"') {
        return if input.contains('"') {
            Err("malformed_text")
        } else {
            Ok(input.into())
        };
    }
    if input.len() < 2 || !input.ends_with('"') {
        return Err("malformed_text");
    }
    let mut result = String::new();
    let mut escape = false;
    for c in input[1..input.len() - 1].chars() {
        if escape {
            result.push(c);
            escape = false;
        } else if c == '\\' {
            escape = true;
        } else if c == '"' || c == '\r' || c == '\n' {
            return Err("malformed_text");
        } else {
            result.push(c);
        }
    }
    if escape {
        return Err("malformed_text");
    }
    Ok(result)
}
fn token(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
}
fn headers(input: &str) -> Result<Vec<(String, String)>> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut ended = false;
    for raw in input.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if line.contains('\r') || line.chars().any(|c| c.is_control() && c != '\t') {
            return Err("malformed_header");
        }
        if line.is_empty() {
            ended = true;
            continue;
        }
        if ended {
            return Err("header_body_not_supported");
        }
        if line.starts_with([' ', '\t']) {
            let (_, value) = out.last_mut().ok_or("malformed_header")?;
            value.push(' ');
            value.push_str(line.trim());
        } else {
            let (name, value) = line.split_once(':').ok_or("malformed_header")?;
            if !token(name) {
                return Err("malformed_header");
            }
            out.push((name.into(), value.trim().into()));
        }
    }
    Ok(out)
}
fn mailbox(input: &str, part: MailboxPart) -> Result<Option<String>> {
    if input.chars().any(char::is_control) {
        return Err("malformed_mailbox");
    }
    let input = uncomment(input)?;
    let input = input.trim();
    if split(input, ',')?.len() != 1 || split(input, ';')?.len() != 1 {
        return Err("mailbox_list_not_supported");
    }
    let pieces = split(input, '<')?;
    let (address, display) = match pieces.as_slice() {
        [address] => (*address, None),
        [display, address] if address.ends_with('>') => {
            (&address[..address.len() - 1], Some(unquote(display)?))
        }
        _ => return Err("malformed_mailbox"),
    };
    let address = address.trim();
    let parts = split(address, '@')?;
    let [local, domain] = parts.as_slice() else {
        return Err("malformed_mailbox");
    };
    if local.is_empty()
        || domain.is_empty()
        || domain
            .chars()
            .any(|c| c.is_whitespace() || "<>,;\"".contains(c))
        || (!local.starts_with('"')
            && local
                .chars()
                .any(|c| c.is_whitespace() || "<>:,;".contains(c)))
    {
        return Err("malformed_mailbox");
    }
    if local.starts_with('"') {
        unquote(local)?;
    }
    Ok(match part {
        MailboxPart::Address => Some(address.into()),
        MailboxPart::DisplayName => display.filter(|s| !s.is_empty()),
    })
}
fn message_ids(input: &str) -> Result<Vec<String>> {
    let cleaned = uncomment(input)?;
    let mut rest = cleaned.trim();
    let mut out = Vec::new();
    while !rest.is_empty() {
        let body = rest.strip_prefix('<').ok_or("malformed_message_id")?;
        let end = body.find('>').ok_or("malformed_message_id")?;
        let value = &body[..end];
        let (local, domain) = value.split_once('@').ok_or("malformed_message_id")?;
        if local.is_empty()
            || domain.is_empty()
            || domain.contains('@')
            || value.chars().any(|c| c.is_whitespace() || "<>".contains(c))
        {
            return Err("malformed_message_id");
        }
        out.push(format!("<{value}>"));
        rest = body[end + 1..].trim();
    }
    Ok(out)
}

/// The token identifies a parsed occurrence, independently of the requested part.
pub(super) fn project(selector: &ValueSelector, input: &str) -> Result<Vec<(String, String)>> {
    if let ValueSelector::Mailbox { part } = selector {
        return Ok(mailbox(input, *part)?
            .into_iter()
            .map(|v| (v, "mailbox:0".into()))
            .collect());
    }
    let mut out = Vec::new();
    for (index, (name, value)) in headers(input)?.into_iter().enumerate() {
        let mut values = Vec::new();
        match selector {
            ValueSelector::Header {
                name: expected,
                part,
            } if name.eq_ignore_ascii_case(expected) => match part {
                HeaderPart::Text => values.push(value),
                HeaderPart::MessageIds => values = message_ids(&value)?,
                HeaderPart::IpLiteral => {
                    let literal = value
                        .trim()
                        .strip_prefix('[')
                        .and_then(|s| s.strip_suffix(']'))
                        .unwrap_or(value.trim());
                    let literal = literal.strip_prefix("IPv6:").unwrap_or(literal);
                    if literal.parse::<IpAddr>().is_err() {
                        return Err("invalid_ip_literal");
                    }
                    values.push(literal.into());
                }
            },
            ValueSelector::HeaderParameter {
                name: expected,
                parameter,
            } if name.eq_ignore_ascii_case(expected) => {
                for segment in split(&value, ';')? {
                    if let Some((key, value)) = segment.trim().split_once('=')
                        && key.trim().eq_ignore_ascii_case(parameter)
                    {
                        values.push(unquote(value)?);
                    }
                }
            }
            ValueSelector::SpfIdentity { identity }
                if name.eq_ignore_ascii_case("Authentication-Results") =>
            {
                let wanted = match identity {
                    SpfIdentity::MailFrom => "smtp.mailfrom",
                    SpfIdentity::Helo => "smtp.helo",
                };
                for clause in split(&value, ';')?.into_iter().skip(1) {
                    let cleaned = uncomment(clause)?;
                    let words = split(cleaned.trim(), ' ')?;
                    let mut words = words.into_iter().filter(|v| !v.is_empty());
                    let Some(method) = words.next() else {
                        continue;
                    };
                    if !method
                        .split_once('=')
                        .is_some_and(|(m, v)| m.eq_ignore_ascii_case("spf") && !v.is_empty())
                    {
                        continue;
                    }
                    for property in words {
                        if let Some((key, value)) = property.split_once('=')
                            && key.eq_ignore_ascii_case(wanted)
                        {
                            values.push(unquote(value)?);
                        }
                    }
                }
            }
            _ => {}
        }
        for (part, value) in values.into_iter().enumerate() {
            out.push((value, format!("header:{index}:{part}")));
        }
    }
    Ok(out)
}
