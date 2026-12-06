use super::*;

pub(super) struct CaseCount {
    pub(super) selector: String,
    pub(super) case: String,
    pub(super) min: u64,
    pub(super) max: Option<u64>,
}
pub(super) fn counts(
    path: &str,
    rule: &FieldRule,
    object: bool,
    array: bool,
) -> Result<Vec<CaseCount>, Error> {
    if rule.variant_counts.is_empty() {
        return Ok(Vec::new());
    }
    let variant = rule
        .variant
        .as_ref()
        .ok_or_else(|| invalid(path, "variant counts require a structural variant"))?;
    if !object || !array {
        return Err(invalid(path, "variant counts require an object collection"));
    }
    rule.variant_counts
        .iter()
        .map(|(case, bounds)| {
            if !variant.cases.contains_key(case)
                || (bounds.min.is_none() && bounds.max.is_none())
                || bounds
                    .min
                    .zip(bounds.max)
                    .is_some_and(|(min, max)| min > max)
            {
                return Err(invalid(
                    path,
                    "known case and nonempty ordered occurrence bounds required",
                ));
            }
            Ok(CaseCount {
                selector: variant.field.clone(),
                case: case.clone(),
                min: bounds.min.unwrap_or(0),
                max: bounds.max,
            })
        })
        .collect()
}
impl CaseCount {
    pub(super) fn validate(&self, node: RawNode<'_>, path: &str, out: &mut Vec<Diagnostic>) {
        let matches = |node| matches!(lookup(node, &self.selector),Ok(Some(tag)) if tag.string()==Some(self.case.as_str()));
        let count = if let Some(items) = node.items() {
            items.filter(|n| matches(*n)).count() as u64
        } else {
            u64::from(matches(node))
        };
        if count < self.min || self.max.is_some_and(|max| count > max) {
            diagnostic(
                out,
                "variant_count",
                path,
                &format!("occurrences of {} outside bounds", self.case),
            );
        }
    }
}
