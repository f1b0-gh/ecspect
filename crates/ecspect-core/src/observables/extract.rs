//! Bounded execution of checked catalogue associations against one logical event.
use super::Plan;
use super::{Association, AssociationRelation, ResolvedObservable, StringComparison, ValueType};
use crate::raw_document::{Kind, RawDocument, RawNode};
use crate::validation::geo::Geo;
use serde::Serialize;
use std::sync::Arc;
mod value;
use std::{collections::BTreeMap, error::Error, fmt};
pub use value::ExtractedAtom;
mod budget;
mod references;
mod text;

#[derive(Debug, Clone, Copy)]
pub struct ExtractionLimits {
    pub visits: usize,
    /// Separate caps for expanded paths, reference cache and each association's
    /// candidate values. Logical serialized bytes plus entry overhead, not RSS.
    pub working_bytes: usize,
    /// Maximum serialized report size, including provenance and repeated context.
    pub output_bytes: usize,
    pub results: usize,
    pub diagnostics: usize,
}
impl Default for ExtractionLimits {
    fn default() -> Self {
        Self {
            visits: 4_000_000,
            working_bytes: 8 * 1024 * 1024,
            output_bytes: 8 * 1024 * 1024,
            results: 100_000,
            diagnostics: 10_000,
        }
    }
}

#[derive(Debug)]
#[non_exhaustive]
pub enum ExtractionError {
    UnknownObservable(String),
    InvalidEvent,
    Limit(&'static str),
    InvalidContract,
    Native(crate::Error),
}
impl fmt::Display for ExtractionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownObservable(_) => f.write_str("Unknown observable selection"),
            Self::InvalidEvent => f.write_str("Expected an event object"),
            Self::Limit(kind) => write!(f, "Observable extraction exceeds {kind} limit"),
            Self::InvalidContract => f.write_str("Invalid resolved observable contract"),
            Self::Native(error) => error.fmt(f),
        }
    }
}
impl Error for ExtractionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Native(error) => Some(error),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ExtractedValue<'a> {
    pub value: ExtractedAtom<'a>,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selection: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ObservableOccurrence<'a> {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    pub alternative: usize,
    pub owner: String,
    pub components: BTreeMap<String, Vec<ExtractedValue<'a>>>,
    pub context: BTreeMap<String, Vec<ExtractedValue<'a>>>,
}
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ExtractionDiagnostic {
    pub observable: String,
    pub alternative: usize,
    pub path: String,
    pub code: String,
}
#[derive(Debug, Default, Clone, Serialize)]
pub struct ExtractionReport<'a> {
    pub event_ids: Vec<ExtractedValue<'a>>,
    pub occurrences: Vec<ObservableOccurrence<'a>>,
    pub diagnostics: Vec<ExtractionDiagnostic>,
}

fn pointer(parent: &str, part: &str) -> String {
    format!("{parent}/{}", part.replace('~', "~0").replace('/', "~1"))
}

struct Run<'p, 'a> {
    event: &'a RawDocument<'a>,
    plan: &'p Plan,
    definitions: &'p BTreeMap<String, ResolvedObservable>,
    limits: ExtractionLimits,
    visits: usize,
    input_nodes: usize,
    output_remaining: usize,
    cache_remaining: usize,
    candidates_remaining: usize,
    references: BTreeMap<String, Arc<references::Selection<'a>>>,
    geo: Geo,
    active: (String, usize),
    report: ExtractionReport<'a>,
}
impl<'a> Run<'_, 'a> {
    fn charge<T: Serialize>(&mut self, value: &T) -> Result<(), ExtractionError> {
        struct Counter<'a>(&'a mut usize);
        impl std::io::Write for Counter<'_> {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                *self.0 = self
                    .0
                    .checked_sub(bytes.len())
                    .ok_or_else(|| std::io::Error::other("output limit"))?;
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        serde_json::to_writer(Counter(&mut self.output_remaining), value)
            .map_err(|_| ExtractionError::Limit("output bytes"))?;
        self.output_remaining = self
            .output_remaining
            .checked_sub(1)
            .ok_or(ExtractionError::Limit("output bytes"))?;
        Ok(())
    }
    fn tick(&mut self) -> Result<(), ExtractionError> {
        self.work(1)
    }
    fn work(&mut self, amount: usize) -> Result<(), ExtractionError> {
        self.visits = self
            .visits
            .checked_add(amount)
            .ok_or(ExtractionError::Limit("traversal"))?;
        if self.visits > self.limits.visits {
            return Err(ExtractionError::Limit("traversal"));
        }
        Ok(())
    }
    fn issue(
        &mut self,
        name: &str,
        alternative: usize,
        path: &str,
        code: &str,
    ) -> Result<(), ExtractionError> {
        if self.report.diagnostics.len() >= self.limits.diagnostics {
            return Err(ExtractionError::Limit("diagnostics"));
        }
        let issue = ExtractionDiagnostic {
            observable: name.into(),
            alternative,
            path: path.into(),
            code: code.into(),
        };
        self.charge(&issue)?;
        self.report.diagnostics.push(issue);
        Ok(())
    }
    fn emit(&mut self, row: ObservableOccurrence<'a>) -> Result<(), ExtractionError> {
        if self.report.occurrences.len() >= self.limits.results {
            return Err(ExtractionError::Limit("results"));
        }
        self.charge(&row)?;
        self.report.occurrences.push(row);
        Ok(())
    }
    fn walk(
        &mut self,
        root: RawNode<'a>,
        path: &str,
        prefix: &str,
        kind: Option<ValueType>,
    ) -> Result<Vec<(RawNode<'a>, String)>, ExtractionError> {
        let parts: Vec<_> = path.split('.').filter(|p| !p.is_empty()).collect();
        let mut pending = vec![(root, 0, prefix.to_owned())];
        let mut result = Vec::new();
        while let Some((value, at, location)) = pending.pop() {
            self.tick()?;
            if at == parts.len() {
                if let Some(mut values) = value.items() {
                    // Numeric coordinates are one atomic point, including malformed
                    // tuples: splitting [2, "48"] would invent a geohash "48".
                    // Arrays of complete points/geohashes retain separate pointers.
                    if kind == Some(ValueType::GeoPoint) && values.any(|v| v.kind() == Kind::Number)
                    {
                        result.push((value, location));
                    } else {
                        for (i, child) in value.items().into_iter().flatten().enumerate() {
                            self.tick()?;
                            result.push((child, pointer(&location, &i.to_string())));
                        }
                    }
                } else if value.kind() != Kind::Null {
                    result.push((value, location));
                }
            } else if let Some(values) = value.items() {
                for (i, child) in values.enumerate().rev() {
                    pending.push((child, at, pointer(&location, &i.to_string())));
                }
            } else if let Some(child) = value.get(parts[at]) {
                pending.push((child, at + 1, pointer(&location, parts[at])));
            } else if value.kind() != Kind::Null && value.kind() != Kind::Object {
                let (name, alternative) = self.active.clone();
                self.issue(&name, alternative, &location, "invalid_ancestor")?;
            }
        }
        Ok(result)
    }

    fn values(
        &mut self,
        name: &str,
        alternative: usize,
        definition: &ResolvedObservable,
        component: &str,
        path: &str,
        scope: (RawNode<'a>, &str, &str),
    ) -> Result<Vec<ExtractedValue<'a>>, ExtractionError> {
        let (root, owner, owner_pointer) = scope;
        let relative = if owner.is_empty() {
            path
        } else {
            path.strip_prefix(owner)
                .and_then(|s| s.strip_prefix('.'))
                .ok_or(ExtractionError::InvalidContract)?
        };
        let kind = self
            .definitions
            .get(component)
            .and_then(ResolvedObservable::value_type)
            .ok_or(ExtractionError::InvalidContract)?;
        let mut result = Vec::new();
        // Validate a reference binding once per field, never once per pointer.
        let selector = definition
            .selectors()
            .get(component)
            .and_then(|s| s.get(path));
        let candidates = self.walk(root, relative, owner_pointer, Some(kind))?;
        if candidates.is_empty() {
            return Ok(result);
        }
        let reference = if let Some(selector @ super::ValueSelector::Reference { .. }) = selector {
            Some(self.reference(selector)?)
        } else {
            None
        };
        for (value, location) in candidates {
            if value.kind() == Kind::Null {
                continue;
            }
            if let Some(selector) = definition
                .selectors()
                .get(component)
                .and_then(|s| s.get(path))
            {
                if matches!(selector, super::ValueSelector::Reference { .. }) {
                    let selection = reference.as_ref().ok_or(ExtractionError::InvalidContract)?;
                    if let Some(selected) = selection.matches.get(&location) {
                        self.keep_candidate(
                            name,
                            alternative,
                            kind,
                            ExtractedValue {
                                value: ExtractedAtom::Original(selected.value),
                                path: location.clone(),
                                selection: None,
                                target: Some(selected.target.clone()),
                            },
                            &mut result,
                        )?;
                    } else {
                        for issue in &selection.issues {
                            self.tick()?;
                            if location == *issue
                                || location
                                    .strip_prefix(issue.as_str())
                                    .is_some_and(|rest| rest.starts_with('/'))
                            {
                                self.issue(name, alternative, &location, "invalid_reference")?;
                                break;
                            }
                        }
                    }
                } else if let Some(input) = value.string() {
                    self.work(input.len())?;
                    match text::project(selector, input) {
                        Ok(values) => {
                            // Do not multiply the full source pointer into all tokens
                            // before the candidate quota has a chance to refuse.
                            for (value, token) in values {
                                self.keep_candidate(
                                    name,
                                    alternative,
                                    kind,
                                    ExtractedValue {
                                        value: ExtractedAtom::Text(value),
                                        path: location.clone(),
                                        selection: Some(token),
                                        target: None,
                                    },
                                    &mut result,
                                )?;
                            }
                        }
                        Err(code) => self.issue(name, alternative, &location, code)?,
                    }
                } else {
                    self.issue(name, alternative, &location, "invalid_value")?;
                }
                continue;
            }
            let valid = ExtractedAtom::Original(value).accepts(kind, &self.geo);
            if valid {
                let value = ExtractedValue {
                    value: ExtractedAtom::Original(value),
                    path: location,
                    selection: None,
                    target: None,
                };
                self.candidate(&value)?;
                result.push(value);
            } else {
                self.issue(name, alternative, &location, "invalid_value")?;
            }
        }
        Ok(result)
    }

    fn keep_candidate(
        &mut self,
        name: &str,
        alternative: usize,
        kind: ValueType,
        value: ExtractedValue<'a>,
        result: &mut Vec<ExtractedValue<'a>>,
    ) -> Result<(), ExtractionError> {
        if value.value.accepts(kind, &self.geo) {
            self.candidate(&value)?;
            result.push(value);
        } else {
            self.issue(name, alternative, &value.path, "invalid_value")?;
        }
        Ok(())
    }

    fn row(
        &mut self,
        name: &str,
        alternative: usize,
        definition: &ResolvedObservable,
        row: &Association,
        scope: (RawNode<'a>, &str, &str),
    ) -> Result<(), ExtractionError> {
        let (root, owner, location) = scope;
        self.candidates_remaining = self.limits.working_bytes;
        if root.kind() != Kind::Object {
            self.issue(name, alternative, location, "invalid_owner")?;
            return Ok(());
        }
        for condition in &row.conditions {
            let relative = if owner.is_empty() {
                condition.field.as_str()
            } else {
                condition
                    .field
                    .strip_prefix(owner)
                    .and_then(|s| s.strip_prefix('.'))
                    .ok_or(ExtractionError::InvalidContract)?
            };
            let values = self.walk(root, relative, location, None)?;
            if values.len() > 1 {
                self.issue(name, alternative, location, "ambiguous_condition")?;
                return Ok(());
            }
            let Some((value, path)) = values.first() else {
                return Ok(());
            };
            // Null has the same no-fact policy as ordinary field extraction.
            if value.kind() == Kind::Null {
                return Ok(());
            }
            let Some(value) = value.string() else {
                self.issue(name, alternative, path, "invalid_value")?;
                return Ok(());
            };
            let matches = match condition.comparison {
                StringComparison::Exact => value == condition.equals,
                StringComparison::AsciiCaseInsensitive => {
                    value.eq_ignore_ascii_case(&condition.equals)
                }
            };
            if !matches {
                return Ok(());
            }
        }
        let mut required = BTreeMap::new();
        let issues_before = self.report.diagnostics.len();
        for (component, path) in &row.fields {
            required.insert(
                component.clone(),
                self.values(name, alternative, definition, component, path, scope)?,
            );
        }
        if required.values().any(Vec::is_empty) {
            return Ok(());
        }
        let shared_mailbox = row.fields.iter().all(|(component, path)| {
            row.fields.values().next() == Some(path)
                && matches!(
                    definition
                        .selectors()
                        .get(component)
                        .and_then(|s| s.get(path)),
                    Some(super::ValueSelector::Mailbox { .. })
                )
        });
        if !shared_mailbox && required.len() > 1 && required.values().any(|v| v.len() != 1) {
            self.issue(name, alternative, location, "ambiguous_values")?;
            return Ok(());
        }
        // A damaged required field must not be silently narrowed to its good members.
        if !shared_mailbox && required.len() > 1 && self.report.diagnostics.len() != issues_before {
            return Ok(());
        }
        let mut optional = BTreeMap::new();
        for (component, path) in &row.optional_fields {
            let values = self.values(name, alternative, definition, component, path, scope)?;
            if !values.is_empty() {
                optional.insert(component.clone(), values);
            }
        }
        let mut context = BTreeMap::new();
        for field in &row.context_fields {
            let relative = if owner.is_empty() {
                field.path.as_str()
            } else {
                field
                    .path
                    .strip_prefix(owner)
                    .and_then(|s| s.strip_prefix('.'))
                    .ok_or(ExtractionError::InvalidContract)?
            };
            let values = self
                .walk(root, relative, location, None)?
                .into_iter()
                .filter(|(v, _)| v.kind() != Kind::Null)
                .map(|(v, p)| ExtractedValue {
                    value: ExtractedAtom::Original(v),
                    path: p,
                    selection: None,
                    target: None,
                })
                .collect::<Vec<_>>();
            if !values.is_empty() {
                for value in &values {
                    self.candidate(value)?;
                }
                context.insert(field.path.clone(), values);
            }
        }
        let groups = if required.len() == 1 {
            required
                .into_iter()
                .flat_map(|(key, values)| {
                    values
                        .into_iter()
                        .map(move |v| BTreeMap::from([(key.clone(), vec![v])]))
                })
                .collect::<Vec<_>>()
        } else if shared_mailbox {
            let anchors = required.values().next().map(Vec::as_slice).unwrap_or(&[]);
            let mut groups = Vec::new();
            for anchor in anchors {
                let mut parts = BTreeMap::new();
                for (key, values) in &required {
                    for value in values {
                        self.tick()?;
                        if value.path == anchor.path && value.selection == anchor.selection {
                            parts.insert(key.clone(), vec![value.clone()]);
                            break;
                        }
                    }
                    if !parts.contains_key(key) {
                        break;
                    }
                }
                if parts.len() == required.len() {
                    groups.push(parts);
                }
            }
            groups
        } else {
            vec![required]
        };
        for mut components in groups {
            let anchor = components.values().next().and_then(|v| v.first());
            let mut selected_optional = BTreeMap::new();
            for (key, values) in &optional {
                let mailbox = matches!(
                    row.optional_fields
                        .get(key)
                        .and_then(|p| definition.selectors().get(key)?.get(p)),
                    Some(super::ValueSelector::Mailbox { .. })
                );
                let mut selected = Vec::new();
                for value in values {
                    self.tick()?;
                    if !mailbox
                        || anchor
                            .is_some_and(|a| a.path == value.path && a.selection == value.selection)
                    {
                        selected.push(value.clone());
                    }
                }
                if !selected.is_empty() {
                    selected_optional.insert(key.clone(), selected);
                }
            }
            components.extend(selected_optional);
            self.emit(ObservableOccurrence {
                name: name.into(),
                role: definition.role().map(str::to_owned),
                alternative,
                owner: location.into(),
                components,
                context: context.clone(),
            })?;
        }
        Ok(())
    }
}

impl Plan {
    /// Extract selected names (all when empty) without changing the source.
    /// The complete report is refused on resource/contract errors; local value
    /// anomalies are retained as diagnostics. This does not certify event semantics.
    pub fn extract<'a>(
        &self,
        document: &'a RawDocument<'_>,
        names: &[&str],
        limits: ExtractionLimits,
    ) -> Result<ExtractionReport<'a>, ExtractionError> {
        let event = document.root();
        if event.kind() != Kind::Object {
            return Err(ExtractionError::InvalidEvent);
        }
        let definitions = &self.definitions;
        let selected = if names.is_empty() {
            definitions.keys().map(String::as_str).collect::<Vec<_>>()
        } else {
            if names.len() > 4096 {
                return Err(ExtractionError::Limit("selected names"));
            }
            names.to_vec()
        };
        for name in &selected {
            if name.len() > 128 {
                return Err(ExtractionError::Limit("selected name bytes"));
            }
            if !definitions.contains_key(*name) {
                return Err(ExtractionError::UnknownObservable((*name).into()));
            }
        }
        let mut run = Run {
            event: document,
            plan: self,
            definitions,
            limits,
            visits: 0,
            input_nodes: 0,
            output_remaining: limits.output_bytes,
            cache_remaining: limits.working_bytes,
            candidates_remaining: limits.working_bytes,
            references: BTreeMap::new(),
            geo: Geo::new().map_err(ExtractionError::Native)?,
            active: ("event.id".into(), 0),
            report: ExtractionReport::default(),
        };
        run.preflight(event)?;
        run.charge(&ExtractionReport::default())?;
        for (value, path) in run.walk(event, "event.id", "", None)? {
            if value.string().is_some() {
                let identity = ExtractedValue {
                    value: ExtractedAtom::Original(value),
                    path,
                    selection: None,
                    target: None,
                };
                run.charge(&identity)?;
                run.report.event_ids.push(identity);
            } else if value.kind() != Kind::Null {
                run.issue("event.id", 0, &path, "invalid_event_id")?;
            }
        }
        for name in selected {
            let definition = definitions
                .get(name)
                .ok_or(ExtractionError::InvalidContract)?;
            for (alternative, row) in definition.associations().iter().enumerate() {
                run.active = (name.into(), alternative);
                let owner = if row.relation == AssociationRelation::NetworkFlow {
                    ""
                } else {
                    row.fields
                        .values()
                        .next()
                        .and_then(|p| definition.field_owners().get(p))
                        .map(String::as_str)
                        .ok_or(ExtractionError::InvalidContract)?
                };
                let roots = if owner.is_empty() {
                    vec![(event, String::new())]
                } else {
                    run.walk(event, owner, "", None)?
                };
                for (root, location) in roots {
                    run.row(name, alternative, definition, row, (root, owner, &location))?;
                }
            }
        }
        Ok(run.report)
    }
}
