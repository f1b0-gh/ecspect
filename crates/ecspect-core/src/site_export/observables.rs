//! Documentation from the same admitted registry as extraction, never a second catalogue.
use super::{array, count, escape, invalid, page, portable, text};
use crate::{
    Error,
    catalogue::{Catalogue, Kind},
    crosswalk, evaluate,
    model::observables::{
        AssociationRelation, ObservableCatalogue, StringComparison, ValueSelector,
    },
    observables::Registry,
    validation::selection::source_hash,
};
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

const LIMITS: &str = "Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.";
fn enum_text(value: &impl Serialize) -> Result<String, Error> {
    Ok(text(&serde_json::to_value(value)?)?.to_owned())
}
pub(super) fn field(path: &str, prefix: &str, available_fields: &BTreeSet<String>) -> String {
    if !available_fields.contains(path) {
        return escape(path);
    }
    let query: String = path
        .bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect();
    format!("[{}]({prefix}targets.md?field={query})", escape(path))
}
fn selector(value: &ValueSelector) -> Result<String, Error> {
    Ok(match value {
        ValueSelector::Header { name, part } => format!("En-tête {name} : {}", enum_text(part)?),
        ValueSelector::HeaderParameter { name, parameter } => {
            format!("Paramètre {parameter} de l'en-tête {name}")
        }
        ValueSelector::Mailbox { part } => format!("Boîte mail : {}", enum_text(part)?),
        ValueSelector::SpfIdentity { identity } => {
            format!("Identité SPF : {}", enum_text(identity)?)
        }
        ValueSelector::Reference {
            schema,
            binding,
            target,
        } => format!("Référence {binding} vers {target}, contexte {schema}"),
    })
}
fn note<'a>(value: &'a Value, key: &str) -> &'a str {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or("Non renseigné")
}

fn properties(value: &Value) -> Result<String, Error> {
    match value.get("ocsf_properties") {
        Some(value) => Ok(array(value)?
            .iter()
            .map(|value| Ok(escape(text(value)?)))
            .collect::<Result<Vec<_>, Error>>()?
            .join(", ")),
        None => Ok("Non renseigné".into()),
    }
}

pub(super) fn append(
    root: &Path,
    catalogue: &Catalogue,
    source: &Value,
    snapshot: &str,
    available_fields: &BTreeSet<String>,
    pages: &mut BTreeMap<String, String>,
) -> Result<Value, Error> {
    if catalogue.entry("observables").is_none() {
        if catalogue.entries().any(|e| e.kind == Kind::Observables) {
            return Err(invalid(
                "observable registry requires the explicit observables ID",
            ));
        }
        pages.insert(
            "observables.md".into(),
            page(
                "Observables",
                "[Catalogue](index.md)\n\nAucune déclaration d'observable dans ce catalogue.",
            ),
        );
        return Ok(json!({"available":false,"recipes":0,"ocsf_types":0}));
    }
    let registry = Registry::compile(catalogue).map_err(|e| invalid(e.to_string()))?;
    if registry.catalogue_fingerprint() != snapshot {
        return Err(invalid("observable registry differs from export snapshot"));
    }
    let declaration = catalogue.definition("observables")?;
    let origin = registry
        .sources()
        .iter()
        .find(|s| s.id == "observables")
        .ok_or_else(|| invalid("observable declaration provenance missing"))?;
    if source_hash(&declaration)? != origin.evaluated_sha256 {
        return Err(invalid(
            "observable documentation differs from admitted declaration",
        ));
    }
    let declarations: ObservableCatalogue = serde_json::from_value(declaration.clone())?;
    if !declarations
        .observables
        .keys()
        .eq(registry.plan().definitions().keys())
    {
        return Err(invalid(
            "observable documentation inventory differs from registry",
        ));
    }
    let mapping_path = root.join("correspondences/observables.ncl");
    let mappings = if mapping_path.exists() {
        Some(evaluate(&mapping_path, None)?)
    } else {
        None
    };
    let mut by_name = BTreeMap::new();
    let mut by_id = BTreeMap::new();
    let alignment = if let Some(mappings) = &mappings {
        let checked = crosswalk::observable_links(source, mappings, &declaration)?;
        if !array(&checked["diagnostics"])?.is_empty() {
            return Err(invalid(
                "observable correspondences differ from source or admitted recipes",
            ));
        }
        for row in array(&mappings["ecspect_to_ocsf"])? {
            by_name.insert(text(&row["ecspect_observable"])?, row);
        }
        for row in array(&mappings["ocsf_to_ecspect"])? {
            by_id.insert(count(&row["ocsf_type_id"])?, row);
        }
        Some(checked)
    } else {
        None
    };
    let provenance = format!(
        "Source Nickel : {}. Empreinte évaluée : `{}`. Registre SDK : `{}`. Catalogue : `{snapshot}`.",
        escape(&origin.module.to_string_lossy()),
        origin.evaluated_sha256,
        registry.fingerprint()
    );
    let mut index = format!(
        "[Catalogue](index.md) · [Champs](targets.md)\n\n{LIMITS}\n\n{} recettes.\n\n{provenance}\n\n",
        registry.plan().len()
    );
    if mappings.is_some() {
        index.push_str("[Correspondances inverses OCSF](observables-ocsf.md)\n\n");
    }
    index.push_str("| Observable | Nature | Rôle | Composants | Champs constitutifs | Description |\n| --- | --- | --- | --- | --- | --- |\n");
    let mut simple = 0;
    let mut composite = 0;
    let mut algorithms = 0;
    for (name, resolved) in registry.plan().definitions() {
        portable(name)?;
        let original = declarations
            .observables
            .get(name)
            .ok_or_else(|| invalid("missing admitted declaration"))?;
        let kind = if original.algorithm.is_some() {
            algorithms += 1;
            "Spécialisation d’algorithme"
        } else if original.required_observables.is_empty() {
            simple += 1;
            "Simple"
        } else {
            composite += 1;
            "Composite"
        };
        let components = original
            .required_observables
            .iter()
            .chain(&original.optional_observables)
            .map(|dependency| {
                if registry.plan().get(dependency).is_none() {
                    return Err(invalid("unadmitted observable dependency"));
                }
                Ok(format!(
                    "[{}](observables/{dependency}.md)",
                    escape(dependency)
                ))
            })
            .collect::<Result<Vec<_>, Error>>()?
            .join(", ");
        index.push_str(&format!(
            "| [{}](observables/{name}.md) | {kind} | {} | {} | {} | {} |\n",
            escape(name),
            escape(resolved.role().unwrap_or("—")),
            components,
            resolved
                .field_owners()
                .keys()
                .map(|s| escape(s))
                .collect::<Vec<_>>()
                .join(", "),
            escape(resolved.description())
        ));
        let mut body = format!(
            "[Observables](../observables.md) · [Catalogue](../index.md)\n\n{}\n\n**{kind}** · Rôle : {}.\n\n{LIMITS}\n\n",
            escape(resolved.description()),
            escape(resolved.role().unwrap_or("Non spécifié"))
        );
        if let Some(kind) = resolved.value_type() {
            body.push_str(&format!(
                "Type de valeur : {}.\n\n",
                escape(&enum_text(&kind)?)
            ));
        }
        if let Some(algorithm) = original.algorithm {
            body.push_str(&format!(
                "Algorithme : {}.\n\n",
                escape(&enum_text(&algorithm)?)
            ));
        }
        if !original.required_observables.is_empty() {
            body.push_str(
                "## Composants\n\n| Observable | Présence dans la composition |\n| --- | --- |\n",
            );
            for (dependencies, kind) in [
                (&original.required_observables, "Requis"),
                (&original.optional_observables, "Facultatif"),
            ] {
                for dependency in dependencies {
                    body.push_str(&format!(
                        "| [{}](../observables/{dependency}.md) | {kind} |\n",
                        escape(dependency)
                    ));
                }
            }
            body.push('\n');
        }
        body.push_str("## Champs et propriétaires\n\n| Champ | Propriétaire de l’occurrence | Lecture |\n| --- | --- | --- |\n");
        for (path, owner) in resolved.field_owners() {
            let selectors = resolved
                .selectors()
                .iter()
                .filter_map(|(component, items)| items.get(path).map(|s| (component, s)))
                .map(|(component, s)| Ok(format!("{} : {}", component, selector(s)?)))
                .collect::<Result<Vec<_>, Error>>()?;
            body.push_str(&format!(
                "| {} | {} | {} |\n",
                field(path, "../", available_fields),
                escape(owner),
                escape(&if selectors.is_empty() {
                    "Valeur du champ".into()
                } else {
                    selectors.join(" ; ")
                })
            ));
        }
        body.push_str("\n## Associations et occurrences\n\nLes alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.\n\n");
        for (index, association) in resolved.associations().iter().enumerate() {
            let relation = match association.relation {
                AssociationRelation::SameOccurrence => "Même occurrence",
                AssociationRelation::NetworkFlow => "Même flux réseau",
            };
            body.push_str(&format!("### Alternative {} — {relation}\n\n| Composant | Champ | Présence |\n| --- | --- | --- |\n",index+1));
            for (fields, presence) in [
                (&association.fields, "Requis"),
                (&association.optional_fields, "Facultatif"),
            ] {
                for (component, path) in fields {
                    body.push_str(&format!(
                        "| {} | {} | {presence} |\n",
                        escape(component),
                        field(path, "../", available_fields)
                    ));
                }
            }
            body.push('\n');
            if !association.conditions.is_empty() {
                body.push_str("Conditions :\n\n");
            }
            for condition in &association.conditions {
                let comparison = match condition.comparison {
                    StringComparison::Exact => "exacte",
                    StringComparison::AsciiCaseInsensitive => "ASCII sans casse",
                };
                body.push_str(&format!(
                    "- {} = {} ; comparaison {comparison}.\n",
                    field(&condition.field, "../", available_fields),
                    escape(&condition.equals)
                ));
            }
            if !association.context_fields.is_empty() {
                body.push_str("\nContexte déclaré :\n\n");
            }
            for context in &association.context_fields {
                let selection = context
                    .selector
                    .as_ref()
                    .map(selector)
                    .transpose()?
                    .unwrap_or_else(|| "Valeur du champ".into());
                body.push_str(&format!(
                    "- {} ; propriétaire {} ; {}.\n",
                    field(&context.path, "../", available_fields),
                    escape(&context.owner),
                    escape(&selection)
                ));
            }
            body.push('\n');
        }
        body.push_str("## Correspondances OCSF\n\nCes relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.\n\n");
        if let Some(row) = by_name.get(name.as_str()) {
            let links = array(&row["ocsf_correspondences"])?;
            if links.is_empty() {
                body.push_str(&format!(
                    "Aucune correspondance déclarée. Statut : {}. Motif : {}.\n\n",
                    escape(note(row, "status")),
                    escape(note(row, "exclusion_reason"))
                ));
            } else {
                body.push_str("| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |\n| --- | --- | --- | --- | --- |\n");
                for link in links {
                    let id = count(&link["ocsf_type_id"])?;
                    let forward = by_id
                        .get(&id)
                        .ok_or_else(|| invalid("missing reverse observable type"))?;
                    body.push_str(&format!(
                        "| [{id} — {}](../ocsf-observables/{id}.md) | {} | {} | {} | {} |\n",
                        escape(text(&forward["ocsf_caption"])?),
                        escape(note(link, "complete_equivalence")),
                        escape(note(link, "conditions_and_limits")),
                        escape(note(link, "excluded_scope")),
                        properties(link)?
                    ));
                }
                body.push('\n');
            }
        } else {
            body.push_str("Aucune table de correspondance fournie.\n\n");
        }
        body.push_str(&format!("## Provenance\n\n{provenance}\n"));
        pages.insert(
            format!("observables/{name}.md"),
            page(&format!("Observable : {name}"), &body),
        );
    }
    if mappings.is_some() {
        let mut reverse_index = String::from(
            "[Observables](observables.md)\n\nRelations déclarées ; aucune conversion complète déduite de ce tableau.\n\n| Type OCSF | Observables ECSpect |\n| --- | --- |\n",
        );
        for (id, row) in &by_id {
            let names = array(&row["ecspect_observables"])?;
            let links = names
                .iter()
                .map(|name| {
                    Ok(format!(
                        "[{}](observables/{}.md)",
                        escape(text(name)?),
                        text(name)?
                    ))
                })
                .collect::<Result<Vec<_>, Error>>()?;
            reverse_index.push_str(&format!(
                "| [{id} — {}](ocsf-observables/{id}.md) | {} |\n",
                escape(text(&row["ocsf_caption"])?),
                links.join(", ")
            ));
            let mut body = format!(
                "[Types OCSF](../observables-ocsf.md) · [Observables](../observables.md)\n\nRelation déclarée : {}. Résolution : {}.\n\n{LIMITS}\n\n",
                escape(note(row, "relation")),
                escape(note(row, "resolution"))
            );
            body.push_str(&format!(
                "## Définition et portée\n\n{}\n\nConditions et limites : {}\n\nExclusions : {}\n\nPropriétés OCSF : {}\n\n## Recettes ECSpect\n\n",
                escape(note(row, "ocsf_description")),
                escape(note(row, "conditions_and_limits")),
                escape(note(row, "excluded_scope")),
                properties(row)?
            ));
            if names.is_empty() {
                body.push_str("Aucun observable ECSpect déclaré pour ce type.\n\n");
            }
            for name in names {
                let name = text(name)?;
                body.push_str(&format!("- [{}](../observables/{name}.md)\n", escape(name)));
            }
            body.push_str(&format!(
                "\nSource : correspondences/observables.ncl (OCSF 1.9.0). Référence vérifiée : OCSF {}.\n\n{provenance}\n", text(&source["version"])?
            ));
            pages.insert(
                format!("ocsf-observables/{id}.md"),
                page(
                    &format!("Observable OCSF {id} : {}", text(&row["ocsf_caption"])?),
                    &body,
                ),
            );
        }
        pages.insert(
            "observables-ocsf.md".into(),
            page("Correspondances des observables OCSF", &reverse_index),
        );
    }
    pages.insert("observables.md".into(), page("Observables", &index));
    Ok(
        json!({"available":true,"recipes":registry.plan().len(),"simple":simple,"composite":composite,"algorithm_specializations":algorithms,
        "registry_fingerprint":registry.fingerprint(),"declaration":origin.as_ref(),"ocsf_types":by_id.len(),"alignment":alignment,
        "qualification":"admitted recipes and checked declared correspondences; not semantic conversion or historical search qualification"}),
    )
}
