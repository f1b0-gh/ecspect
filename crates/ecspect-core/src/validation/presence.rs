//! Presence of source occurrences inside a shared native object collection.
use super::*;
use std::sync::Arc;

pub(super) struct Selection {
    pub(super) tag: String,
    pub(super) cases: BTreeSet<String>,
    pub(super) untagged: bool,
    pub(super) empty_array: bool,
    pub(super) marker: Option<String>,
    pub(super) max: Option<u64>,
}
pub(super) fn compile(
    path: &str,
    rule: &FieldRule,
    object: bool,
) -> Result<Option<Arc<Selection>>, Error> {
    let Some(selection) = &rule.presence else {
        return Ok(None);
    };
    let variant = rule
        .variant
        .as_ref()
        .ok_or_else(|| invalid(path, "presence selection requires a structural variant"))?;
    let cases: BTreeSet<_> = selection.cases.iter().cloned().collect();
    if !object
        || (!selection.untagged && cases.is_empty())
        || (selection.untagged && variant.required)
        || cases.len() != selection.cases.len()
        || cases.iter().any(|case| !variant.cases.contains_key(case))
        || (selection.empty_array && rule.cardinality != Cardinality::Array)
    {
        return Err(invalid(
            path,
            "presence requires unique known cases, compatible untagged and empty-array modes",
        ));
    }
    Ok(Some(Arc::new(Selection {
        tag: variant.field.clone(),
        cases,
        untagged: selection.untagged,
        empty_array: selection.empty_array,
        marker: selection.empty_marker.clone(),
        max: selection.max_occurrences,
    })))
}
pub(super) fn markers(fields: &BTreeMap<String, FieldRule>) -> Result<(), Error> {
    let mut used = BTreeSet::new();
    for (name, rule) in fields {
        if let Some(selection) = &rule.presence
            && let Some(marker) = &selection.empty_marker
        {
            let target = fields
                .get(marker)
                .ok_or_else(|| invalid(marker, "empty marker must be a declared sibling"))?;
            if !selection.empty_array
                || marker == name
                || !used.insert(marker)
                || target.cardinality != Cardinality::Scalar
                || target.presence.is_some()
                || target.allowed_values != [serde_json::Value::String("empty".into())]
            {
                return Err(invalid(
                    marker,
                    "empty marker requires a distinct exclusive scalar [empty] sibling",
                ));
            }
        }
    }
    Ok(())
}
impl Selection {
    fn selected(&self, node: RawNode<'_>) -> bool {
        if node.kind() != Kind::Object {
            return false;
        }
        match lookup(node, &self.tag) {
            Ok(Some(tag)) => tag.string().is_some_and(|tag| self.cases.contains(tag)),
            Ok(None) => self.untagged,
            Err(()) => false,
        }
    }
    fn count(&self, node: RawNode<'_>) -> u64 {
        node.items().map_or_else(
            || u64::from(self.selected(node)),
            |items| items.filter(|n| self.selected(*n)).count() as u64,
        )
    }
    pub(super) fn present(&self, parent: RawNode<'_>, name: &str) -> bool {
        let Ok(Some(value)) = lookup(parent, name) else {
            return false;
        };
        self.count(value)>0 || value.items().is_some_and(|mut items| {
            (self.empty_array && items.next().is_none())
                || self.marker.as_ref().is_some_and(|marker|matches!(lookup(parent,marker),Ok(Some(n)) if n.string()==Some("empty")))
        })
    }
    pub(super) fn check(
        &self,
        parent: RawNode<'_>,
        name: &str,
        path: &str,
        out: &mut Vec<Diagnostic>,
    ) {
        let value = lookup(parent, name).ok().flatten();
        if let Some(value) = value
            && self.max.is_some_and(|max| self.count(value) > max)
        {
            diagnostic(
                out,
                "presence_count",
                &pointer(path, name),
                "selected source occurrences exceed maximum",
            );
        }
        if let Some(marker) = &self.marker
            && matches!(lookup(parent, marker), Ok(Some(_)))
            && !value.is_some_and(|n| n.items().is_some() && self.count(n) == 0)
        {
            diagnostic(
                out,
                "empty_marker",
                &pointer(path, marker),
                "empty marker requires a collection without selected occurrences",
            );
        }
    }
}
impl Body {
    pub(super) fn field_at(&self, path: &str) -> Option<&Field> {
        self.fields.get(path).or_else(|| {
            self.fields.iter().find_map(|(name, field)| {
                let suffix = path.strip_prefix(&format!("{name}."))?;
                field.body.as_ref()?.field_at(suffix)
            })
        })
    }
    pub(super) fn present(&self, node: RawNode<'_>, path: &str) -> bool {
        if let Some(field) = self.fields.get(path) {
            return field.presence.as_ref().map_or_else(
                || matches!(lookup(node, path), Ok(Some(_))),
                |p| p.present(node, path),
            );
        }
        self.fields.iter().any(|(name, field)| {
            let Some(suffix) = path.strip_prefix(&format!("{name}.")) else {
                return false;
            };
            field.body.as_ref().is_some_and(|body| {
                lookup(node, name)
                    .ok()
                    .flatten()
                    .is_some_and(|n| body.present(n, suffix))
            })
        })
    }
    pub(super) fn inherit_presence(&mut self, common: &Body) -> Result<(), Error> {
        for (name, field) in &mut self.fields {
            if field.presence.is_some() {
                return Err(invalid(
                    name,
                    "conditional body cannot redefine source presence",
                ));
            }
            if let Some(source) = common.field_at(name) {
                field.presence = source.presence.as_ref().map(Arc::clone);
                if let (Some(body), Some(source)) = (&mut field.body, &source.body) {
                    body.inherit_presence(source)?;
                }
            }
        }
        for variant in &mut self.variants {
            variant.inherit_presence(common)?;
        }
        Ok(())
    }
}
