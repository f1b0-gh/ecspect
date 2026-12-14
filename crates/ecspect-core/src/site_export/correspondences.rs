//! Source/audit-bound details, including resolved review rows and literal facts.
use super::{count, escape, invalid, observables, page, portable, text};
use crate::Error;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn verified(row: &Value) -> bool {
    row["delivery_in_scope"] == true
        && row["in_scope"] == true
        && row["group_verified"] == true
        && row["path_verified"] == true
}
fn state(row: &Value) -> &'static str {
    if verified(row) {
        "Chemin vérifié ; sens à qualifier"
    } else {
        "À revoir"
    }
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
fn target_key(field: &str) -> String {
    hex(&Sha256::digest(field.as_bytes()))
}

// No Markdown escaping inside code: the fence isolates every value from GFM,
// smart typography, links and HTML. A longer fence also preserves authored ticks.
pub(super) fn literal(value: &str) -> String {
    let longest = value.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest.saturating_add(1).max(3));
    format!("{fence}\n{value}\n{fence}\n\n")
}

pub(super) struct Documents<'a> {
    fields: &'a [Value],
    snapshot: &'a str,
    identity: String,
    review_sources: BTreeMap<&'a str, Vec<&'a Value>>,
    review_targets: BTreeMap<&'a str, usize>,
}
impl<'a> Documents<'a> {
    pub(super) fn new(fields: &'a [Value], snapshot: &'a str) -> Result<Self, Error> {
        let mut hash = Sha256::new();
        hash.update(snapshot.as_bytes());
        hash.update(serde_json::to_vec(fields)?);
        let mut review_sources = BTreeMap::<&str, Vec<&Value>>::new();
        let mut review_targets = BTreeMap::<&str, usize>::new();
        for row in fields
            .iter()
            .filter(|row| row["delivery_in_scope"] == true && !verified(row))
        {
            if let Some(canonical) = row["canonical"].as_str() {
                review_sources.entry(canonical).or_default().push(row);
            }
            *review_targets.entry(text(&row["target"])?).or_default() += 1;
        }
        Ok(Self {
            fields,
            snapshot,
            identity: hex(&hash.finalize()),
            review_sources,
            review_targets,
        })
    }
    pub(super) fn source_reviews(&self, canonical: &str) -> &[&'a Value] {
        self.review_sources
            .get(canonical)
            .map_or(&[], Vec::as_slice)
    }
    pub(super) fn target_link(&self, field: &str, verified_count: usize) -> String {
        let review_count = self.review_targets.get(field).copied().unwrap_or(0);
        if verified_count == 0 && review_count == 0 {
            return "0".into();
        }
        let path = format!(
            "correspondences/{}/targets/{}.md",
            self.identity,
            target_key(field)
        );
        let mut label = format!("[{verified_count}]({path})");
        if review_count > 0 {
            label.push_str(&format!(" · [{review_count} à revoir]({path})"));
        }
        label
    }
    pub(super) fn row_link(&self, row: &Value, prefix: &str) -> Result<String, Error> {
        let id = count(&row["id"])?;
        let review = if verified(row) { "" } else { ", à revoir" };
        Ok(format!(
            "[{} — ligne {id}{review}]({prefix}correspondences/{}/rows/{id}.md)",
            escape(text(&row["target"])?),
            self.identity
        ))
    }
    pub(super) fn append(
        &self,
        available: &BTreeSet<String>,
        pages: &mut BTreeMap<String, String>,
    ) -> Result<(), Error> {
        let mut by_target = BTreeMap::<&str, Vec<&Value>>::new();
        for row in self
            .fields
            .iter()
            .filter(|row| row["delivery_in_scope"] == true)
        {
            let target = text(&row["target"])?;
            if available.contains(target) {
                by_target.entry(target).or_default().push(row);
            }
        }
        let mut index = String::from(
            "[Catalogue](index.md)\n\n**Équivalence sémantique non certifiée.** Les conditions, diagnostics et références sont consultables dans chaque fiche, y compris pour les lignes à revoir.\n\n| Correspondance | Source | Cible | État |\n| --- | --- | --- | --- |\n",
        );
        for row in self
            .fields
            .iter()
            .filter(|row| row["delivery_in_scope"] == true)
        {
            let id = count(&row["id"])?;
            let target = text(&row["target"])?;
            let source = row["source"].as_str().unwrap_or("Source non résolue");
            index.push_str(&format!(
                "| [{id}](correspondences/{}/rows/{id}.md) | {} | {} | {} |\n",
                self.identity,
                escape(source),
                escape(target),
                state(row)
            ));
            let mut body = format!(
                "[Correspondances](../../../correspondences.md) · {}\n\n**Équivalence sémantique non certifiée.**\n\nÉtat : {}.\n\nSource : {}.\n\nCible : {}.\n\nSnapshot : {}.\n\nL'adresse de cette fiche lie la source et l'ensemble des lignes auditées ; un ancien lien ne peut pas désigner une autre correspondance après réordonnancement. Ligne locale : {id}.\n\n",
                observables::field(target, "../../../", available),
                state(row),
                escape(source),
                escape(target),
                escape(self.snapshot)
            );
            if let Some(canonical) = row["canonical"].as_str() {
                for namespace in ["classes", "objects"] {
                    if let Some(rest) = canonical.strip_prefix(&format!("{namespace}."))
                        && let Some((name, _)) = rest.split_once(".attributes.")
                        && portable(name).is_ok()
                        && pages.contains_key(&format!("{namespace}/{name}.md"))
                    {
                        body.push_str(&format!(
                            "[Définition OCSF](../../../{namespace}/{name}.md)\n\n"
                        ));
                    }
                }
            }
            body.push_str("## Sens et limites\n\n");
            match row["target_context"]["meaning"].as_str() {
                Some(meaning) if !meaning.is_empty() => body.push_str(&literal(meaning)),
                _ => body.push_str("Sens non renseigné dans cette ligne ; aucun sens ne peut être déduit du seul lien structurel.\n\n"),
            }
            body.push_str("## Conditions, diagnostics et provenance\n\nLigne auditée complète, restituée littéralement en JSON. Une propriété absente n'est pas une condition satisfaite. Les tableaux, objets, nombres et booléens restent distincts ; les caractères des motifs ne sont pas interprétés.\n\n");
            body.push_str(&literal(&serde_json::to_string_pretty(row)?));
            if pages
                .insert(
                    format!("correspondences/{}/rows/{id}.md", self.identity),
                    page(&format!("Correspondance {id} : {source} → {target}"), &body),
                )
                .is_some()
            {
                return Err(invalid("duplicate correspondence detail page"));
            }
        }
        pages.insert("correspondences.md".into(), page("Correspondances", &index));
        for (target, rows) in by_target {
            let key = target_key(target);
            let chunks = rows.chunks(50);
            let total = chunks.len();
            let known = rows.iter().filter(|row| verified(row)).count();
            for (index, chunk) in chunks.enumerate() {
                let filename = |index: usize| {
                    if index == 0 {
                        format!("{key}.md")
                    } else {
                        format!("{key}-{}.md", index + 1)
                    }
                };
                let mut body = format!(
                    "{} · [Correspondances](../../../correspondences.md)\n\n**Équivalence sémantique non certifiée.** {known} relations vérifiées, {} à revoir ; page {} / {total}. Les fiches portent leurs conditions et limites.\n\n",
                    observables::field(target, "../../../", available),
                    rows.len() - known,
                    index + 1
                );
                if index > 0 {
                    body.push_str(&format!("[Page précédente]({}) · ", filename(index - 1)));
                }
                if index + 1 < total {
                    body.push_str(&format!("[Page suivante]({})", filename(index + 1)));
                }
                body.push_str("\n\n| Correspondance | Source | État |\n| --- | --- | --- |\n");
                for row in chunk {
                    let id = count(&row["id"])?;
                    body.push_str(&format!(
                        "| [{id}](../rows/{id}.md) | {} | {} |\n",
                        escape(row["source"].as_str().unwrap_or("Source non résolue")),
                        state(row)
                    ));
                }
                if pages
                    .insert(
                        format!(
                            "correspondences/{}/targets/{}",
                            self.identity,
                            filename(index)
                        ),
                        page(&format!("Correspondances vers {target}"), &body),
                    )
                    .is_some()
                {
                    return Err(invalid("duplicate inverse correspondence page"));
                }
            }
        }
        Ok(())
    }
}
