//! Declare one reported HASSH role with its three existing native authorities.
use crate::{Error, conversion::RawFingerprintRule};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReportedHasshRule {
    pub source_field: String,
    pub target_path: String,
    pub target_object: String,
    pub fingerprint: RawFingerprintRule,
    pub meaning: String,
}

impl ReportedHasshRule {
    pub fn check(&self) -> Result<(), Error> {
        let role = match self.source_field.as_str() {
            "client_hassh" => "client",
            "server_hassh" => "server",
            _ => return Err(Error::Invalid("Unsupported SSH HASSH source role".into())),
        };
        let root = format!("event.ecspect.hassh_{role}");
        let hash = format!("{root}.fingerprint");
        let object = format!("objects/extensions/hassh_{role}");
        let fingerprint = &self.fingerprint;
        if self.target_path != format!("{root}.offered_algorithms")
            || self.target_object != object
            || fingerprint.source_field != "fingerprint"
            || fingerprint.source_object != "fingerprint"
            || fingerprint.target_path != format!("{hash}.value")
            || fingerprint.metadata_object != format!("{object}_fingerprint")
            || fingerprint.unmapped_object != format!("{object}_unmapped")
            || [&self.meaning, &fingerprint.meaning]
                .iter()
                .any(|value| value.trim().is_empty() || value.len() > 4096)
        {
            return Err(Error::Invalid(
                "SSH HASSH role and target owners disagree".into(),
            ));
        }
        for (_, label, component) in fingerprint.components() {
            let ids: BTreeSet<_> = component
                .known_values
                .iter()
                .map(|value| value.source_id)
                .collect();
            let names: BTreeSet<_> = component
                .known_values
                .iter()
                .map(|value| &value.target_value)
                .collect();
            if component.target_path != format!("{hash}.{label}")
                || component.target_label_path != format!("{hash}.unmapped.{label}_label")
                || component.target_unmapped_path != format!("{hash}.unmapped.{label}_code")
                || ids.is_empty()
                || ids.len() > 256
                || ids.len() != component.known_values.len()
                || names.len() != ids.len()
                || ids.contains(&0)
                || ids.contains(&99)
                || names.iter().any(|name| {
                    name.is_empty()
                        || name.len() > 128
                        || !name.bytes().all(|byte| {
                            byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_'
                        })
                })
            {
                return Err(Error::Invalid(
                    "Invalid SSH HASSH fingerprint component".into(),
                ));
            }
        }
        Ok(())
    }

    pub fn owner(&self, path: &str) -> Option<&str> {
        if path == self.target_path {
            Some(&self.target_object)
        } else if path == self.fingerprint.target_path {
            Some(&self.fingerprint.metadata_object)
        } else {
            self.fingerprint.owner(path)
        }
    }

    pub fn targets(&self) -> impl Iterator<Item = (&str, &str)> {
        std::iter::once((self.target_path.as_str(), "wildcard"))
            .chain(std::iter::once((
                self.fingerprint.target_path.as_str(),
                "keyword",
            )))
            .chain(
                self.fingerprint
                    .components()
                    .into_iter()
                    .flat_map(|(_, _, component)| component.targets()),
            )
    }
}
