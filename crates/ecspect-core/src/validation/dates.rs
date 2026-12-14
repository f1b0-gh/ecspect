//! Check epoch encoding against all potentially overlapping literal restrictions.
use super::*;
use crate::model::fields::TaggedVariant;
#[derive(Clone)]
struct Branch<'a> {
    variant: &'a TaggedVariant,
    case: Option<&'a str>,
    prefix: String,
    selectable: bool,
}
struct Leaf<'a> {
    path: String,
    rule: &'a FieldRule,
    branches: Vec<Branch<'a>>,
}
#[derive(Default)]
pub(super) struct Dates<'a> {
    leaves: Vec<Leaf<'a>>,
    branches: Vec<Branch<'a>>,
}
impl<'a> Dates<'a> {
    fn fields(
        &mut self,
        prefix: &str,
        fields: &'a BTreeMap<String, FieldRule>,
        conditional: bool,
    ) -> Result<(), Error> {
        for (relative, rule) in fields {
            let path = full(prefix, relative);
            if conditional && rule.date_encoding.is_some() {
                return Err(invalid(
                    &path,
                    "date_encoding cannot be declared beneath if_present or value_variants",
                ));
            }
            if rule.date_encoding.is_some()
                || !rule.allowed_values.is_empty()
                || rule.contains_any.is_some()
            {
                self.leaves.push(Leaf {
                    path: path.clone(),
                    rule,
                    branches: self.branches.clone(),
                });
            }
            self.fields(&path, &rule.fields, conditional)?;
            if let Some(variant) = &rule.variant {
                self.variant(&path, variant, conditional, true)?;
            }
            for variant in &rule.value_variants {
                self.variant(&path, variant, true, false)?;
            }
        }
        Ok(())
    }
    fn variant(
        &mut self,
        prefix: &str,
        variant: &'a TaggedVariant,
        conditional: bool,
        selectable: bool,
    ) -> Result<(), Error> {
        for (case, body) in variant
            .cases
            .iter()
            .map(|(name, body)| (Some(name.as_str()), body))
            .chain(variant.untagged.iter().map(|body| (None, body)))
        {
            self.branches.push(Branch {
                variant,
                case,
                prefix: prefix.into(),
                selectable,
            });
            self.fields(prefix, &body.fields, conditional)?;
            if let Some(nested) = &body.variant {
                self.variant(prefix, nested, conditional, false)?;
            }
            self.branches.pop();
        }
        Ok(())
    }
}
pub(super) fn collect(schema: &FieldSchema) -> Result<Dates<'_>, Error> {
    let mut dates = Dates::default();
    dates.fields("", &schema.fields, false)?;
    if let Some(variant) = &schema.variant {
        dates.variant("", variant, false, false)?;
    }
    for variant in &schema.value_variants {
        dates.variant("", variant, true, false)?;
    }
    for condition in schema.if_present.values() {
        dates.fields("", &condition.fields, true)?;
    }
    Ok(dates)
}
pub(super) fn check(schema: &FieldSchema) -> Result<(), Error> {
    let dates = collect(schema)?;
    for epoch in dates
        .leaves
        .iter()
        .filter(|leaf| leaf.rule.date_encoding.is_some())
    {
        for leaf in dates.leaves.iter().filter(|leaf| leaf.path == epoch.path) {
            let overlaps = epoch.branches.iter().all(|a| {
                leaf.branches
                    .iter()
                    .all(|b| !std::ptr::eq(a.variant, b.variant) || a.case == b.case)
            });
            if overlaps
                && leaf
                    .rule
                    .allowed_values
                    .iter()
                    .chain(leaf.rule.contains_any.iter().flatten())
                    .any(|v| v.as_i64().is_none())
            {
                return Err(invalid(
                    &leaf.path,
                    "epoch_millis overlaps a non-i64 literal restriction",
                ));
            }
        }
    }
    Ok(())
}

/// Event format mirrors the pinned RFC3339 validator, including year zero and
/// arbitrary fractional precision. Leap seconds must occupy UTC 23:59:60.
pub(super) fn text_valid(value: &str) -> bool {
    use chrono::Timelike;
    if !value.is_ascii() || !matches!(value.as_bytes().get(10), Some(b'T' | b't')) {
        return false;
    }
    let Ok(date) = chrono::DateTime::parse_from_rfc3339(value) else {
        return false;
    };
    let utc = date.with_timezone(&chrono::Utc);
    date.nanosecond() < 1_000_000_000 || (utc.hour() == 23 && utc.minute() == 59)
}
/// Declaration literals model exact known instants, a narrower domain than
/// JSON Schema's event date-time format. Do not silently round subnanoseconds.
pub(super) fn literal_valid(value: &str) -> bool {
    if !text_valid(value)
        || value.starts_with("0000-")
        || value.ends_with("-00:00")
        || value.as_bytes().get(17..19) == Some(b"60")
    {
        return false;
    }
    let fraction = value.get(19..).and_then(|rest| rest.strip_prefix('.'));
    fraction.is_none_or(|digits| digits.bytes().take_while(u8::is_ascii_digit).count() <= 9)
}

impl Dates<'_> {
    pub(super) fn check_text_route(
        &self,
        spec: &crate::model::relations::LinkTargetSpec,
    ) -> Result<(), Error> {
        use crate::model::relations::{LinkTargetSpec, LinkVariantSpec};
        let (root, selection, descent) = match spec {
            LinkTargetSpec::Root(root) => (root.as_str(), None, &[][..]),
            LinkTargetSpec::Options(o) => {
                (o.root.as_str(), o.variant.as_ref(), o.descend.as_slice())
            }
        };
        let mut path = root.to_owned();
        let mut selected = BTreeMap::new();
        if let Some(selection) = selection {
            selected.insert(path.clone(), selection);
        }
        for step in descent {
            path = full(&path, &step.field);
            if let Some(selection) = &step.variant {
                selected.insert(path.clone(), selection);
            }
        }
        for leaf in &self.leaves {
            if leaf.path != path || leaf.rule.date_encoding.is_none() {
                continue;
            }
            let possible = leaf.branches.iter().all(|branch| {
                if !branch.selectable {
                    return true;
                }
                match selected.get(&branch.prefix) {
                    None => true,
                    Some(LinkVariantSpec::Name(name)) => branch.case == Some(name.as_str()),
                    Some(LinkVariantSpec::Selection(selection)) => match branch.case {
                        Some(name) => selection.cases.iter().any(|case| case == name),
                        None => selection.untagged,
                    },
                }
            });
            if possible {
                return Err(invalid(
                    &path,
                    "date_text route can reach an epoch_millis encoding",
                ));
            }
        }
        Ok(())
    }
}
