//! One-to-many native links retain row identity and exact original target nodes.
use super::*;

/// Rows grouped by their original native owner, preserving link-table order.
/// An eligible owner can have no rows. Equal targets and equal payloads are never
/// deduplicated. This index does not infer a source occurrence from a row position.
/// Shares the scalar index's bounds: 4096 rows/candidates and 1 MiB accounting.
pub struct NativeRecordLinkGroups<'a> {
    owners: BTreeSet<String>,
    records: BTreeMap<&'a str, Vec<NativeLinkedRecord<'a>>>,
}

impl<'a> NativeRecordLinkGroups<'a> {
    pub fn contains_owner(&self, pointer: &str) -> bool {
        self.owners.contains(pointer)
    }

    /// Return all original rows; an eligible owner with no rows has an empty slice.
    ///
    /// # Errors
    /// The owner must belong to the intersection of all binding component selections.
    pub fn resolve(&self, pointer: &str) -> Result<&[NativeLinkedRecord<'a>], Error> {
        if !self.contains_owner(pointer) {
            return Err(invalid(
                pointer,
                "record link owner outside native selection",
            ));
        }
        Ok(self.records.get(pointer).map(Vec::as_slice).unwrap_or(&[]))
    }

    pub(in crate::validation) fn intersect(&mut self, other: Self) -> Result<(), Error> {
        if self.records.len() != other.records.len()
            || self.records.iter().any(|(owner, records)| {
                other.records.get(owner).is_none_or(|rows| {
                    records.len() != rows.len()
                        || records.iter().zip(rows).any(|(a, b)| {
                            a.link_pointer != b.link_pointer || a.target_pointer != b.target_pointer
                        })
                })
            })
        {
            return Err(invalid("record link", "binding components disagree"));
        }
        self.owners.retain(|owner| other.owners.contains(owner));
        Ok(())
    }
}

impl Collection {
    pub(super) fn groups<'a>(
        &self,
        owner: &str,
        target: &str,
        root: RawNode<'a>,
    ) -> Result<NativeRecordLinkGroups<'a>, Error> {
        self.object_endpoints(owner, target)?;
        let (rows, owners, mut budget) = self.checked_rows(owner, root)?;
        let mut records: BTreeMap<&str, Vec<NativeLinkedRecord<'a>>> = BTreeMap::new();
        let base = pointer("", &self.path);
        for (i, row) in rows
            .and_then(RawNode::items)
            .into_iter()
            .flatten()
            .enumerate()
        {
            let from = row
                .get(owner)
                .and_then(RawNode::string)
                .ok_or_else(|| invalid(owner, "scalar owner reference missing"))?;
            let to = row
                .get(target)
                .and_then(RawNode::string)
                .ok_or_else(|| invalid(target, "scalar target reference missing"))?;
            // Include group vector/index overhead as well as the owned row pointer.
            charge(&mut budget, base.len().saturating_add(224))?;
            let node = resolve_pointer(root, to)
                .filter(|n| n.kind() == Kind::Object)
                .ok_or_else(|| invalid(to, "linked object missing"))?;
            records.entry(from).or_default().push(NativeLinkedRecord {
                link_pointer: format!("{base}/{i}"),
                target_pointer: to,
                target: node,
            });
        }
        Ok(NativeRecordLinkGroups { owners, records })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_intersection_keeps_rows_and_rejects_missing_reordered_or_retargeted_rows()
    -> Result<(), Error> {
        let doc = RawDocument::parse(br#"{"id":"same"}"#)?;
        let make = |owners: &[&str], rows: &[(&str, &'static str)]| NativeRecordLinkGroups {
            owners: owners.iter().map(|s| (*s).to_owned()).collect(),
            records: BTreeMap::from([(
                "/owner/0",
                rows.iter()
                    .map(|(row, target)| NativeLinkedRecord {
                        link_pointer: (*row).into(),
                        target_pointer: target,
                        target: doc.root(),
                    })
                    .collect(),
            )]),
        };
        let rows = [("/links/0", "/target/0"), ("/links/2", "/target/0")];
        let mut index = make(&["/owner/0", "/owner/1"], &rows);
        index.intersect(make(&["/owner/0", "/owner/2"], &rows))?;
        assert_eq!(index.resolve("/owner/0")?.len(), 2);
        assert!(index.resolve("/owner/1").is_err());
        assert!(index.resolve("/owner/2").is_err());
        for bad in [
            vec![rows[0]],
            vec![rows[1], rows[0]],
            vec![("/links/0", "/target/1"), rows[1]],
            vec![("/links/1", "/target/0"), rows[1]],
        ] {
            assert!(index.intersect(make(&["/owner/0"], &bad)).is_err());
        }
        let empty = NativeRecordLinkGroups {
            owners: BTreeSet::new(),
            records: BTreeMap::new(),
        };
        assert!(index.intersect(empty).is_err());
        Ok(())
    }
}
