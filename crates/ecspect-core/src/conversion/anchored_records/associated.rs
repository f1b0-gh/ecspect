//! Existing owner associations feeding the shared atomic linked-record constructor.
mod ownership;

use super::*;
use crate::conversion::{
    AssociationDeclaration, AssociationVerification, ObjectAssociationPlan, TextWitness,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Declaration {
    source_path: Vec<String>,
    source_object: String,
    target_owner: String,
    source_identity: String,
    target_identity: String,
    #[serde(default)]
    target_identity_array: bool,
    linked_records: Vec<AnchoredLinkedRecord>,
}

/// Scoped construction below explicitly associated, independently identified owners.
/// The supplied source vocabulary is caller-owned; registered conversion must pin it.
/// Missing source identity cannot be repaired by matching a domain or array position.
pub struct AssociatedLinkedRecordPlan<'a> {
    declaration: Declaration,
    association: ObjectAssociationPlan,
    records: Vec<linked::Prepared>,
    native: &'a ValidationPlan,
}

#[derive(Debug, Serialize)]
pub struct AssociatedLinkedRecordResult {
    pub candidate: String,
    pub association: AssociationVerification,
    pub fields: Vec<RecordPair>,
    pub references: Vec<RecordPair>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub source_advisories: Vec<SourceAdvisory>,
    pub unconverted_source_paths: Vec<String>,
}

impl<'a> AssociatedLinkedRecordPlan<'a> {
    /// Compile existing native link authority and an independent unique UID witness.
    pub fn compile(
        declaration: &Value,
        reference: &Value,
        class: &str,
        native: &'a ValidationPlan,
    ) -> Result<Self, Error> {
        let declaration: Declaration = serde_json::from_value(declaration.clone())?;
        if declaration.source_path.is_empty()
            || declaration.source_path.len() > 16
            || declaration.source_path.iter().any(|s| !name(s))
            || !name(&declaration.source_object)
            || !name(&declaration.source_identity)
            || !name(&declaration.target_identity)
            || !path(&declaration.target_owner)
            || declaration.linked_records.is_empty()
        {
            return Err(invalid(
                "bounded associated linked-record declaration required",
            ));
        }
        let mut remaining = linked::MAX_DECLARATIONS;
        linked::check(
            &declaration.linked_records,
            &mut BTreeSet::new(),
            0,
            &mut remaining,
        )?;
        let source_path = declaration
            .source_path
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>();
        let source = SourceObjectSelector::from_reference(reference, class, &source_path)?;
        if source.object_type() != declaration.source_object
            || !super::super::source_text::scalar(
                reference,
                &reference["objects"][&declaration.source_object]["attributes"]
                    [&declaration.source_identity],
            )
        {
            return Err(invalid(
                "associated owner needs its declared scalar text identity",
            ));
        }
        let identity = format!(
            "{}.{}",
            declaration.target_owner, declaration.target_identity
        );
        if !(if declaration.target_identity_array {
            native.occurrence_text_array(&identity)
        } else {
            native.context_witness_scalar(&identity, "keyword")
        }) {
            return Err(invalid(
                "associated native owner identity has incompatible shape",
            ));
        }
        let mut descendants = Vec::new();
        for record in &declaration.linked_records {
            record.descendants(&mut descendants);
        }
        linked::check_writers(&descendants, &declaration.target_owner)?;
        let association = ObjectAssociationPlan::new(
            source,
            native.object_selector(&declaration.target_owner)?,
            vec![TextWitness {
                source_depth: 0,
                source_field: declaration.source_identity.clone(),
                target_depth: 0,
                target_field: declaration.target_identity.clone(),
            }],
        )?
        .with_unique_identifier_witness(0, declaration.target_identity_array)?
        .with_preserved_target_owners()?;
        let records = declaration
            .linked_records
            .iter()
            .map(|record| {
                linked::Prepared::compile(
                    record,
                    (
                        &declaration.source_object,
                        &declaration.source_path.join("."),
                    ),
                    &declaration.target_owner,
                    reference,
                    class,
                    std::slice::from_ref(native),
                )
            })
            .collect::<Result<Vec<_>, Error>>()?;
        Ok(Self {
            declaration,
            association,
            records,
            native,
        })
    }

    /// Validate original byte identities and all owner pairs before staging edits.
    /// A failure returns no candidate. Unclaimed owners and exact numbers are preserved.
    pub fn project(
        &self,
        source: &[u8],
        context: &[u8],
        declaration: &AssociationDeclaration,
    ) -> Result<AssociatedLinkedRecordResult, Refusal> {
        self.project_inner(source, context, declaration, None)
    }

    /// Reuse array occurrences only with explicit original binding-row associations.
    /// `linked.pairs` maps source record pointers to native link-row pointers, not
    /// target object pointers. Hashes bind the original documents; they are not
    /// signatures or a proof of producer semantics. Every supplied pair and every
    /// pre-existing row under a processed array owner must be accounted for.
    pub fn project_with_linked_associations(
        &self,
        source: &[u8],
        context: &[u8],
        declaration: &AssociationDeclaration,
        linked: &AssociationDeclaration,
    ) -> Result<AssociatedLinkedRecordResult, Refusal> {
        self.project_inner(source, context, declaration, Some(linked))
    }

    fn project_inner(
        &self,
        source: &[u8],
        context: &[u8],
        declaration: &AssociationDeclaration,
        linked_associations: Option<&AssociationDeclaration>,
    ) -> Result<AssociatedLinkedRecordResult, Refusal> {
        let mut association = self
            .association
            .verify(source, context, declaration)
            .map_err(|_| Refusal::Association)?;
        // This public primitive did not authenticate the caller-supplied reference.
        association.source_vocabulary_sha256 = None;
        let input = RawDocument::parse(source).map_err(|_| Refusal::SourceValue)?;
        let original = RawDocument::parse(context).map_err(|_| Refusal::ContextShape)?;
        if context.len() > BUDGET {
            return Err(Refusal::OutputLimit);
        }
        if !self.native.validate(&original).structure_valid() {
            return Err(Refusal::ContextShape);
        }
        let mut descendants = Vec::new();
        for record in &self.declaration.linked_records {
            record.descendants(&mut descendants);
        }
        let mut linked = linked::Construction::new(descendants, self.native, &original, &original)?;
        let mut budget = BUDGET;
        if let Some(proof) = linked_associations {
            if proof.source_sha256 != association.source_sha256
                || proof.context_sha256 != association.context_sha256
            {
                return Err(Refusal::Association);
            }
            linked.set_associations(proof, input.root(), &mut budget)?;
        }
        let mut work = children::Construction::new(linked);
        let mut fields = Vec::new();
        for pair in &association.pairs {
            let owner = resolve_pointer(input.root(), &pair.source).ok_or(Refusal::Association)?;
            for (record, prepared) in self.declaration.linked_records.iter().zip(&self.records) {
                prepared.build(
                    record,
                    owner,
                    (&pair.source, &pair.target),
                    &mut fields,
                    &mut work,
                    &mut budget,
                )?;
            }
        }
        // Native link graphs may share targets. Distinct source occurrences in
        // this constructor cannot: equal payloads do not establish identity.
        ownership::check(
            fields
                .iter()
                .map(|pair| (pair.source.as_str(), pair.target.as_str())),
            work.linked
                .references
                .iter()
                .map(|pair| pair.source.as_str()),
            &mut budget,
        )?;
        let candidate = std::str::from_utf8(context)
            .map_err(|_| Refusal::ContextShape)?
            .to_owned();
        let candidate = work.linked.publish(self.native, candidate)?;
        if candidate.len() > BUDGET {
            return Err(Refusal::OutputLimit);
        }
        let document =
            RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        if !self.native.validate(&document).structure_valid() {
            return Err(Refusal::TargetInvalid);
        }
        Ok(AssociatedLinkedRecordResult {
            candidate,
            association,
            fields,
            references: work.linked.references,
            source_advisories: work.source_advisories,
            unconverted_source_paths: work.unconverted,
        })
    }
}
