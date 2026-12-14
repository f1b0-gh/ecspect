//! Inline linked records constructed in the source-owned record transaction.
use super::*;

pub(in crate::conversion) fn member<'a>(
    record: &'a AnchoredLinkedRecord,
    owner: &str,
) -> Option<&'a str> {
    record.inline_reference.as_ref()?.member(owner)
}

pub(in crate::conversion) fn pools(records: &[AnchoredLinkedRecord]) -> Vec<String> {
    let mut descendants = Vec::new();
    for record in records {
        record.descendants(&mut descendants);
    }
    descendants
        .into_iter()
        .map(|record| record.target_collection.clone())
        .collect()
}

pub(in crate::conversion) fn descriptions(
    records: &[AnchoredLinkedRecord],
    source: &Value,
    owner: &str,
    path: &str,
    output: &mut BTreeMap<String, String>,
) -> Result<(), Error> {
    linked::descriptions(records, owner, path, source, output)
}

pub(in crate::conversion) struct Plan {
    declarations: Vec<AnchoredLinkedRecord>,
    prepared: Vec<linked::Prepared>,
    scalars: Vec<owned_scalar::Prepared>,
}

impl Plan {
    pub(in crate::conversion) fn compile(
        declarations: Vec<AnchoredLinkedRecord>,
        scalar_rules: Vec<owned_scalar::Rule>,
        source: (&str, &str, &str),
        owner: (&str, &[(&str, Option<&str>)]),
        reference: &Value,
        native: &ValidationPlan,
    ) -> Result<Self, Error> {
        let mut remaining = linked::MAX_DECLARATIONS;
        linked::check(&declarations, &mut BTreeSet::new(), 1, &mut remaining)?;
        if scalar_rules.len() > remaining {
            return Err(invalid("owned attachment declaration limit exceeded"));
        }
        let mut descendants = Vec::new();
        for record in &declarations {
            record.descendants(&mut descendants);
        }
        linked::check_writers(&descendants, owner.0)?;
        if descendants.iter().any(|record| {
            !record.shared_source
                && !record
                    .inline_reference
                    .as_ref()
                    .is_some_and(|rule| rule.replays_original())
        }) {
            return Err(invalid(
                "owned attachments require replayable inline references",
            ));
        }
        let prepared = declarations
            .iter()
            .map(|record| {
                linked::Prepared::compile_scoped(
                    record,
                    (source.0, source.1),
                    owner,
                    reference,
                    source.2,
                    std::slice::from_ref(native),
                )
            })
            .collect::<Result<_, _>>()?;
        let scalars = scalar_rules
            .into_iter()
            .map(|rule| owned_scalar::Prepared::compile(rule, (source.0, reference), owner, native))
            .collect::<Result<Vec<_>, _>>()?;
        let mut bindings = descendants
            .iter()
            .map(|record| record.binding.as_str())
            .collect::<BTreeSet<_>>();
        if scalars
            .iter()
            .any(|scalar| !bindings.insert(scalar.rule.binding.as_str()))
        {
            return Err(invalid(
                "owned attachments require distinct reference bindings",
            ));
        }
        Ok(Self {
            declarations,
            prepared,
            scalars,
        })
    }

    pub(in crate::conversion) fn transaction<'a, 'doc>(
        &'a self,
        native: &'a ValidationPlan,
        document: &'doc RawDocument<'doc>,
        manager: Option<&'a Plan>,
        wrap_scalar_pools: bool,
    ) -> Result<Transaction<'a, 'doc>, Refusal> {
        let mut declarations = Vec::new();
        for record in self
            .declarations
            .iter()
            .chain(manager.into_iter().flat_map(|plan| &plan.declarations))
        {
            record.descendants(&mut declarations);
        }
        let mut bindings = BTreeSet::new();
        declarations.retain(|record| bindings.insert(record.binding.as_str()));
        if declarations.len() > linked::MAX_DECLARATIONS {
            return Err(Refusal::OutputLimit);
        }
        let linked = if wrap_scalar_pools {
            linked::Construction::new_fresh(declarations, native, document, document)?
        } else {
            linked::Construction::new(declarations, native, document, document)?
        };
        Ok(Transaction {
            plan: self,
            manager,
            work: children::Construction::new(linked),
            native,
            original: document,
            scalar_references: BTreeMap::new(),
        })
    }
}

pub(in crate::conversion) struct Transaction<'a, 'doc> {
    plan: &'a Plan,
    manager: Option<&'a Plan>,
    work: children::Construction<'a, 'doc>,
    native: &'a ValidationPlan,
    original: &'doc RawDocument<'doc>,
    scalar_references: BTreeMap<&'a str, Vec<(String, String)>>,
}

impl<'a> Transaction<'a, '_> {
    pub(in crate::conversion) fn append_owner(
        &mut self,
        collection: &'a str,
        encoded: String,
    ) -> Result<(), Refusal> {
        self.work.linked.append(collection, encoded)
    }

    pub(in crate::conversion) fn project(
        &mut self,
        record: crate::raw_document::RawNode<'_>,
        pointers: (&str, &str),
        related_manager: bool,
        fields: &mut Vec<RecordPair>,
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        let plan = if related_manager {
            self.manager.ok_or(Refusal::Association)?
        } else {
            self.plan
        };
        for (declaration, prepared) in plan.declarations.iter().zip(&plan.prepared) {
            prepared.build(
                declaration,
                record,
                pointers,
                fields,
                &mut self.work,
                budget,
            )?;
        }
        for scalar in &plan.scalars {
            let uid = record
                .get(&scalar.rule.source)
                .map(|node| node.string().ok_or(Refusal::SourceValue))
                .transpose()?;
            let existing = scalar.existing(self.original, pointers.1, uid)?;
            let Some(uid) = uid else { continue };
            charge(
                budget,
                pointers.0.len()
                    + pointers.1.len()
                    + scalar.member.len()
                    + scalar.rule.target_collection.len()
                    + 256,
            )?;
            let pointer = format!("{}/{}", pointers.1, scalar.member.replace('.', "/"));
            let target = if let Some(target) = existing {
                self.native
                    .verify_constructed_inline_links(
                        &scalar.rule.binding,
                        &[(&pointer, target)],
                        self.original,
                    )
                    .map_err(|_| Refusal::Association)?;
                if self
                    .native
                    .has_competing_inline_reference(self.original, &pointer, target)
                {
                    return Err(Refusal::Association);
                }
                target.to_owned()
            } else {
                let target = self
                    .work
                    .linked
                    .next_pointer(&scalar.rule.target_collection)?;
                self.work.linked.append(
                    &scalar.rule.target_collection,
                    scalar.encode(uid, pointers.1, budget)?,
                )?;
                self.work.linked.insert_constructed_link(
                    scalar.rule.target_backlink.is_some(),
                    pointers.1,
                    &scalar.member,
                    target.as_str(),
                    budget,
                )?;
                target
            };
            fields.push(RecordPair {
                source: format!("{}/{}", pointers.0, scalar.rule.source),
                target: format!("{}/{}", target, scalar.rule.identity.replace('.', "/")),
            });
            self.scalar_references
                .entry(&scalar.rule.binding)
                .or_default()
                .push((pointer, target));
        }
        Ok(())
    }

    pub(in crate::conversion) fn publish(
        self,
        native: &ValidationPlan,
        candidate: String,
    ) -> Result<(String, Vec<SourceAdvisory>), Refusal> {
        let candidate = self.work.linked.publish(native, candidate)?;
        if !self.scalar_references.is_empty() {
            let document =
                RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
            for (binding, references) in self.scalar_references {
                let expected = references
                    .iter()
                    .map(|(pointer, target)| (pointer.as_str(), target.as_str()))
                    .collect::<Vec<_>>();
                native
                    .verify_constructed_inline_links(binding, &expected, &document)
                    .map_err(|_| Refusal::Association)?;
            }
        }
        Ok((candidate, self.work.source_advisories))
    }
}
