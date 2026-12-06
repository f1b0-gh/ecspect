//! Explicit field-key interpretation; never inferred from incoming JSON.
mod adaptation;
use crate::Error;
pub use adaptation::AdaptedDocument;
use std::collections::{BTreeMap, btree_map::Entry};

/// Interpretation of keys below a declared field, independent of cardinality.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum KeyBoundary {
    /// Declared child paths can be expanded.
    Structural,
    /// Child keys are literal, including their dots.
    Dictionary,
    /// The entire value is preserved without interpreting its contents.
    Opaque,
    /// Primitive or specialized value with no declared structural children.
    Leaf,
}

#[derive(Debug)]
struct Node {
    kind: KeyBoundary,
    explicit: bool,
    children: BTreeMap<String, Node>,
}
impl Default for Node {
    fn default() -> Self {
        Self {
            kind: KeyBoundary::Structural,
            explicit: false,
            children: BTreeMap::new(),
        }
    }
}

/// Bounded interpretation policy compiled from an admitted schema.
/// It grants no validation or publication approval.
#[derive(Debug)]
pub struct FlatKeyPolicy {
    root: Node,
    nodes: usize,
    key_bytes: usize,
}
impl Default for FlatKeyPolicy {
    fn default() -> Self {
        Self {
            root: Node::default(),
            nodes: 1,
            key_bytes: 0,
        }
    }
}
impl FlatKeyPolicy {
    /// Inspect a logical field path. Dictionary entries are not structural fields.
    pub fn boundary(&self, path: &str) -> Option<KeyBoundary> {
        let mut node = &self.root;
        for segment in path.split('.') {
            if node.kind != KeyBoundary::Structural {
                return None;
            }
            node = node.children.get(segment)?;
        }
        Some(node.kind)
    }

    // Builder mutations are private. On any error the caller discards the policy.
    pub(crate) fn insert(&mut self, path: &str, kind: KeyBoundary) -> Result<(), Error> {
        if path.len() > 4096 || path.split('.').count() > 64 || path.split('.').any(str::is_empty) {
            return Err(invalid(path, "invalid or excessive field path"));
        }
        let mut node = &mut self.root;
        let mut segments = path.split('.').peekable();
        while let Some(segment) = segments.next() {
            if node.kind == KeyBoundary::Dictionary
                && segments.peek().is_none()
                && kind == KeyBoundary::Leaf
            {
                return Ok(());
            }
            if node.kind != KeyBoundary::Structural {
                return Err(invalid(
                    path,
                    "descendant crosses a literal or leaf boundary",
                ));
            }
            node = match node.children.entry(segment.into()) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(entry) => {
                    if self.nodes >= 65_536 || segment.len() > 16 * 1024 * 1024 - self.key_bytes {
                        return Err(invalid(path, "field policy resource limit exceeded"));
                    }
                    self.nodes += 1;
                    self.key_bytes += segment.len();
                    entry.insert(Node::default())
                }
            };
        }
        if node.explicit && node.kind != kind {
            return Err(invalid(path, "conflicting field boundaries"));
        }
        if kind != KeyBoundary::Structural && !node.children.is_empty() {
            if kind != KeyBoundary::Dictionary
                || node
                    .children
                    .values()
                    .any(|child| child.kind != KeyBoundary::Leaf || !child.children.is_empty())
            {
                return Err(invalid(
                    path,
                    "field boundary conflicts with declared descendants",
                ));
            }
            // Direct leaf refinements restrict literal dictionary entries. Counters
            // remain conservative: clearing them never replenishes the build budget.
            node.children.clear();
        }
        node.kind = kind;
        node.explicit = true;
        Ok(())
    }
}
fn invalid(path: &str, reason: &str) -> Error {
    Error::Invalid(format!("flat key policy {path}: {reason}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_key_policy_creates_structural_ancestors() -> Result<(), Error> {
        let mut policy = FlatKeyPolicy::default();
        policy.insert("process.parent.pid", KeyBoundary::Leaf)?;
        assert_eq!(policy.boundary("process"), Some(KeyBoundary::Structural));
        assert_eq!(
            policy.boundary("process.parent"),
            Some(KeyBoundary::Structural)
        );
        assert_eq!(
            policy.boundary("process.parent.pid"),
            Some(KeyBoundary::Leaf)
        );
        assert_eq!(policy.boundary("process.unknown"), None);
        Ok(())
    }

    #[test]
    fn flat_key_policy_refuses_conflicting_boundaries_and_opaque_descendants() -> Result<(), Error>
    {
        for (first, second) in [
            (KeyBoundary::Dictionary, KeyBoundary::Structural),
            (KeyBoundary::Opaque, KeyBoundary::Structural),
            (KeyBoundary::Leaf, KeyBoundary::Opaque),
        ] {
            let mut policy = FlatKeyPolicy::default();
            policy.insert("value", first)?;
            assert!(policy.insert("value", second).is_err());
        }
        for kind in [KeyBoundary::Leaf, KeyBoundary::Opaque] {
            let mut policy = FlatKeyPolicy::default();
            policy.insert("value", kind)?;
            assert!(policy.insert("value.child", KeyBoundary::Leaf).is_err());
        }
        Ok(())
    }

    #[test]
    fn flat_key_policy_preserves_dictionary_key_refinements_in_both_orders() -> Result<(), Error> {
        for reverse in [false, true] {
            let mut policy = FlatKeyPolicy::default();
            let mut fields = [
                ("labels", KeyBoundary::Dictionary),
                ("labels.name", KeyBoundary::Leaf),
            ];
            if reverse {
                fields.reverse();
            }
            for (path, kind) in fields {
                policy.insert(path, kind)?;
            }
            assert_eq!(policy.boundary("labels"), Some(KeyBoundary::Dictionary));
            assert_eq!(policy.boundary("labels.name"), None);
        }
        Ok(())
    }

    #[test]
    fn flat_key_policy_accepts_boundaries_and_bounds_implicit_nodes() -> Result<(), Error> {
        let mut policy = FlatKeyPolicy::default();
        policy.insert(&["x"; 64].join("."), KeyBoundary::Leaf)?;
        policy.insert(&"x".repeat(4096), KeyBoundary::Leaf)?;
        let mut large = FlatKeyPolicy::default();
        for number in 0..65_535 {
            large.insert(&format!("field_{number}"), KeyBoundary::Leaf)?;
        }
        assert!(large.insert("one_more", KeyBoundary::Leaf).is_err());
        Ok(())
    }

    #[test]
    fn flat_key_policy_refuses_unbounded_or_empty_segments() {
        for path in [
            String::new(),
            "a..b".into(),
            ".a".into(),
            "a.".into(),
            "x.".repeat(64) + "leaf",
            "x".repeat(4097),
        ] {
            assert!(
                FlatKeyPolicy::default()
                    .insert(&path, KeyBoundary::Leaf)
                    .is_err(),
                "{path}"
            );
        }
    }
}
