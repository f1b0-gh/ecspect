//! Event-owned collections: full conversion admission surrounds the record primitive.
use super::{Error, Refusal, anchored_records::RecordPair, invalid, source_owned};
use crate::{raw_document::RawDocument, validation::ValidationPlan};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::{self, Write};
mod owners;
mod roots;
use owners::PreparedOwner;
pub use owners::{OwnerIdentityProof, SourceOwnedOwner, SourceOwnedOwnerResult, SourceOwnedParent};
pub use roots::{SourceOwnedRoot, SourceOwnedRootResult};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourceOwnedGroup {
    pub id: String,
    pub source_field: String,
    pub meaning: String,
    pub records: Value,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub owners: Vec<SourceOwnedOwner>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roots: Vec<SourceOwnedRoot>,
}

impl SourceOwnedGroup {
    pub(super) fn check(&self) -> Result<(), Error> {
        if !super::contract::name(&self.id)
            || !super::contract::name(&self.source_field)
            || self.meaning.trim().is_empty()
            || self.meaning.len() > 4096
        {
            return Err(invalid("invalid source-owned group identity or meaning"));
        }
        source_owned::check_declaration(&self.records)?;
        if self.owners.len().saturating_add(self.roots.len()) > 16 {
            return Err(invalid("source-owned owner partition budget exceeded"));
        }
        let mut ids = BTreeSet::new();
        let mut associations = BTreeSet::new();
        let mut references = BTreeSet::new();
        references.insert(
            self.records["event_reference"]
                .as_str()
                .ok_or_else(|| invalid("root reference required"))?,
        );
        let mut sources = vec![self.source_field.clone()];
        for root in &self.roots {
            root.records(&self.records)?;
            if !references.insert(&root.event_reference)
                || sources
                    .iter()
                    .any(|p| super::record_groups::overlaps(p, &root.source_field))
            {
                return Err(invalid("duplicate or overlapping source-owned root"));
            }
            sources.push(root.source_field.clone());
        }
        for owner in &self.owners {
            owner.check()?;
            let path = owner.source_path();
            if !ids.insert(&owner.id)
                || !associations.insert(&owner.association_id)
                || !references.insert(&owner.event_reference)
                || sources
                    .iter()
                    .any(|p| super::record_groups::overlaps(p, &path))
            {
                return Err(invalid("duplicate or overlapping source-owned partition"));
            }
            sources.push(path);
        }
        let refs = references.into_iter().collect::<Vec<_>>();
        for (i, a) in refs.iter().enumerate() {
            if refs
                .iter()
                .skip(i + 1)
                .any(|b| super::record_groups::overlaps(a, b))
            {
                return Err(invalid("overlapping source-owned references"));
            }
        }
        Ok(())
    }
    pub fn source_paths(&self) -> Vec<String> {
        std::iter::once(self.source_field.clone())
            .chain(self.owners.iter().map(SourceOwnedOwner::source_path))
            .chain(self.roots.iter().map(|r| r.source_field.clone()))
            .collect()
    }
    pub fn owned_paths(&self) -> Vec<String> {
        fn collect(value: &Value, paths: &mut BTreeSet<String>) {
            if let Some(records) = value["scalar_attachments"].as_array() {
                for record in records {
                    if let Some(pool) = record["target_collection"].as_str() {
                        paths.insert(pool.to_owned());
                    }
                }
            }
            if let Some(records) = value["linked_records"].as_array() {
                for record in records {
                    if let Some(pool) = record["target_collection"].as_str() {
                        paths.insert(pool.to_owned());
                    }
                    collect(record, paths);
                }
            }
            if let Some(fields) = value["fields"].as_array() {
                for f in fields {
                    if let Some(p) = f["carrier"].as_str() {
                        paths.insert(if f["encoding"] == "url" { "url" } else { p }.to_owned());
                    }
                }
            }
            if let Some(children) = value["children"].as_array() {
                for child in children {
                    collect(child, paths);
                }
            }
        }
        let mut paths = BTreeSet::new();
        for key in ["target_collection", "event_reference"] {
            if let Some(p) = self.records[key].as_str() {
                paths.insert(p.to_owned());
            }
        }
        collect(&self.records, &mut paths);
        paths.extend(self.owners.iter().map(|o| o.event_reference.clone()));
        paths.extend(self.roots.iter().map(|r| r.event_reference.clone()));
        paths.into_iter().collect()
    }
}

pub(super) fn descriptions(
    groups: &[SourceOwnedGroup],
    reference: &Value,
    class: &str,
) -> Result<BTreeMap<String, String>, Error> {
    fn walk(
        node: &Value,
        reference: &Value,
        prefix: &str,
        out: &mut BTreeMap<String, String>,
    ) -> Result<(), Error> {
        let owner = node["source_object"]
            .as_str()
            .ok_or_else(|| invalid("source-owned record owner required"))?;
        if let Some(linked) = node.get("linked_records") {
            let linked = Vec::<super::AnchoredLinkedRecord>::deserialize(linked)?;
            super::anchored_records::owned_attachments::descriptions(
                &linked, reference, owner, prefix, out,
            )?;
        }
        for key in ["fields", "integers", "children", "scalar_attachments"] {
            if matches!(key, "integers" | "scalar_attachments") && node.get(key).is_none() {
                continue;
            }
            for entry in node[key]
                .as_array()
                .ok_or_else(|| invalid("source-owned member array required"))?
            {
                let field = entry["source"]
                    .as_str()
                    .ok_or_else(|| invalid("source-owned source field required"))?;
                let path = format!("{prefix}.{field}");
                let description = reference["objects"][owner]["attributes"][field]["description"]
                    .as_str()
                    .ok_or_else(|| invalid("source-owned source description required"))?;
                out.insert(path.clone(), description.to_owned());
                if key == "children" {
                    walk(entry, reference, &path, out)?;
                }
            }
        }
        if node["directory_manager"] == true {
            let description =
                reference["objects"]["ldap_person"]["attributes"]["manager"]["description"]
                    .as_str()
                    .ok_or_else(|| invalid("LDAP manager description required"))?;
            out.insert(format!("{prefix}.ldap_person.manager"), description.into());
        }
        if node["geographic"].is_object() {
            for field in ["coordinates", "lat", "long"] {
                let description = reference["objects"][owner]["attributes"][field]["description"]
                    .as_str()
                    .ok_or_else(|| invalid("source-owned geographic description required"))?;
                out.insert(format!("{prefix}.{field}"), description.into());
            }
        }
        if let Some(pairs) = node["timestamps"].as_array() {
            for pair in pairs {
                for key in ["source_field", "source_datetime_field"] {
                    let field = pair[key]
                        .as_str()
                        .ok_or_else(|| invalid("source-owned timestamp field required"))?;
                    let description =
                        reference["objects"][owner]["attributes"][field]["description"]
                            .as_str()
                            .ok_or_else(|| {
                                invalid("source-owned timestamp description required")
                            })?;
                    out.insert(format!("{prefix}.{field}"), description.into());
                }
            }
        }
        if let Some(enums) = node["enumerations"].as_array() {
            for rule in enums {
                for key in ["source_field", "source_label_field"] {
                    let Some(field) = rule[key].as_str() else {
                        continue;
                    };
                    let description =
                        reference["objects"][owner]["attributes"][field]["description"]
                            .as_str()
                            .ok_or_else(|| invalid("source-owned enum description required"))?;
                    out.insert(format!("{prefix}.{field}"), description.into());
                }
            }
        }
        Ok(())
    }
    let mut out = BTreeMap::new();
    for group in groups {
        let attribute = &reference["classes"][class]["attributes"][&group.source_field];
        collection(attribute, &group.records)?;
        let description = attribute["description"]
            .as_str()
            .ok_or_else(|| invalid("source-owned class description required"))?;
        out.insert(group.source_field.clone(), description.to_owned());
        walk(&group.records, reference, &group.source_field, &mut out)?;
        for root in &group.roots {
            let records = root.records(&group.records)?;
            let attr = &reference["classes"][class]["attributes"][&root.source_field];
            collection(attr, &records)?;
            let description = attr["description"]
                .as_str()
                .ok_or_else(|| invalid("source-owned root description required"))?;
            out.insert(root.source_field.clone(), description.into());
            walk(&records, reference, &root.source_field, &mut out)?;
        }
        for owner in &group.owners {
            let attr =
                &reference["objects"][&owner.source_object]["attributes"][&owner.source_field];
            collection(attr, &group.records)?;
            let path = owner.source_path();
            let description = attr["description"]
                .as_str()
                .ok_or_else(|| invalid("source-owned nested description required"))?;
            out.insert(path.clone(), description.into());
            walk(&group.records, reference, &path, &mut out)?;
        }
    }
    Ok(out)
}

fn collection(attribute: &Value, records: &Value) -> Result<(), Error> {
    if attribute["type"] != "object_t"
        || roots::array(attribute, "is_array", false)?
            != roots::array(records, "source_array", true)?
        || attribute["object_type"] != records["source_object"]
    {
        return Err(invalid(
            "source-owned collection differs from source schema",
        ));
    }
    Ok(())
}
pub(super) struct Originals<'a, 'b> {
    pub source_bytes: &'b [u8],
    pub context_bytes: &'b [u8],
    pub source: &'a RawDocument<'b>,
    pub context: &'a RawDocument<'b>,
}
pub(super) struct Prepared {
    class_uid: u64,
    evaluated_reference_sha256: Option<String>,
    routes: Vec<Route>,
}
struct Route {
    root: source_owned::Prepared,
    roots: Vec<source_owned::Prepared>,
    owners: Vec<PreparedOwner>,
}
#[derive(Debug, Serialize)]
pub struct SourceOwnedGroupResult {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub advisories: Vec<source_owned::SourceAdvisory>,
    pub id: String,
    pub present: bool,
    pub fields: Vec<RecordPair>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub roots: Vec<SourceOwnedRootResult>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub owners: Vec<SourceOwnedOwnerResult>,
    /// Digest of serde_json encoding of the actual supplied evaluated reference.
    /// Omitted when ConversionPlan already verified the pinned upstream source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evaluated_source_reference_sha256: Option<String>,
}
/// One byte-bound transaction for every declared owner of a shared record pool.
/// This low-level constructor consumes a supplied evaluated reference and reports
/// its actual digest; it does not certify that input as the pinned OCSF corpus.
/// Use ConversionPlan for authenticated registered conversion admission.
pub struct SourceOwnedGroupPlan<'a> {
    group: SourceOwnedGroup,
    prepared: Prepared,
    native: &'a ValidationPlan,
}
impl<'a> SourceOwnedGroupPlan<'a> {
    pub fn compile(
        declaration: &Value,
        source: &Value,
        class: &str,
        native: &'a ValidationPlan,
    ) -> Result<Self, Error> {
        Self::compile_in(declaration, source, class, native, None)
    }
    pub fn compile_with_catalogue(
        declaration: &Value,
        source: &Value,
        class: &str,
        catalogue: &crate::catalogue::Catalogue,
        native: &'a ValidationPlan,
    ) -> Result<Self, Error> {
        Self::compile_in(declaration, source, class, native, Some(catalogue))
    }
    fn compile_in(
        declaration: &Value,
        source: &Value,
        class: &str,
        native: &'a ValidationPlan,
        catalogue: Option<&crate::catalogue::Catalogue>,
    ) -> Result<Self, Error> {
        let group: SourceOwnedGroup = serde_json::from_value(declaration.clone())?;
        group.check()?;
        descriptions(std::slice::from_ref(&group), source, class)?;
        let prepared = Prepared::compile(
            &group,
            source,
            class,
            std::slice::from_ref(native),
            &group.owned_paths(),
            None,
            catalogue,
        )?;
        Ok(Self {
            group,
            prepared,
            native,
        })
    }
    /// Hashes identify the exact original bytes, not a reserialization of a view.
    /// Any refusal returns no candidate; caller inputs are never edited.
    pub fn project(
        &self,
        source: &[u8],
        context: &[u8],
        associations: &BTreeMap<String, super::AssociationDeclaration>,
    ) -> Result<(String, SourceOwnedGroupResult), Refusal> {
        if associations.len() != self.group.owners.len()
            || self
                .group
                .owners
                .iter()
                .any(|o| !associations.contains_key(&o.association_id))
        {
            return Err(Refusal::Association);
        }
        super::associations::declarations_budget(associations).map_err(|_| Refusal::Association)?;
        let input = RawDocument::parse(source).map_err(|_| Refusal::SourceValue)?;
        let base = RawDocument::parse(context).map_err(|_| Refusal::ContextShape)?;
        let originals = Originals {
            source_bytes: source,
            context_bytes: context,
            source: &input,
            context: &base,
        };
        self.prepared.project(
            &self.group,
            (0, self.native),
            &originals,
            &base,
            associations,
        )
    }
}
const LIMIT: usize = 1024 * 1024;
struct EvidenceBudget(usize);
impl Write for EvidenceBudget {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0 = self
            .0
            .checked_sub(bytes.len())
            .ok_or_else(|| io::Error::other("source-owned evidence limit"))?;
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
fn retain<T: Serialize>(budget: &mut EvidenceBudget, value: &T) -> Result<(), Refusal> {
    serde_json::to_writer(budget, value).map_err(|_| Refusal::OutputLimit)
}
fn charge_records(
    node: crate::raw_document::RawNode<'_>,
    remaining: &mut usize,
) -> Result<(), Refusal> {
    if let Some(members) = node.members() {
        *remaining = remaining.checked_sub(1).ok_or(Refusal::OutputLimit)?;
        for (_, child) in members {
            charge_records(child, remaining)?;
        }
    } else if let Some(items) = node.items() {
        for child in items {
            charge_records(child, remaining)?;
        }
    }
    Ok(())
}
fn check_pool(group: &SourceOwnedGroup, document: &RawDocument<'_>) -> Result<(), Refusal> {
    let path = group.records["target_collection"]
        .as_str()
        .ok_or(Refusal::Representation)?;
    let pointer = format!("/{}", path.replace('.', "/"));
    if let Some(pool) = crate::validation::resolve_pointer(document.root(), &pointer) {
        charge_records(pool, &mut 4096)?;
    }
    Ok(())
}
fn append_fields(
    out: &mut Vec<RecordPair>,
    fields: Vec<RecordPair>,
    prefix: &str,
    remaining: &mut usize,
) -> Result<(), Refusal> {
    for mut pair in fields {
        let amount = prefix
            .len()
            .saturating_add(pair.source.len())
            .saturating_add(pair.target.len());
        *remaining = remaining.checked_sub(amount).ok_or(Refusal::OutputLimit)?;
        pair.source = format!("{prefix}{}", pair.source);
        out.push(pair);
    }
    Ok(())
}
fn append_advisories(
    output: &mut Vec<source_owned::SourceAdvisory>,
    advisories: Vec<source_owned::SourceAdvisory>,
    prefix: &str,
    evidence: &mut EvidenceBudget,
) -> Result<(), Refusal> {
    for mut advisory in advisories {
        evidence.0 = evidence
            .0
            .checked_sub(prefix.len().saturating_mul(6))
            .ok_or(Refusal::OutputLimit)?;
        retain(evidence, &advisory)?;
        advisory.source_pointer = format!("{prefix}{}", advisory.source_pointer);
        output.push(advisory);
    }
    Ok(())
}
impl Prepared {
    pub(super) fn compile(
        group: &SourceOwnedGroup,
        source: &Value,
        class: &str,
        plans: &[ValidationPlan],
        writers: &[String],
        verified_release: Option<super::OcsfRelease>,
        catalogue: Option<&crate::catalogue::Catalogue>,
    ) -> Result<Self, Error> {
        let class_uid = source["classes"][class]["uid"]
            .as_u64()
            .ok_or_else(|| invalid("source-owned class UID required"))?;
        let routes = plans
            .iter()
            .map(|native| {
                Ok(Route {
                    root: source_owned::Prepared::compile_in_route(
                        &group.records,
                        source,
                        native,
                        catalogue,
                        Some((class, &group.source_field)),
                        verified_release,
                    )?,
                    roots: group
                        .roots
                        .iter()
                        .map(|root| {
                            source_owned::Prepared::compile_in_route(
                                &root.records(&group.records)?,
                                source,
                                native,
                                catalogue,
                                Some((class, &root.source_field)),
                                verified_release,
                            )
                        })
                        .collect::<Result<Vec<_>, Error>>()?,
                    owners: group
                        .owners
                        .iter()
                        .map(|owner| {
                            PreparedOwner::compile(
                                owner, group, source, class, native, writers, catalogue,
                            )
                        })
                        .collect::<Result<Vec<_>, Error>>()?,
                })
            })
            .collect::<Result<Vec<_>, Error>>()?;
        let evaluated_reference_sha256 = if verified_release.is_some() {
            None
        } else {
            Some(super::hash(&serde_json::to_vec(source)?))
        };
        Ok(Self {
            class_uid,
            evaluated_reference_sha256,
            routes,
        })
    }
    pub(super) fn project(
        &self,
        group: &SourceOwnedGroup,
        route: (usize, &ValidationPlan),
        originals: &Originals<'_, '_>,
        staged: &RawDocument<'_>,
        associations: &BTreeMap<String, super::AssociationDeclaration>,
    ) -> Result<(String, SourceOwnedGroupResult), Refusal> {
        if originals
            .source
            .root()
            .get("class_uid")
            .and_then(|n| n.number())
            .and_then(|n| n.as_u64())
            != Some(self.class_uid)
        {
            return Err(Refusal::SourceHeader);
        }
        let (index, native) = route;
        let prepared = self.routes.get(index).ok_or(Refusal::Representation)?;
        let root = originals.source.root().get(&group.source_field);
        let roots = roots::preflight(group, originals)?;
        let mut report = SourceOwnedGroupResult {
            advisories: Vec::new(),
            id: group.id.clone(),
            present: root.is_some() || roots.iter().any(|r| r.present),
            roots,
            fields: Vec::new(),
            owners: Vec::new(),
            evaluated_source_reference_sha256: self.evaluated_reference_sha256.clone(),
        };
        let mut objects = 4096;
        if let Some(value) = root {
            charge_records(value, &mut objects)?;
        }
        for root in &group.roots {
            if let Some(value) = originals.source.root().get(&root.source_field) {
                charge_records(value, &mut objects)?;
            }
        }
        let mut evidence = EvidenceBudget(LIMIT);
        // Every identity and parent proof reads original inputs before any writer runs.
        for (owner, plan) in group.owners.iter().zip(&prepared.owners) {
            let mut verified = plan.verify(owner, originals, associations)?;
            if self.evaluated_reference_sha256.is_some() {
                verified.verification.source_vocabulary_sha256 = None;
            }
            retain(&mut evidence, &verified)?;
            for path in &verified.source_collections {
                charge_records(
                    owners::source_collection(originals.source.root(), path)?,
                    &mut objects,
                )?;
            }
            report.owners.push(verified);
        }
        check_pool(group, staged)?;
        let mut field_bytes = LIMIT;
        let mut candidate = super::projection::compact_json(staged.root(), LIMIT)
            .map_err(|_| Refusal::Representation)?
            .ok_or(Refusal::OutputLimit)?;
        if let Some(value) = root {
            let converted = prepared.root.project(value, staged, native)?;
            candidate = converted.candidate;
            append_advisories(
                &mut report.advisories,
                converted.advisories,
                &format!("/{}", group.source_field),
                &mut evidence,
            )?;
            append_fields(
                &mut report.fields,
                converted.fields,
                &format!("/{}", group.source_field),
                &mut field_bytes,
            )?;
        }
        for (root, plan) in group.roots.iter().zip(&prepared.roots) {
            if let Some(value) = originals.source.root().get(&root.source_field) {
                let context = RawDocument::parse(candidate.as_bytes())
                    .map_err(|_| Refusal::Representation)?;
                let converted = plan.project(value, &context, native)?;
                append_advisories(
                    &mut report.advisories,
                    converted.advisories,
                    &format!("/{}", root.source_field),
                    &mut evidence,
                )?;
                append_fields(
                    &mut report.fields,
                    converted.fields,
                    &format!("/{}", root.source_field),
                    &mut field_bytes,
                )?;
                candidate = converted.candidate;
            }
        }
        for ((owner, plan), verified) in group
            .owners
            .iter()
            .zip(&prepared.owners)
            .zip(&report.owners)
        {
            for (pair, path) in verified
                .verification
                .pairs
                .iter()
                .zip(&verified.source_collections)
            {
                let value = owners::source_collection(originals.source.root(), path)?;
                let context = RawDocument::parse(candidate.as_bytes())
                    .map_err(|_| Refusal::Representation)?;
                let converted = plan.project(owner, value, &context, native, &pair.target)?;
                append_advisories(
                    &mut report.advisories,
                    converted.advisories,
                    path,
                    &mut evidence,
                )?;
                append_fields(&mut report.fields, converted.fields, path, &mut field_bytes)?;
                candidate = converted.candidate;
            }
        }
        let document =
            RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        check_pool(group, &document)?;
        if !native.validate(&document).structure_valid() {
            return Err(Refusal::TargetInvalid);
        }
        retain(&mut EvidenceBudget(LIMIT), &report)?;
        Ok((candidate, report))
    }
}

#[cfg(test)]
mod budget_tests;

#[cfg(test)]
mod description_tests;
