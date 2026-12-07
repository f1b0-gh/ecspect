//! Bounded exact predicates for trusted prepared occurrences. No backend I/O.
//! Matching covers only the supplied batch; it is not historical search, paging,
//! publication confirmation, producer authentication or external record admission.
use super::{
    PreparationPlan, PreparedObservation, PreparedObservations,
    typed::{MemberScope, ValuePlans},
    values::{CheckedValue, ValueError, ValuePlan},
};
use crate::{observables::extract::ExtractedAtom, raw_document::RawDocument};
use regex::{Regex, RegexBuilder};
use std::{cmp::Ordering, collections::BTreeMap, error::Error, fmt};

const MAX_PREDICATES: usize = 32;
const MAX_ALTERNATIVES: usize = 1024;
const MAX_QUERY_BYTES: usize = 1024 * 1024;
const MAX_PATTERN_BYTES: usize = 4096;

#[derive(Clone, Copy)]
pub struct Bound<'a> {
    value: &'a ExtractedAtom<'a>,
    inclusive: bool,
}
impl<'a> Bound<'a> {
    pub fn inclusive(value: &'a ExtractedAtom<'a>) -> Self {
        Self {
            value,
            inclusive: true,
        }
    }
    pub fn exclusive(value: &'a ExtractedAtom<'a>) -> Self {
        Self {
            value,
            inclusive: false,
        }
    }
}
#[derive(Clone, Copy)]
enum Operation<'a> {
    Equal(&'a ExtractedAtom<'a>),
    Range {
        lower: Option<Bound<'a>>,
        upper: Option<Bound<'a>>,
    },
    Wildcard(&'a str),
}
/// Construction describes intent; Lookup::new admits it against selected recipes.
#[derive(Clone, Copy)]
pub struct Predicate<'a> {
    scope: MemberScope,
    name: &'a str,
    operation: Operation<'a>,
}
impl<'a> Predicate<'a> {
    pub fn equal(scope: MemberScope, name: &'a str, value: &'a ExtractedAtom<'a>) -> Self {
        Self {
            scope,
            name,
            operation: Operation::Equal(value),
        }
    }
    pub fn range(
        scope: MemberScope,
        name: &'a str,
        lower: Option<Bound<'a>>,
        upper: Option<Bound<'a>>,
    ) -> Self {
        Self {
            scope,
            name,
            operation: Operation::Range { lower, upper },
        }
    }
    /// Whole-value, case-sensitive glob: * any run, ? one Unicode scalar,
    /// backslash escapes one character. Newlines are ordinary characters.
    pub fn wildcard(scope: MemberScope, name: &'a str, pattern: &'a str) -> Self {
        Self {
            scope,
            name,
            operation: Operation::Wildcard(pattern),
        }
    }
}

#[derive(Debug)]
#[non_exhaustive]
pub enum QueryError {
    Invalid(&'static str),
    Limit(&'static str),
    PreparationMismatch,
    Value(ValueError),
    Pattern(regex::Error),
    Document(crate::Error),
}
impl fmt::Display for QueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(reason) => write!(f, "invalid observable query: {reason}"),
            Self::Limit(reason) => write!(f, "observable query exceeds {reason}"),
            Self::PreparationMismatch => {
                f.write_str("query and batch preparation identities differ")
            }
            Self::Value(e) => write!(f, "observable query value: {e}"),
            Self::Pattern(e) => write!(f, "observable query pattern: {e}"),
            Self::Document(e) => write!(f, "observable query document: {e}"),
        }
    }
}
impl Error for QueryError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Value(e) => Some(e),
            Self::Pattern(e) => Some(e),
            Self::Document(e) => Some(e),
            _ => None,
        }
    }
}
impl From<ValueError> for QueryError {
    fn from(e: ValueError) -> Self {
        Self::Value(e)
    }
}

enum CheckedOperation<'a> {
    Equal(Vec<u8>),
    Range {
        lower: Option<(CheckedValue<'a>, bool)>,
        upper: Option<(CheckedValue<'a>, bool)>,
    },
    Wildcard(Regex),
}
struct CheckedPredicate<'a> {
    scope: MemberScope,
    name: &'a str,
    by_kind: BTreeMap<&'static str, CheckedOperation<'a>>,
}
/// Borrowed value bounds and prepared-plan authority, with explicit source scope.
/// Predicate conjunction is within one occurrence. Repeated predicates are
/// independent existential conditions; the two bounds of one range must match
/// the same value. No implicit join across owners or alternatives is performed.
pub struct Lookup<'p, 'q> {
    preparation: &'p str,
    values: &'p ValuePlans,
    tenant: String,
    producer: String,
    definition: String,
    predicates: Vec<CheckedPredicate<'q>>,
    alternatives: BTreeMap<usize, Vec<&'static str>>,
}
impl<'p, 'q> Lookup<'p, 'q> {
    /// # Errors
    /// Refuses invalid scope, unselected definitions, empty/oversized predicates,
    /// nonexistent members, unsupported operators/types, incompatible alternatives,
    /// empty ranges and resource excess. This does not authorize a backend query.
    pub fn new(
        plan: &'p PreparationPlan<'_>,
        tenant: &str,
        producer: &str,
        definition: &str,
        predicates: &[Predicate<'q>],
    ) -> Result<Self, QueryError> {
        for token in [tenant, producer] {
            if token.is_empty() || token.len() > 256 || token.chars().any(char::is_control) {
                return Err(QueryError::Invalid("source scope"));
            }
        }
        if predicates.is_empty() || predicates.len() > MAX_PREDICATES {
            return Err(QueryError::Limit("1..32 predicates"));
        }
        if !plan.names.contains(&definition) {
            return Err(QueryError::Invalid("unselected definition"));
        }
        let native = plan.registry.plan();
        let resolved = native
            .get(definition)
            .ok_or(QueryError::Invalid("unknown definition"))?;
        let mut remaining = MAX_QUERY_BYTES;
        let mut checked = Vec::new();
        for predicate in predicates {
            if predicate.name.is_empty() || predicate.name.len() > 4096 {
                return Err(QueryError::Invalid("member name"));
            }
            charge(&mut remaining, predicate.name.len())?;
            checked.push(CheckedPredicate {
                scope: predicate.scope,
                name: predicate.name,
                by_kind: BTreeMap::new(),
            });
        }
        let mut alternatives = BTreeMap::new();
        for (index, _) in resolved.associations().iter().enumerate() {
            let mut kinds = Vec::new();
            for predicate in predicates {
                let kind = match predicate.scope {
                    MemberScope::Component => native
                        .component_storage_type(definition, index, predicate.name)
                        .map(|t| t.projected),
                    MemberScope::Context => {
                        native.context_storage_type(definition, index, predicate.name)
                    }
                };
                let Some(kind) = kind else { break };
                let value = plan
                    .value_plans
                    .get(kind)
                    .ok_or(QueryError::Invalid("missing admitted value plan"))?;
                kinds.push(value.kind());
            }
            if kinds.len() != predicates.len() {
                continue;
            }
            if alternatives.len() == MAX_ALTERNATIVES {
                return Err(QueryError::Limit("1024 query alternatives"));
            }
            charge(&mut remaining, 32 + kinds.len() * 16)?;
            for ((predicate, checked), kind) in predicates.iter().zip(&mut checked).zip(&kinds) {
                if !checked.by_kind.contains_key(kind) {
                    let value = plan
                        .value_plans
                        .get(kind)
                        .ok_or(QueryError::Invalid("value plan absent"))?;
                    let operation = compile(value, predicate.operation, &mut remaining)?;
                    checked.by_kind.insert(kind, operation);
                }
            }
            alternatives.insert(index, kinds);
        }
        if alternatives.is_empty() {
            return Err(QueryError::Invalid(
                "no alternative declares every requested member",
            ));
        }
        Ok(Self {
            preparation: plan.fingerprint(),
            values: &plan.value_plans,
            tenant: tenant.to_owned(),
            producer: producer.to_owned(),
            definition: definition.to_owned(),
            predicates: checked,
            alternatives,
        })
    }

    /// Every matching record in this bounded, trusted batch, in batch order.
    /// This is neither a sorted historical page nor proof of complete ingestion.
    /// Wrong tenant/producer yields no hits; wrong preparation identity is an error.
    /// # Errors
    /// Refuses a foreign preparation or an inconsistent typed record. No partial
    /// match collection is returned if decoding or exact comparison fails.
    pub fn matching<'b>(
        &self,
        batch: &'b PreparedObservations,
    ) -> Result<Vec<&'b PreparedObservation>, QueryError> {
        if batch.plan_fingerprint != self.preparation {
            return Err(QueryError::PreparationMismatch);
        }
        if batch.source.tenant != self.tenant || batch.source.producer != self.producer {
            return Ok(Vec::new());
        }
        let mut hits = Vec::new();
        for record in &batch.records {
            if self.matches_record(record)? {
                hits.push(record);
            }
        }
        Ok(hits)
    }

    fn matches_record(&self, record: &PreparedObservation) -> Result<bool, QueryError> {
        if record.definition() != self.definition {
            return Ok(false);
        }
        let Some(kinds) = self.alternatives.get(&record.alternative()) else {
            return Ok(false);
        };
        let mut document = None;
        for (predicate, kind) in self.predicates.iter().zip(kinds) {
            let operation = predicate
                .by_kind
                .get(kind)
                .ok_or(QueryError::Invalid("compiled predicate missing"))?;
            if let CheckedOperation::Equal(key) = operation {
                if !record.members().iter().any(|m| {
                    m.scope() == predicate.scope
                        && m.name() == predicate.name
                        && m.kind() == *kind
                        && m.key().as_bytes() == key
                }) {
                    return Ok(false);
                }
                continue;
            }
            if document.is_none() {
                document = Some(RawDocument::parse(record.bytes()).map_err(QueryError::Document)?);
            }
            let root = document
                .as_ref()
                .ok_or(QueryError::Invalid("record document absent"))?
                .root();
            let fields = root
                .get("occurrence")
                .and_then(|n| {
                    n.get(match predicate.scope {
                        MemberScope::Component => "components",
                        MemberScope::Context => "context",
                    })
                })
                .ok_or(QueryError::Invalid("record member collection absent"))?;
            let Some(atoms) = fields.get(predicate.name) else {
                return Ok(false);
            };
            let atoms = atoms
                .items()
                .ok_or(QueryError::Invalid("record member list required"))?;
            let value_plan = self
                .values
                .get(kind)
                .ok_or(QueryError::Invalid("value plan absent"))?;
            let mut matched = false;
            for atom in atoms {
                let atom = ExtractedAtom::Original(
                    atom.get("value")
                        .ok_or(QueryError::Invalid("record value absent"))?,
                );
                match operation {
                    CheckedOperation::Wildcard(pattern) => {
                        if atom.string().is_some_and(|s| pattern.is_match(s)) {
                            matched = true;
                            break;
                        }
                    }
                    CheckedOperation::Range { lower, upper } => {
                        let value = value_plan.check(&atom)?;
                        let above = match lower {
                            None => true,
                            Some((bound, inclusive)) => {
                                let order = value.compare(bound)?;
                                order == Ordering::Greater
                                    || (*inclusive && order == Ordering::Equal)
                            }
                        };
                        let below = match upper {
                            None => true,
                            Some((bound, inclusive)) => {
                                let order = value.compare(bound)?;
                                order == Ordering::Less || (*inclusive && order == Ordering::Equal)
                            }
                        };
                        if above && below {
                            matched = true;
                            break;
                        }
                    }
                    CheckedOperation::Equal(_) => {
                        return Err(QueryError::Invalid("equality dispatched as range"));
                    }
                }
            }
            if !matched {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

fn charge(remaining: &mut usize, bytes: usize) -> Result<(), QueryError> {
    *remaining = remaining
        .checked_sub(bytes)
        .ok_or(QueryError::Limit("1 MiB logical query bytes"))?;
    Ok(())
}
fn compile<'q>(
    plan: &ValuePlan,
    operation: Operation<'q>,
    remaining: &mut usize,
) -> Result<CheckedOperation<'q>, QueryError> {
    charge(remaining, 128)?;
    Ok(match operation {
        Operation::Equal(atom) => {
            let key = plan.check(atom)?.comparison_key()?;
            charge(remaining, key.len())?;
            CheckedOperation::Equal(key)
        }
        Operation::Range { lower, upper } => {
            if lower.is_none() && upper.is_none() {
                return Err(QueryError::Invalid("range requires a bound"));
            }
            let check = |bound: Bound<'q>| -> Result<_, QueryError> {
                let value = plan.check(bound.value)?;
                value.compare(&value)?;
                Ok((value, bound.inclusive))
            };
            let lower = lower.map(check).transpose()?;
            let upper = upper.map(check).transpose()?;
            if let (Some((a, a_inc)), Some((b, b_inc))) = (&lower, &upper) {
                let order = a.compare(b)?;
                if order == Ordering::Greater || (order == Ordering::Equal && !(*a_inc && *b_inc)) {
                    return Err(QueryError::Invalid("empty range"));
                }
            }
            CheckedOperation::Range { lower, upper }
        }
        Operation::Wildcard(pattern) => {
            if !matches!(plan.kind(), "keyword" | "wildcard") {
                return Err(QueryError::Invalid("wildcard requires text"));
            }
            if pattern.len() > MAX_PATTERN_BYTES {
                return Err(QueryError::Limit("4096 pattern bytes"));
            }
            let mut regex = String::from(r"\A");
            let mut chars = pattern.chars();
            while let Some(c) = chars.next() {
                match c {
                    '*' => regex.push_str(".*"),
                    '?' => regex.push('.'),
                    '\\' => {
                        let c = chars
                            .next()
                            .ok_or(QueryError::Invalid("trailing pattern escape"))?;
                        regex.push_str(&regex::escape(&c.to_string()));
                    }
                    c => regex.push_str(&regex::escape(&c.to_string())),
                }
            }
            regex.push_str(r"\z");
            charge(remaining, regex.len())?;
            CheckedOperation::Wildcard(
                RegexBuilder::new(&regex)
                    .dot_matches_new_line(true)
                    .size_limit(MAX_QUERY_BYTES)
                    .dfa_size_limit(MAX_QUERY_BYTES)
                    .build()
                    .map_err(QueryError::Pattern)?,
            )
        }
    })
}

/// Bounded projection for separately qualified physical indexes.
pub mod index;

pub mod history;
