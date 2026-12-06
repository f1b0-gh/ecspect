//! Package documentation is derived only from the SDK's verified composition.
use super::{correspondences::literal, escape, invalid, page};
use crate::{Error, packages::Composition};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const LIMITS: &str = "Une déclaration de dépréciation ne prouve ni conversion, ni équivalence sémantique, et n'autorise aucune suppression. Même une migration déclarée `identity` nécessite l'audit des données et une qualification explicite.";

pub(super) fn append(
    composition: Option<&Composition>,
    pages: &mut BTreeMap<String, String>,
) -> Result<Value, Error> {
    let mut packages = format!(
        "[Catalogue](index.md) · [Dépréciations custom → natif](deprecations.md)\n\n{LIMITS}\n\n"
    );
    let mut deprecations = format!("[Packages](packages.md)\n\n{LIMITS}\n\n");
    let summary = match composition {
        Some(composition) => {
            let fingerprint = composition.fingerprint()?;
            let context = format!(
                "Composition vérifiée : `{fingerprint}`.\n\nReçu source SHA-256 : `{}`.\n\nBase Nickel SHA-256 : `{}`.\n\nVersion du catalogue : `{}`.\n\n",
                composition.source_receipt_fingerprint(),
                composition.base_fingerprint(),
                escape(composition.catalogue_version())
            );
            packages.push_str(&context);
            packages
                .push_str("| Package | Version | Mainteneur | Avis |\n| --- | --- | --- | --- |\n");
            deprecations.push_str(&context);
            deprecations.push_str(
                "| Champ custom | Cible déclarée | Package | Depuis |\n| --- | --- | --- | --- |\n",
            );
            for package in composition.packages() {
                let path = format!("packages/{fingerprint}/{}.md", package.id);
                let count = composition
                    .deprecations()
                    .iter()
                    .filter(|advisory| advisory.package == package.id)
                    .count();
                packages.push_str(&format!(
                    "| [{}]({path}) | {} | {} | {count} |\n",
                    escape(&package.id),
                    escape(&package.version),
                    escape(&package.maintainer)
                ));
                let body = format!(
                    "[Packages](../../packages.md) · [Dépréciations](../../deprecations.md)\n\n{LIMITS}\n\n{context}{count} avis dans l'inventaire des dépréciations.\n\n## Identité du package\n\n{}",
                    literal(&serde_json::to_string_pretty(package)?)
                );
                pages.insert(path, page(&format!("Package {}", package.id), &body));
            }
            for (index, advisory) in composition.deprecations().iter().enumerate() {
                let package = composition
                    .packages()
                    .iter()
                    .find(|package| package.id == advisory.package)
                    .ok_or_else(|| {
                        invalid("deprecation package absent from verified composition")
                    })?;
                let declaration = &advisory.declaration;
                let path = format!("deprecations/{fingerprint}/{index}.md");
                deprecations.push_str(&format!(
                    "| [{}]({path}) | {} | {} | {} |\n",
                    escape(&declaration.field),
                    escape(&declaration.replacement),
                    escape(&package.id),
                    escape(&declaration.since)
                ));
                let details = json!({"package":package,"declaration":declaration});
                let body = format!(
                    "[Packages](../../packages.md) · [Dépréciations](../../deprecations.md) · [Package {}](../../packages/{fingerprint}/{}.md)\n\n{LIMITS}\n\n{context}## Déclaration et provenance exactes\n\n{}",
                    escape(&package.id),
                    package.id,
                    literal(&serde_json::to_string_pretty(&details)?)
                );
                pages.insert(
                    path,
                    page(&format!("Dépréciation {}", declaration.field), &body),
                );
            }
            json!({"status":"verified_composition","composition_sha256":fingerprint,
                "source_receipt_sha256":composition.source_receipt_fingerprint(),
                "base_sha256":composition.base_fingerprint(),
                "catalogue_version":composition.catalogue_version(),
                "count":composition.packages().len(),"deprecations":composition.deprecations().len()})
        }
        None => {
            packages.push_str("Aucune composition custom dans ce catalogue.\n\n| Package | Version | Mainteneur | Avis |\n| --- | --- | --- | --- |\n");
            deprecations.push_str("Aucune déclaration de package custom dans ce catalogue.\n\n| Champ custom | Cible déclarée | Package | Depuis |\n| --- | --- | --- | --- |\n");
            json!({"status":"no_composition","count":0,"deprecations":0})
        }
    };
    pages.insert("packages.md".into(), page("Packages custom", &packages));
    pages.insert(
        "deprecations.md".into(),
        page("Dépréciations custom → natif", &deprecations),
    );
    Ok(summary)
}
