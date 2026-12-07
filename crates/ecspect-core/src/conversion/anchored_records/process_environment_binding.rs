//! Preserve ordered reported environment bindings and their separator ordinals.
use crate::{conversion::Refusal, raw_document::RawNode};

const MAX_BINDINGS: usize = 4096;

pub(crate) struct EncodedEnvironment {
    pub(crate) bindings: Vec<String>,
    pub(crate) separator_ordinals: Vec<u64>,
    pub(crate) charged_bytes: usize,
}

pub(crate) fn encode(source: RawNode<'_>, max_bytes: usize) -> Result<EncodedEnvironment, Refusal> {
    let members = source.items().ok_or(Refusal::SourceValue)?;
    if members.len() > MAX_BINDINGS {
        return Err(Refusal::OutputLimit);
    }
    let mut result = EncodedEnvironment {
        bindings: Vec::new(),
        separator_ordinals: Vec::new(),
        charged_bytes: 0,
    };
    for member in members {
        let fields = member.members().ok_or(Refusal::SourceValue)?;
        if fields.count() != 2 {
            return Err(Refusal::SourceValue);
        }
        let name = member
            .get("name")
            .and_then(RawNode::string)
            .ok_or(Refusal::SourceValue)?;
        let value = member
            .get("value")
            .and_then(RawNode::string)
            .ok_or(Refusal::SourceValue)?;
        let bytes = name.len().saturating_add(value.len()).saturating_add(1);
        result.charged_bytes = result
            .charged_bytes
            .saturating_add(bytes.saturating_add(128));
        if result.charged_bytes > max_bytes {
            return Err(Refusal::OutputLimit);
        }
        let mut binding = String::with_capacity(bytes);
        binding.push_str(name);
        binding.push('=');
        binding.push_str(value);
        result.bindings.push(binding);
        result
            .separator_ordinals
            .push(name.bytes().filter(|byte| *byte == b'=').count() as u64);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Error, raw_document::RawDocument};

    #[test]
    fn preserves_exact_pairs_order_duplicates_and_empty_collection() -> Result<(), Error> {
        let raw = RawDocument::parse(
            br#"[{"name":"=A=","value":"B==C"},{"name":"D","value":""},{"name":"=A=","value":"B==C"},{"name":"","value":"="}]"#,
        )?;
        let result = encode(raw.root(), 2048)
            .map_err(|why| Error::Invalid(format!("Environment fixture refused: {why:?}")))?;
        assert_eq!(result.bindings, ["=A==B==C", "D=", "=A==B==C", "=="]);
        assert_eq!(result.separator_ordinals, [2, 0, 2, 0]);
        for ((binding, ordinal), expected) in result
            .bindings
            .iter()
            .zip(result.separator_ordinals)
            .zip([("=A=", "B==C"), ("D", ""), ("=A=", "B==C"), ("", "=")])
        {
            let (separator, _) = binding
                .match_indices('=')
                .nth(ordinal as usize)
                .ok_or_else(|| Error::Invalid("Missing environment separator".into()))?;
            assert_eq!((&binding[..separator], &binding[separator + 1..]), expected);
        }
        let raw = RawDocument::parse(b"[]")?;
        let empty = encode(raw.root(), 0)
            .map_err(|why| Error::Invalid(format!("Empty environment refused: {why:?}")))?;
        assert!(empty.bindings.is_empty() && empty.separator_ordinals.is_empty());
        Ok(())
    }

    #[test]
    fn refuses_invalid_members_and_exhausted_budget() -> Result<(), Error> {
        for raw in [
            "null",
            r#"[{"name":"A"}]"#,
            r#"[{"name":"A","value":7}]"#,
            r#"[{"name":"A","value":"B"},{"name":"C","value":"D","extra":0}]"#,
        ] {
            let document = RawDocument::parse(raw.as_bytes())?;
            assert!(matches!(
                encode(document.root(), 2048),
                Err(Refusal::SourceValue)
            ));
        }
        let raw = RawDocument::parse(br#"[{"name":"A","value":"B"}]"#)?;
        assert!(matches!(encode(raw.root(), 130), Err(Refusal::OutputLimit)));
        assert!(encode(raw.root(), 131).is_ok());
        Ok(())
    }
}
