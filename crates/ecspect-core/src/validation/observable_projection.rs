//! Check one projected fact against the active compiled field bodies.
//! Unrelated presence requirements and event classification remain separate gates.
use super::{Body, Field, Kind, RawNode, Shape, lookup, pointer};

fn suffix<'a>(path: &'a str, prefix: &str) -> Option<&'a str> {
    path.strip_prefix(prefix)
        .filter(|rest| rest.is_empty() || rest.starts_with('/'))
}

impl Body {
    // Ok(true): declared and valid; Ok(false): no declaration in this body;
    // Err: a restriction rejects the fact. Refinements conjoin, coverage unions.
    pub(super) fn observable_projection(&self, root: RawNode<'_>, path: &str) -> Result<bool, ()> {
        if root.kind() != Kind::Object
            || self
                .forbidden
                .iter()
                .any(|field| suffix(path, &pointer("", &field.path)).is_some())
        {
            return Err(());
        }
        let mut declared = false;
        for (name, field) in &self.fields {
            if let Some(rest) = suffix(path, &pointer("", name)) {
                let value = lookup(root, name)?.ok_or(())?;
                declared |= field.observable_projection(value, rest)?;
            }
        }
        for (trigger, body) in &self.when_present {
            if self.present(root, trigger) {
                declared |= body.observable_projection(root, path)?;
            }
        }
        for variant in &self.variants {
            declared |= variant.observable_projection(root, path)?;
        }
        Ok(declared)
    }
}

impl Field {
    fn observable_projection(&self, mut value: RawNode<'_>, mut path: &str) -> Result<bool, ()> {
        if path.is_empty() {
            let mut diagnostics = Vec::new();
            self.validate(value, "", &mut diagnostics);
            return if diagnostics.is_empty() {
                Ok(true)
            } else {
                Err(())
            };
        }
        if value.kind() == Kind::Array {
            if self.shape == Shape::Scalar {
                return Err(());
            }
            let (index, rest) = path
                .strip_prefix('/')
                .ok_or(())?
                .split_once('/')
                .ok_or(())?;
            let offset = index.parse::<usize>().map_err(|_| ())?;
            if index != offset.to_string() {
                return Err(());
            }
            value = value
                .items()
                .and_then(|mut items| items.nth(offset))
                .ok_or(())?;
            path = &path[index.len() + 1..];
            // The slice includes the slash before the descendant; never combine
            // different array elements while checking the projected occurrence.
            if rest.is_empty() {
                return Err(());
            }
        } else if self.shape == Shape::Array {
            return Err(());
        }
        self.body
            .as_ref()
            .ok_or(())?
            .observable_projection(value, path)
    }
}
