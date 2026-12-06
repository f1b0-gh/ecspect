//! Reusable original-document associations, using the native table validator.
use super::*;
use crate::raw_document::RawDocument;
mod groups;
pub use groups::NativeRecordLinkGroups;

const MAX_ENTRIES: usize = 4096;
const INDEX_BUDGET: usize = 1024 * 1024;

/// One explicitly linked occurrence. Values borrow the original exact-number document.
pub struct NativeLinkedRecord<'a> {
    pub link_pointer: String,
    pub target_pointer: &'a str,
    pub target: RawNode<'a>,
}

/// An index of one scalar object binding in one document. Equal values or IDs
/// never merge occurrences. Building it checks all rows of this binding, not
/// the full event. At most 4096 rows and candidates per endpoint are admitted;
/// pointers and entry overhead are charged to a shared 1 MiB index budget.
pub struct NativeRecordLinkIndex<'a> {
    owners: BTreeSet<String>,
    records: BTreeMap<&'a str, NativeLinkedRecord<'a>>,
}
impl<'a> NativeRecordLinkIndex<'a> {
    pub fn contains_owner(&self, pointer: &str) -> bool {
        self.owners.contains(pointer)
    }
    /// A selected owner without a row returns `None`; an ineligible or missing
    /// owner is an error, never proof that no association exists.
    ///
    /// # Errors
    /// The pointer must designate an original owner admitted by every binding component.
    pub fn resolve(&self, pointer: &str) -> Result<Option<&NativeLinkedRecord<'a>>, Error> {
        if !self.contains_owner(pointer) {
            return Err(invalid(
                pointer,
                "record link owner outside native selection",
            ));
        }
        Ok(self.records.get(pointer))
    }
    pub(in crate::validation) fn intersect(&mut self, other: Self) -> Result<(), Error> {
        if self.records.len() != other.records.len()
            || self.records.iter().any(|(key, record)| {
                other.records.get(key).is_none_or(|r| {
                    r.link_pointer != record.link_pointer
                        || r.target_pointer != record.target_pointer
                })
            })
        {
            return Err(invalid("record link", "binding components disagree"));
        }
        self.owners.retain(|p| other.owners.contains(p));
        Ok(())
    }
}
fn charge(budget: &mut usize, bytes: usize) -> Result<(), Error> {
    *budget = budget
        .checked_sub(bytes)
        .ok_or_else(|| invalid("record link", "index budget exceeded"))?;
    Ok(())
}
impl Endpoint {
    fn bounded_candidates(
        &self,
        root: RawNode<'_>,
        budget: &mut usize,
    ) -> Result<BTreeSet<String>, Error> {
        let mut candidates = BTreeSet::new();
        for target in &self.routes {
            target
                .route
                .visit_bounded(root, budget, |node, path, budget| {
                    if target.predicate.as_ref().is_some_and(|p| !p.matches(node))
                        || candidates.contains(path)
                    {
                        return Ok(());
                    }
                    if candidates.len() == MAX_ENTRIES {
                        return Err(invalid("record link", "candidate index budget exceeded"));
                    }
                    charge(budget, path.len().saturating_add(128))?;
                    candidates.insert(path.to_owned());
                    Ok(())
                })?;
        }
        Ok(candidates)
    }
}
impl Collection {
    fn object_endpoints(&self, owner: &str, target: &str) -> Result<(&Endpoint, &Endpoint), Error> {
        let from = self
            .endpoints
            .get(owner)
            .ok_or_else(|| invalid(owner, "record link endpoint missing"))?;
        let to = self
            .endpoints
            .get(target)
            .ok_or_else(|| invalid(target, "record link endpoint missing"))?;
        if owner == target
            || from.many
            || to.many
            || [from, to]
                .iter()
                .any(|e| e.routes.iter().any(|t| !t.route.is_object()))
        {
            return Err(invalid(
                &self.path,
                "distinct scalar object endpoints required",
            ));
        }
        Ok((from, to))
    }

    fn scalar_endpoints(&self, owner: &str, target: &str) -> Result<(&Endpoint, &Endpoint), Error> {
        let (from, to) = self.object_endpoints(owner, target)?;
        if !from.unique {
            return Err(invalid(
                &self.path,
                "scalar record index requires a unique owner",
            ));
        }
        Ok((from, to))
    }

    fn checked_rows<'a>(
        &self,
        owner: &str,
        root: RawNode<'a>,
    ) -> Result<(Option<RawNode<'a>>, BTreeSet<String>, usize), Error> {
        let rows = lookup(root, &self.path)
            .map_err(|()| invalid(&self.path, "link collection parent must be an object"))?;
        let items = rows
            .map(|node| {
                node.items()
                    .ok_or_else(|| invalid(&self.path, "link collection must be an array"))
            })
            .transpose()?;
        if items
            .as_ref()
            .is_some_and(|items| items.len() > MAX_ENTRIES)
        {
            return Err(invalid(&self.path, "link row index budget exceeded"));
        }
        let mut budget = INDEX_BUDGET;
        let mut candidates = BTreeMap::new();
        for (name, endpoint) in &self.endpoints {
            charge(&mut budget, name.len().saturating_add(128))?;
            candidates.insert(
                name.as_str(),
                endpoint.bounded_candidates(root, &mut budget)?,
            );
        }
        if let Some(rows) = rows {
            let mut failure = None;
            self.validate_rows(
                rows.items()
                    .ok_or_else(|| invalid(&self.path, "link array required"))?,
                &candidates,
                &mut |_, path, message| {
                    if failure.is_none() {
                        failure = Some(invalid(path, message));
                    }
                },
            );
            if let Some(error) = failure {
                return Err(error);
            }
        }

        let owners = candidates
            .remove(owner)
            .ok_or_else(|| invalid(owner, "owner index missing"))?;
        drop(candidates);
        Ok((rows, owners, budget))
    }

    fn index<'a>(
        &self,
        owner: &str,
        target: &str,
        root: RawNode<'a>,
    ) -> Result<NativeRecordLinkIndex<'a>, Error> {
        self.scalar_endpoints(owner, target)?;
        let (rows, owners, mut budget) = self.checked_rows(owner, root)?;
        let items = rows.and_then(RawNode::items);
        let mut records = BTreeMap::new();
        let base = pointer("", &self.path);
        for (i, row) in items.into_iter().flatten().enumerate() {
            let from = row
                .get(owner)
                .and_then(RawNode::string)
                .ok_or_else(|| invalid(owner, "scalar owner reference missing"))?;
            let to = row
                .get(target)
                .and_then(RawNode::string)
                .ok_or_else(|| invalid(target, "scalar target reference missing"))?;
            charge(&mut budget, base.len().saturating_add(160))?;
            let target_node = resolve_pointer(root, to)
                .filter(|n| n.kind() == Kind::Object)
                .ok_or_else(|| invalid(to, "linked object missing"))?;
            if records
                .insert(
                    from,
                    NativeLinkedRecord {
                        link_pointer: format!("{base}/{i}"),
                        target_pointer: to,
                        target: target_node,
                    },
                )
                .is_some()
            {
                return Err(invalid(from, "duplicate record link owner"));
            }
        }
        Ok(NativeRecordLinkIndex { owners, records })
    }
}
impl SchemaPlan {
    pub(in crate::validation) fn has_record_link(&self, binding: &str) -> bool {
        self.links.iter().any(|c| c.path == binding)
    }
    pub(in crate::validation) fn check_record_link_construction(
        &self,
        binding: &str,
        owner: (&str, &str),
        target: (&str, &str),
        scope: (&str, &str),
        source_array: bool,
    ) -> Result<(), Error> {
        let collection = self
            .links
            .iter()
            .find(|c| c.path == binding)
            .ok_or_else(|| invalid(binding, "record link binding missing"))?;
        let (from, to) = if source_array {
            collection.object_endpoints(owner.0, target.0)?
        } else {
            collection.scalar_endpoints(owner.0, target.0)?
        };
        if collection.endpoints.len() != 2
            || !from
                .routes
                .iter()
                .any(|t| t.route.matches_link_record_path(owner.1, None))
            || !to
                .routes
                .iter()
                .any(|t| t.route.matches_link_record_path(target.1, Some(scope)))
        {
            return Err(invalid(
                binding,
                "record link endpoints do not select the declared owner and target",
            ));
        }
        Ok(())
    }

    pub(in crate::validation) fn check_grouped_record_link_construction(
        &self,
        binding: &str,
        owner: (&str, &str),
        target: (&str, &str),
        scope: (&str, &str),
    ) -> Result<(), Error> {
        let collection = self
            .links
            .iter()
            .find(|link| link.path == binding)
            .ok_or_else(|| invalid(binding, "grouped record link binding missing"))?;
        let from = collection
            .endpoints
            .get(owner.0)
            .ok_or_else(|| invalid(owner.0, "grouped record link owner missing"))?;
        let to = collection
            .endpoints
            .get(target.0)
            .ok_or_else(|| invalid(target.0, "grouped record link target missing"))?;
        if owner.0 == target.0
            || collection.endpoints.len() != 2
            || from.many
            || !from.unique
            || !to.many
            || from.within.is_some()
            || to.within.is_some()
            || from.routes.len() != 1
            || to.routes.len() != 1
            || !from.routes.iter().all(|route| {
                route.route.is_object() && route.route.matches_link_record_path(owner.1, None)
            })
            || !to.routes.iter().all(|route| {
                route.route.is_object()
                    && route.route.matches_link_record_path(target.1, None)
                    && route.route.requires_link_record_scope(scope)
            })
        {
            return Err(invalid(
                binding,
                "grouped link requires a unique owner and ordered object targets",
            ));
        }
        Ok(())
    }

    /// Index all rows of a scalar object binding, grouped by original owner.
    /// The row order is native link-table order, not proof of source-array order.
    ///
    /// # Errors
    /// Refuses unknown bindings, unsupported endpoints, invalid rows or index limits.
    pub fn record_link_groups<'a>(
        &self,
        binding: &str,
        owner: &str,
        target: &str,
        document: &'a RawDocument<'_>,
    ) -> Result<NativeRecordLinkGroups<'a>, Error> {
        self.links
            .iter()
            .find(|c| c.path == binding)
            .ok_or_else(|| invalid(binding, "record link binding missing"))?
            .groups(owner, target, document.root())
    }

    /// Read a declared scalar object association without guessing from field values.
    /// Checks every row using the same target predicates, ownership and uniqueness
    /// rules as `validate`. Does not validate other bindings or the full document.
    ///
    /// # Errors
    /// Refuses unknown bindings, unsupported endpoint domains, invalid tables or budget exhaustion.
    pub fn record_link_index<'a>(
        &self,
        binding: &str,
        owner: &str,
        target: &str,
        document: &'a RawDocument<'_>,
    ) -> Result<NativeRecordLinkIndex<'a>, Error> {
        self.links
            .iter()
            .find(|c| c.path == binding)
            .ok_or_else(|| invalid(binding, "record link binding missing"))?
            .index(owner, target, document.root())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn composed_link_indices_intersect_owners_and_refuse_different_rows() -> Result<(), Error> {
        let doc = RawDocument::parse(br#"{"id":"exact"}"#)?;
        let make = |owners: &[&str], target: &'static str, row: &str| NativeRecordLinkIndex {
            owners: owners.iter().map(|s| (*s).to_owned()).collect(),
            records: BTreeMap::from([(
                "/source/0",
                NativeLinkedRecord {
                    link_pointer: row.into(),
                    target_pointer: target,
                    target: doc.root(),
                },
            )]),
        };
        let mut first = make(&["/source/0", "/source/1"], "/target/0", "/links/0");
        first.intersect(make(&["/source/0", "/source/2"], "/target/0", "/links/0"))?;
        assert_eq!(
            first.resolve("/source/0")?.map(|r| r.target_pointer),
            Some("/target/0")
        );
        assert!(first.resolve("/source/1").is_err());
        assert!(first.resolve("/source/2").is_err());
        assert!(
            first
                .intersect(make(&["/source/0"], "/target/1", "/links/0"))
                .is_err()
        );
        assert!(
            first
                .intersect(make(&["/source/0"], "/target/0", "/links/1"))
                .is_err()
        );
        Ok(())
    }
}
