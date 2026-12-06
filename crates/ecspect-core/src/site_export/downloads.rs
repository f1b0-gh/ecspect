//! One exact source tree per audited snapshot, published as ordinary OKF assets.
use super::{escape, invalid, page};
use crate::{Error, snapshot::Snapshot};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::Path};

pub(super) fn link(name: &str) -> String {
    let mut encoded = String::from("sources/");
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || b"/._-".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

pub(super) fn append(
    snapshot: &Snapshot,
    pages: &mut BTreeMap<String, String>,
) -> Result<(), Error> {
    let mut body = format!(
        "[Catalogue](index.md)\n\nSources Nickel exactes du catalogue audité : `{}`. \
         Chaque fichier est publié une seule fois, avec ses chemins d’import relatifs. \
         Un module téléchargé séparément nécessite aussi ses imports.\n\n\
         {} fichiers, {} octets.\n\n\
         ## Exports optionnels\n\n\
         Une définition développée peut être produite avec \
         `ecspect export-yaml CHEMIN.ncl [membre]`. \
         Un schéma de validation se produit avec \
         `ecspect export-json-schema RACINE SELECTION.json` : la sélection précise \
         la définition, l’activité et les profils applicables. \
         La validation native reste nécessaire pour les contraintes relationnelles. \
         Aucun export structurel ne certifie la justesse sémantique d’une conversion.\n\n\
         ## Fichiers\n\n| Source Nickel | SHA-256 |\n| --- | --- |\n",
        snapshot.sha256,
        snapshot.files.len(),
        snapshot.bytes
    );
    for (name, hash) in &snapshot.files {
        if !name.ends_with(".ncl")
            || name.contains('\\')
            || name
                .split('/')
                .any(|part| part.is_empty() || part.starts_with('.'))
        {
            return Err(invalid(format!(
                "source cannot be published as an OKF asset: {name}"
            )));
        }
        body.push_str(&format!(
            "| [{}]({}) | `{}` |\n",
            escape(name),
            link(name),
            escape(hash)
        ));
    }
    pages.insert("sources.md".into(), page("Sources et exports", &body));
    Ok(())
}

pub(super) fn copy(
    root: &Path,
    snapshot: &Snapshot,
    output: &Path,
) -> Result<BTreeMap<String, String>, Error> {
    let mut files = BTreeMap::new();
    let mut bytes = 0_u64;
    for (name, expected) in &snapshot.files {
        let raw = fs::read(root.join(name))?;
        let actual: String = Sha256::digest(&raw)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        if &actual != expected {
            return Err(invalid(format!(
                "Nickel source changed before download publication: {name}"
            )));
        }
        bytes = bytes
            .checked_add(raw.len() as u64)
            .ok_or_else(|| invalid("source size overflow"))?;
        let published = format!("sources/{name}");
        let target = output.join("knowledge").join(&published);
        fs::create_dir_all(
            target
                .parent()
                .ok_or_else(|| invalid("missing source parent"))?,
        )?;
        fs::write(target, raw)?;
        files.insert(published, actual);
    }
    if bytes != snapshot.bytes {
        return Err(invalid("download bytes differ from source snapshot"));
    }
    Ok(files)
}
