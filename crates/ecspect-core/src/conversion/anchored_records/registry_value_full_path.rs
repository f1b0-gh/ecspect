//! Compose the ECS path from the reported Windows Registry key and value name.

#[derive(Debug, PartialEq, Eq)]
pub(super) enum RegistryPathError {
    EmptyKey,
    OutputLimit,
}

pub(super) fn registry_value_full_path(
    key: &str,
    name: &str,
    max_bytes: usize,
) -> Result<String, RegistryPathError> {
    if key.is_empty() {
        return Err(RegistryPathError::EmptyKey);
    }
    let separator = if name.is_empty() || key.ends_with('\\') {
        ""
    } else {
        "\\"
    };
    let len = key
        .len()
        .checked_add(separator.len())
        .and_then(|len| len.checked_add(name.len()))
        .filter(|&len| len <= max_bytes)
        .ok_or(RegistryPathError::OutputLimit)?;
    let mut path = String::with_capacity(len);
    path.push_str(key);
    path.push_str(separator);
    path.push_str(name);
    Ok(path)
}

pub(super) const DEFAULT_MARKER: &str = "ecspect.target.registry.is_default_value";
pub(super) const DEFAULT_MARKER_POINTER: &str = "/ecspect/target/registry/is_default_value";

pub(super) fn mark_default(
    candidate: String,
    unnamed: bool,
    budget: &mut usize,
) -> Result<String, super::Refusal> {
    use super::{
        LocatedEdit, ObservationState, RawDocument, Refusal, Segment, charge, edit, observe,
    };

    let document = RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::Representation)?;
    let fields = ["ecspect", "target", "registry", "is_default_value"];
    let seen = observe(document.root(), &fields);
    match seen.observation.state {
        ObservationState::Present if seen.node.and_then(|node| node.boolean()) == Some(unnamed) => {
            return Ok(candidate);
        }
        ObservationState::Absent if !unnamed => return Ok(candidate),
        ObservationState::Absent => {}
        _ => return Err(Refusal::TargetConflict),
    }
    let marker = RawDocument::parse(b"true").map_err(|_| Refusal::Representation)?;
    let target = fields.map(Segment::Key);
    let rendered = edit::render_at(
        document.root(),
        &[LocatedEdit {
            value: marker.root(),
            target: &target,
        }],
    )
    .map_err(|_| Refusal::Representation)?
    .ok_or(Refusal::OutputLimit)?;
    charge(budget, rendered.len())?;
    Ok(rendered)
}

#[cfg(test)]
mod tests {
    use super::{RegistryPathError, registry_value_full_path};

    #[test]
    fn keeps_reported_spelling_and_the_empty_default_name() {
        for (key, name, expected) in [
            (r"HKLM\SoFTware", "Test", r"HKLM\SoFTware\Test"),
            ("HKLM\\SoFTware\\", "Test", r"HKLM\SoFTware\Test"),
            (r"HKLM\SoFTware", "", r"HKLM\SoFTware"),
            ("HKLM\\SoFTware\\", "", "HKLM\\SoFTware\\"),
            (r"HKCU\A", r"B\C", r"HKCU\A\B\C"),
        ] {
            assert_eq!(
                registry_value_full_path(key, name, expected.len()).as_deref(),
                Ok(expected)
            );
        }
    }

    #[test]
    fn counts_encoded_bytes_and_refuses_a_missing_key() {
        assert_eq!(
            registry_value_full_path("HKCU", "é", 6),
            Err(RegistryPathError::OutputLimit)
        );
        assert_eq!(
            registry_value_full_path("HKCU", "é", 7).as_deref(),
            Ok(r"HKCU\é")
        );
        assert_eq!(
            registry_value_full_path("", "Name", 64),
            Err(RegistryPathError::EmptyKey)
        );
    }
}
