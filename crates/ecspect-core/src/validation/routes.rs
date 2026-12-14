//! Typed source routes. Branch selection never joins separate owner occurrences.
use super::*;
use crate::model::{
    fields::VariantCase,
    relations::{DictionarySelection, LinkDescentSpec, LinkTargetSpec, LinkVariantSpec, ValueType},
};

const MAX_BRANCHES: usize = 4096;
#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum RouteShape {
    Scalar,
    Array,
    Either,
}
#[derive(Clone, PartialEq, Eq, Serialize)]
struct TagSelection {
    field: String,
    cases: BTreeSet<String>,
    untagged: bool,
}
#[derive(Clone, PartialEq, Eq, Serialize)]
struct Step {
    field: String,
    shape: RouteShape,
    selection: Option<TagSelection>,
}
#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Terminal {
    Value(ValueType),
    Dictionary(DictionarySelection),
    Object,
}
#[derive(Clone, PartialEq, Eq, Serialize)]
pub(super) struct Route {
    steps: Vec<Step>,
    when: Option<TagSelection>,
    terminal: Terminal,
}
struct Branch<'a> {
    rule: &'a FieldRule,
    cases: Vec<&'a VariantCase>,
    forbidden: Vec<String>,
}
pub(super) fn layers(case: Option<&VariantCase>) -> Result<Vec<Vec<&VariantCase>>, Error> {
    let Some(case) = case else {
        return Ok(vec![Vec::new()]);
    };
    let mut branches = Vec::new();
    if let Some(variant) = &case.variant {
        for child in variant
            .cases
            .values()
            .map(Some)
            .chain((!variant.required).then_some(variant.untagged.as_ref()))
        {
            branches.extend(layers(child)?);
            if branches.len() > MAX_BRANCHES {
                return Err(invalid("route", "branch budget exceeded (4096)"));
            }
        }
    } else {
        branches.push(Vec::new());
    }
    for branch in &mut branches {
        branch.insert(0, case);
    }
    Ok(branches)
}
fn declares(
    rule: &FieldRule,
    steps: &[LinkDescentSpec],
    owner_fields: &[&str],
) -> Result<bool, Error> {
    let Some((step, rest)) = steps.split_first() else {
        return Ok(owner_fields
            .iter()
            .all(|field| rule.fields.contains_key(*field)));
    };
    let mut bodies = vec![&rule.fields];
    if let Some(variant) = &rule.variant {
        for case in variant.cases.values().chain(variant.untagged.iter()) {
            for layer in layers(Some(case))?.into_iter().flatten() {
                bodies.push(&layer.fields);
            }
        }
    }
    for fields in bodies {
        if let Some(child) = fields.get(&step.field)
            && declares(child, rest, owner_fields)?
        {
            return Ok(true);
        }
    }
    Ok(false)
}
impl TagSelection {
    fn matches(&self, node: RawNode<'_>) -> bool {
        match lookup(node, &self.field) {
            Ok(Some(value)) => value.string().is_some_and(|s| self.cases.contains(s)),
            Ok(None) => self.untagged,
            Err(()) => false,
        }
    }
}
impl SchemaCompiler {
    pub(super) fn source_text_route(
        &self,
        schema: &FieldSchema,
        spec: &LinkTargetSpec,
    ) -> Result<Route, Error> {
        self.source_route(schema, spec, Terminal::Value(ValueType::String), &[])
    }
    pub(super) fn source_owner_route(
        &self,
        schema: &FieldSchema,
        spec: &LinkTargetSpec,
        fields: &[&str],
    ) -> Result<Route, Error> {
        self.source_route(schema, spec, Terminal::Object, fields)
    }
    fn source_route(
        &self,
        schema: &FieldSchema,
        spec: &LinkTargetSpec,
        terminal: Terminal,
        owner_fields: &[&str],
    ) -> Result<Route, Error> {
        let (root, selection, steps) = match spec {
            LinkTargetSpec::Root(root) => (root.as_str(), None, &[][..]),
            LinkTargetSpec::Options(options) => {
                if options.unique
                    || options.dictionary.is_some()
                    || options.within.is_some()
                    || options.value_type.is_some()
                    || options.predicates.is_some()
                    || options.alternatives.is_some()
                {
                    return Err(invalid(
                        &options.root,
                        "source route cannot carry target/table options",
                    ));
                }
                (
                    options.root.as_str(),
                    options.variant.as_ref(),
                    options.descend.as_slice(),
                )
            }
        };
        if let Some(rule) = schema.fields.get(root)
            && declares(rule, steps, owner_fields)?
        {
            return self.compile_route(root, rule, selection, steps, terminal);
        }
        let variant = schema
            .variant
            .as_ref()
            .ok_or_else(|| invalid(root, "source route is not declared"))?;
        let mut route = None;
        let mut cases = BTreeSet::new();
        let mut untagged = false;
        for (name, case) in variant
            .cases
            .iter()
            .map(|(name, case)| (Some(name), case))
            .chain(variant.untagged.iter().map(|case| (None, case)))
        {
            if let Some(rule) = case.fields.get(root)
                && declares(rule, steps, owner_fields)?
            {
                let compiled = self.compile_route(root, rule, selection, steps, terminal)?;
                if route.as_ref().is_some_and(|prior| prior != &compiled) {
                    return Err(invalid(
                        root,
                        "incompatible source routes across record variants",
                    ));
                }
                route = Some(compiled);
                if let Some(name) = name {
                    cases.insert(name.clone());
                } else {
                    untagged = true;
                }
            }
        }
        let mut route = route.ok_or_else(|| invalid(root, "source route is not declared"))?;
        route.when = Some(TagSelection {
            field: variant.field.clone(),
            cases,
            untagged,
        });
        Ok(route)
    }
    fn text_step(
        &self,
        absolute: &str,
        relative: &str,
        rule: &FieldRule,
        selection: Option<&LinkVariantSpec>,
    ) -> Result<Step, Error> {
        self.value_step(
            absolute,
            relative,
            rule,
            selection,
            Terminal::Value(ValueType::String),
        )
    }
    fn value_step(
        &self,
        absolute: &str,
        relative: &str,
        rule: &FieldRule,
        selection: Option<&LinkVariantSpec>,
        terminal: Terminal,
    ) -> Result<Step, Error> {
        let Terminal::Value(value_type) = terminal else {
            return Err(invalid(absolute, "primitive route required"));
        };
        let kind = self
            .source_kind(absolute, rule)?
            .or_else(|| self.reference.fields.get(absolute).map(|f| f.kind.as_str()))
            .or_else(|| self.extensions.get(absolute).map(|f| f.kind.as_str()));
        let compatible = match value_type {
            ValueType::String => matches!(
                kind,
                Some(
                    "keyword"
                        | "constant_keyword"
                        | "wildcard"
                        | "text"
                        | "match_only_text"
                        | "version"
                        | "ip"
                )
            ),
            ValueType::Number => matches!(
                kind,
                Some(
                    "long"
                        | "integer"
                        | "short"
                        | "byte"
                        | "unsigned_long"
                        | "double"
                        | "float"
                        | "half_float"
                        | "scaled_float"
                        | "date"
                )
            ),
            ValueType::DateText => kind == Some("date") && rule.date_encoding.is_none(),
            ValueType::Boolean => kind == Some("boolean"),
            ValueType::Json => {
                kind == Some("json")
                    && rule.cardinality == Cardinality::Scalar
                    && self.reference.fields.get(absolute).is_none_or(|f| !f.many)
            }
        };
        if selection.is_some()
            || rule.variant.is_some()
            || !rule.fields.is_empty()
            || rule.dictionary_values.is_some()
            || !compatible
        {
            return Err(invalid(
                absolute,
                "declared compatible primitive leaf without an object body or variant required",
            ));
        }
        let shape = if self.reference.fields.get(absolute).is_some_and(|f| f.many)
            || rule.cardinality == Cardinality::Array
        {
            RouteShape::Array
        } else if rule.cardinality == Cardinality::Scalar {
            RouteShape::Scalar
        } else {
            RouteShape::Either
        };
        Ok(Step {
            field: relative.into(),
            shape,
            selection: None,
        })
    }
    fn object_step<'a>(
        &self,
        absolute: &str,
        relative: &str,
        rule: &'a FieldRule,
        selection: Option<&LinkVariantSpec>,
    ) -> Result<(Step, Vec<Option<&'a VariantCase>>), Error> {
        if rule.fields.is_empty() && rule.dictionary_values.is_none() {
            return Err(invalid(
                absolute,
                "route owner requires explicitly structured fields",
            ));
        }
        let shape = match rule.cardinality {
            Cardinality::ScalarOrArray => RouteShape::Either,
            Cardinality::Array => RouteShape::Array,
            Cardinality::Native if self.reference.fields.get(absolute).is_some_and(|f| f.many) => {
                RouteShape::Array
            }
            _ => RouteShape::Scalar,
        };
        let (selection, cases) = if let Some(selection) = selection {
            let variant = rule
                .variant
                .as_ref()
                .ok_or_else(|| invalid(absolute, "selected owner has no structural variant"))?;
            let (names, untagged) = match selection {
                LinkVariantSpec::Name(name) => (vec![name.as_str()], false),
                LinkVariantSpec::Selection(selection) => (
                    selection.cases.iter().map(String::as_str).collect(),
                    selection.untagged,
                ),
            };
            let unique: BTreeSet<_> = names.iter().copied().collect();
            if unique.len() != names.len()
                || (unique.is_empty() && !untagged)
                || (untagged && variant.required)
            {
                return Err(invalid(absolute, "invalid route variant selection"));
            }
            let mut cases = Vec::new();
            for name in &unique {
                cases.push(Some(
                    variant
                        .cases
                        .get(*name)
                        .ok_or_else(|| invalid(name, "unknown route variant"))?,
                ));
            }
            if untagged {
                cases.push(variant.untagged.as_ref());
            }
            (
                Some(TagSelection {
                    field: variant.field.clone(),
                    cases: unique.into_iter().map(str::to_owned).collect(),
                    untagged,
                }),
                cases,
            )
        } else {
            (None, vec![None])
        };
        Ok((
            Step {
                field: relative.into(),
                shape,
                selection,
            },
            cases,
        ))
    }
    fn compile_route(
        &self,
        root: &str,
        rule: &FieldRule,
        selection: Option<&LinkVariantSpec>,
        descent: &[LinkDescentSpec],
        terminal_kind: Terminal,
    ) -> Result<Route, Error> {
        self.compile_route_details(root, rule, selection, descent, terminal_kind)
            .map(|(route, _)| route)
    }
    fn compile_route_details<'a>(
        &self,
        root: &str,
        rule: &'a FieldRule,
        selection: Option<&LinkVariantSpec>,
        descent: &[LinkDescentSpec],
        terminal_kind: Terminal,
    ) -> Result<(Route, Vec<Branch<'a>>), Error> {
        if descent.is_empty() && terminal_kind != Terminal::Object {
            return Ok((
                Route {
                    steps: vec![self.value_step(root, root, rule, selection, terminal_kind)?],
                    when: None,
                    terminal: terminal_kind,
                },
                Vec::new(),
            ));
        }
        let (first, cases) = self.object_step(root, root, rule, selection)?;
        let mut branches = Vec::new();
        for case in cases {
            for cases in layers(case)? {
                if branches.len() >= MAX_BRANCHES {
                    return Err(invalid(root, "route branch budget exceeded (4096)"));
                }
                branches.push(Branch {
                    rule,
                    cases,
                    forbidden: Vec::new(),
                });
            }
        }
        let mut steps = vec![first];
        let mut absolute = root.to_owned();
        for (index, step) in descent.iter().enumerate() {
            let ancestor = absolute;
            absolute = full(&ancestor, &step.field);
            let terminal = index + 1 == descent.len() && terminal_kind != Terminal::Object;
            let mut compiled: Option<Step> = None;
            let mut next = Vec::new();
            for branch in branches {
                let mut target = branch.rule.fields.get(&step.field);
                let mut refinements = Vec::new();
                let mut forbidden = branch.forbidden;
                forbidden.extend(branch.rule.forbidden.iter().map(|p| full(&ancestor, p)));
                for case in branch.cases {
                    if let Some(selected) = case.fields.get(&step.field) {
                        if target.is_some() {
                            if terminal {
                                refinements.push(selected);
                            } else {
                                return Err(invalid(
                                    &absolute,
                                    "ambiguous common/variant route owner",
                                ));
                            }
                        } else {
                            target = Some(selected);
                        }
                    }
                    forbidden.extend(case.forbidden.iter().map(|p| full(&ancestor, p)));
                }
                if forbidden
                    .iter()
                    .any(|p| absolute == *p || absolute.starts_with(&format!("{p}.")))
                {
                    return Err(invalid(&absolute, "route crosses a forbidden field"));
                }
                let target = target.ok_or_else(|| {
                    invalid(
                        &absolute,
                        "route leaf not declared in every selected branch",
                    )
                })?;
                let (mut candidate, cases) = if terminal {
                    (
                        self.value_step(
                            &absolute,
                            &step.field,
                            target,
                            step.variant.as_ref(),
                            terminal_kind,
                        )?,
                        Vec::new(),
                    )
                } else {
                    self.object_step(&absolute, &step.field, target, step.variant.as_ref())?
                };
                for refinement in refinements {
                    let restriction = self.value_step(
                        &absolute,
                        &step.field,
                        refinement,
                        step.variant.as_ref(),
                        terminal_kind,
                    )?;
                    candidate.shape = match (candidate.shape, restriction.shape) {
                        (RouteShape::Either, s) | (s, RouteShape::Either) => s,
                        (a, b) if a == b => a,
                        _ => {
                            return Err(invalid(
                                &absolute,
                                "contradictory route leaf cardinalities",
                            ));
                        }
                    };
                }
                if let Some(prior) = &compiled
                    && prior != &candidate
                {
                    if terminal
                        && prior.field == candidate.field
                        && prior.selection == candidate.selection
                    {
                        candidate.shape = RouteShape::Either;
                    } else {
                        return Err(invalid(
                            &absolute,
                            "incompatible route shapes or selections",
                        ));
                    }
                }
                compiled = Some(candidate);
                if terminal {
                    next.push(Branch {
                        rule: target,
                        cases: Vec::new(),
                        forbidden,
                    });
                    continue;
                }
                for case in cases {
                    for cases in layers(case)? {
                        if next.len() >= MAX_BRANCHES {
                            return Err(invalid(&absolute, "route branch budget exceeded (4096)"));
                        }
                        next.push(Branch {
                            rule: target,
                            cases,
                            forbidden: forbidden.clone(),
                        });
                    }
                }
            }
            steps.push(compiled.ok_or_else(|| invalid(&absolute, "route has no selected branch"))?);
            branches = next;
        }
        Ok((
            Route {
                steps,
                when: None,
                terminal: terminal_kind,
            },
            branches,
        ))
    }
}
// Bounded readers share the ordinary route semantics but reject the first
// malformed route instead of collecting diagnostics. Pending paths are charged
// before enqueueing; no refund makes the accounting deliberately conservative.
struct WalkContext<'a> {
    out: &'a mut Vec<Diagnostic>,
    budget: Option<&'a mut usize>,
}
impl WalkContext<'_> {
    fn reserve(&mut self, bytes: usize) -> Result<(), Error> {
        if let Some(budget) = self.budget.as_deref_mut() {
            *budget = budget
                .checked_sub(bytes)
                .ok_or_else(|| invalid("route", "traversal budget exceeded"))?;
        }
        Ok(())
    }
    fn pointer_room(&self, bytes: usize) -> Result<(), Error> {
        if self
            .budget
            .as_deref()
            .is_some_and(|remaining| bytes > *remaining)
        {
            return Err(invalid("route", "traversal pointer budget exceeded"));
        }
        Ok(())
    }
    fn diagnostic(&mut self, path: &str, message: &str) -> Result<(), Error> {
        if self.budget.is_some() {
            return Err(invalid(path, message));
        }
        diagnostic(self.out, "route_shape", path, message);
        Ok(())
    }
}
impl Route {
    /// Select the existing owner of a new record/reference. Retain its exact
    /// branch predicates. New descendants cannot supply their own eligibility.
    pub(super) fn record_insertion_owner(&self, owner: &str) -> Result<Self, Error> {
        if !matches!(
            self.terminal,
            Terminal::Object | Terminal::Value(ValueType::String)
        ) {
            return Err(invalid(
                owner,
                "record origin requires object or text routes",
            ));
        }
        let mut prefix = String::new();
        let mut boundary = None;
        for (index, step) in self.steps.iter().enumerate() {
            if !prefix.is_empty() {
                prefix.push('.');
            }
            prefix.push_str(&step.field);
            if prefix == owner {
                boundary = Some(index);
                break;
            }
        }
        let boundary = boundary
            .filter(|index| index + 1 < self.steps.len())
            .ok_or_else(|| {
                invalid(
                    owner,
                    "record origin requires an explicit existing owner boundary",
                )
            })?;
        for (index, step) in self.steps.iter().enumerate().skip(boundary + 1) {
            if step.selection.is_some()
                || (index + 1 < self.steps.len() && step.shape == RouteShape::Array)
            {
                return Err(invalid(
                    owner,
                    "record origin cannot create descendant array owners or select new record tags",
                ));
            }
        }
        Ok(Self {
            steps: self.steps[..=boundary].to_vec(),
            when: self.when.clone(),
            terminal: Terminal::Object,
        })
    }
    pub(super) fn condition_fields(&self) -> Vec<String> {
        let mut fields = Vec::new();
        if let Some(when) = &self.when {
            fields.push(when.field.clone());
        }
        let mut prefix = String::new();
        for step in &self.steps {
            if !prefix.is_empty() {
                prefix.push('.');
            }
            prefix.push_str(&step.field);
            if let Some(selection) = &step.selection {
                fields.push(format!("{prefix}.{}", selection.field));
            }
        }
        fields
    }
    pub(super) fn observable_path(&self) -> Option<String> {
        if self.dictionary().is_some() {
            return None;
        }
        Some(
            self.steps
                .iter()
                .map(|step| step.field.as_str())
                .collect::<Vec<_>>()
                .join("."),
        )
    }
    pub(super) fn visit<'a>(
        &self,
        root: RawNode<'a>,
        out: &mut Vec<Diagnostic>,
        mut check: impl FnMut(RawNode<'a>, &str, &mut Vec<Diagnostic>),
    ) {
        self.visit_owned(root, None, out, |node, path, _, out| check(node, path, out));
    }
    pub(super) fn visit_owned<'a>(
        &self,
        root: RawNode<'a>,
        depth: Option<usize>,
        out: &mut Vec<Diagnostic>,
        mut check: impl FnMut(RawNode<'a>, &str, Option<&str>, &mut Vec<Diagnostic>),
    ) {
        // Unbounded validation callbacks cannot fail; diagnostics remain accumulated.
        let _ = self.walk_owned(
            root,
            depth,
            None,
            &mut WalkContext { out, budget: None },
            |node, path, owner, context| {
                check(node, path, owner, context.out);
                Ok(())
            },
        );
    }
    /// Visit authorized primitive field locations without requiring their leaf.
    /// Parent traversal and conditions are identical to ordinary reference reads.
    pub(super) fn visit_insertions<'a>(
        &self,
        root: RawNode<'a>,
        out: &mut Vec<Diagnostic>,
        mut check: impl FnMut(&str),
    ) {
        let _ = self.walk_owned(
            root,
            None,
            Some(false),
            &mut WalkContext { out, budget: None },
            |_, path, _, _| {
                check(path);
                Ok(())
            },
        );
    }
    pub(super) fn visit_target_insertions<'a>(
        &self,
        root: RawNode<'a>,
        out: &mut Vec<Diagnostic>,
        mut check: impl FnMut(&str),
    ) {
        // The declared owner must already be selected by the caller. Only implicit
        // object prefixes within its final dotted field may be created.
        let _ = self.walk_owned(
            root,
            None,
            Some(true),
            &mut WalkContext { out, budget: None },
            |_, path, _, _| {
                check(path);
                Ok(())
            },
        );
    }
    /// Stop traversal and candidate construction on the first invalid shape or
    /// exhausted shared budget. Pending intermediate owners are charged as well.
    pub(super) fn visit_bounded<'a>(
        &self,
        root: RawNode<'a>,
        budget: &mut usize,
        mut check: impl FnMut(RawNode<'a>, &str, &mut usize) -> Result<(), Error>,
    ) -> Result<(), Error> {
        self.walk_owned(
            root,
            None,
            None,
            &mut WalkContext {
                out: &mut Vec::new(),
                budget: Some(budget),
            },
            |node, path, _, context| {
                let remaining = context
                    .budget
                    .as_deref_mut()
                    .ok_or_else(|| invalid("route", "bounded traversal requires budget"))?;
                check(node, path, remaining)
            },
        )
    }
    fn walk_owned<'a>(
        &self,
        root: RawNode<'a>,
        depth: Option<usize>,
        insertion: Option<bool>,
        context: &mut WalkContext<'_>,
        mut check: impl FnMut(
            RawNode<'a>,
            &str,
            Option<&str>,
            &mut WalkContext<'_>,
        ) -> Result<(), Error>,
    ) -> Result<(), Error> {
        if self.when.as_ref().is_some_and(|when| !when.matches(root)) {
            return Ok(());
        }
        context.reserve(128)?;
        let mut pending = vec![(root, String::new(), 0, None::<String>)];
        while let Some((parent, prefix, index, owner)) = pending.pop() {
            let Some(step) = self.steps.get(index) else {
                continue;
            };
            // Include escaping, array suffix and transient path copies before allocation.
            context.pointer_room(
                prefix
                    .len()
                    .saturating_add(step.field.len().saturating_mul(2))
                    .saturating_add(32)
                    .saturating_mul(4),
            )?;
            if let Some(create_prefixes) = insertion
                && index + 1 == self.steps.len()
                && self.terminal == Terminal::Value(ValueType::String)
            {
                let container = if let Some((path, _)) = step.field.rsplit_once('.') {
                    match lookup(parent, path) {
                        Ok(Some(node)) => Some(node),
                        Ok(None) if create_prefixes => Some(parent),
                        Ok(None) => None,
                        Err(()) => {
                            context.diagnostic(&prefix, "insertion parent must be an object")?;
                            None
                        }
                    }
                } else {
                    Some(parent)
                };
                if let Some(container) = container {
                    if container.kind() == Kind::Object {
                        check(
                            container,
                            &pointer(&prefix, &step.field),
                            owner.as_deref(),
                            context,
                        )?;
                    } else {
                        context.diagnostic(&prefix, "insertion parent must be an object")?;
                    }
                }
                continue;
            }
            let value = match lookup(parent, &step.field) {
                Ok(Some(value)) => value,
                Ok(None) => continue,
                Err(()) => {
                    context.diagnostic(
                        &pointer(&prefix, &step.field),
                        "route parent must be an object",
                    )?;
                    continue;
                }
            };
            let absolute = pointer(&prefix, &step.field);
            let mut visit = |value: RawNode<'a>, path: String| -> Result<(), Error> {
                let owner = if depth == Some(index) {
                    Some(path.clone())
                } else {
                    owner.clone()
                };
                if index + 1 == self.steps.len() && self.terminal != Terminal::Object {
                    check(value, &path, owner.as_deref(), context)?;
                } else if value.kind() != Kind::Object {
                    context.diagnostic(&path, "route owner must be an object")?;
                } else if step.selection.as_ref().is_none_or(|s| s.matches(value)) {
                    if index + 1 == self.steps.len() {
                        check(value, &path, owner.as_deref(), context)?;
                    } else {
                        context.reserve(
                            path.len()
                                .saturating_add(owner.as_ref().map_or(0, String::len))
                                .saturating_add(128),
                        )?;
                        pending.push((value, path, index + 1, owner));
                    }
                }
                Ok(())
            };
            if step.shape == RouteShape::Array
                || (step.shape == RouteShape::Either && value.items().is_some())
            {
                if let Some(items) = value.items() {
                    for (i, item) in items.enumerate() {
                        visit(item, format!("{absolute}/{i}"))?;
                    }
                } else {
                    context.diagnostic(&absolute, "route collection must be an array")?;
                }
            } else {
                visit(value, absolute)?;
            }
        }
        Ok(())
    }
}

impl SchemaCompiler {
    /// Graphs use common declarations; their owner selection is carried by each route.
    pub(super) fn graph_route(
        &self,
        schema: &FieldSchema,
        spec: &LinkTargetSpec,
        extra: &[&str],
        text: bool,
    ) -> Result<Route, Error> {
        let (root, selection, descent) = match spec {
            LinkTargetSpec::Root(root) => (root.as_str(), None, &[][..]),
            LinkTargetSpec::Options(o) => {
                if o.unique
                    || o.dictionary.is_some()
                    || o.within.is_some()
                    || o.value_type.is_some()
                    || o.predicates.is_some()
                    || o.alternatives.is_some()
                {
                    return Err(invalid(&o.root, "simple graph route required"));
                }
                (o.root.as_str(), o.variant.as_ref(), o.descend.as_slice())
            }
        };
        self.common_route(
            schema,
            root,
            selection,
            descent,
            extra,
            if text {
                Terminal::Value(ValueType::String)
            } else {
                Terminal::Object
            },
        )
    }
    fn common_route(
        &self,
        schema: &FieldSchema,
        root: &str,
        selection: Option<&LinkVariantSpec>,
        descent: &[LinkDescentSpec],
        extra: &[&str],
        terminal: Terminal,
    ) -> Result<Route, Error> {
        let mut steps = descent.to_vec();
        steps.extend(extra.iter().map(|field| LinkDescentSpec {
            field: (*field).into(),
            variant: None,
        }));
        if let Some(rule) = schema.fields.get(root) {
            return self.compile_route(root, rule, selection, &steps, terminal);
        }
        if selection.is_none()
            && descent.is_empty()
            && extra.is_empty()
            && terminal == Terminal::Object
            && schema
                .fields
                .keys()
                .any(|p| p.starts_with(&format!("{root}.")))
        {
            return Ok(Route {
                steps: vec![Step {
                    field: root.into(),
                    shape: RouteShape::Scalar,
                    selection: None,
                }],
                when: None,
                terminal,
            });
        }
        // Resolve an authored root through declared structural parents. Do not
        // invent a schema alias or choose a favorable conditional branch. The
        // same typed compiler retains array coordinates and explicit selections.
        let consumes_extra = selection.is_none() && descent.is_empty() && extra.len() == 1;
        let absolute = if consumes_extra {
            full(root, extra[0])
        } else {
            root.to_owned()
        };
        if consumes_extra && let Some(rule) = schema.fields.get(&absolute) {
            return self.compile_route(&absolute, rule, None, &[], terminal);
        }
        let (prefix, initial) = schema
            .fields
            .iter()
            .filter(|(key, _)| absolute.starts_with(&format!("{key}.")))
            .max_by_key(|(key, _)| key.len())
            .ok_or_else(|| invalid(&absolute, "declared native graph root required"))?;
        let mut rule = initial;
        let mut rest = absolute
            .strip_prefix(prefix)
            .and_then(|s| s.strip_prefix('.'))
            .ok_or_else(|| invalid(&absolute, "native descendant required"))?;
        let mut nested = Vec::new();
        while !rest.is_empty() {
            let (field, child) = rule
                .fields
                .iter()
                .filter(|(key, _)| rest == key.as_str() || rest.starts_with(&format!("{key}.")))
                .max_by_key(|(key, _)| key.len())
                .ok_or_else(|| invalid(&absolute, "declared common native chain required"))?;
            nested.push(LinkDescentSpec {
                field: field.clone(),
                variant: None,
            });
            rest = rest
                .strip_prefix(field)
                .and_then(|s| s.strip_prefix('.'))
                .unwrap_or("");
            rule = child;
        }
        if !consumes_extra {
            let last = nested
                .last_mut()
                .ok_or_else(|| invalid(root, "declared nested root required"))?;
            last.variant = selection.cloned();
            nested.extend(steps);
        }
        self.compile_route(prefix, initial, None, &nested, terminal)
    }
}
impl Route {
    pub(super) fn terminal_is_array(&self) -> bool {
        self.steps
            .last()
            .is_some_and(|s| s.shape == RouteShape::Array)
    }
    pub(super) fn terminal_is_scalar(&self) -> bool {
        self.steps
            .last()
            .is_some_and(|s| s.shape == RouteShape::Scalar)
    }
    pub(super) fn direct_base(&self) -> Option<&str> {
        match self.steps.as_slice() {
            [step] => Some(&step.field),
            _ => None,
        }
    }
    pub(super) fn exact_owner_leaf(&self, owner: &Self, field: &str) -> bool {
        let (Some(first), [base]) = (self.steps.first(), owner.steps.as_slice()) else {
            return false;
        };
        let same = first.field == base.field
            && first.shape == base.shape
            && first.selection == base.selection;
        let dotted = base.shape == RouteShape::Scalar
            && base.selection.is_none()
            && first.field.starts_with(&format!("{}.", base.field))
            && first.selection.is_none()
            && (self.steps.len() == 1 || first.shape == RouteShape::Scalar);
        if !same && !dotted {
            return false;
        }
        for (index, step) in self.steps.iter().enumerate().skip(1) {
            if step.selection.is_some()
                || (index + 1 != self.steps.len() && step.shape != RouteShape::Scalar)
            {
                return false;
            }
        }
        self.steps
            .iter()
            .map(|s| s.field.as_str())
            .collect::<Vec<_>>()
            .join(".")
            == full(&base.field, field)
    }
}

fn target_parts(spec: &LinkTargetSpec) -> (&str, Option<&LinkVariantSpec>, &[LinkDescentSpec]) {
    match spec {
        LinkTargetSpec::Root(root) => (root, None, &[]),
        LinkTargetSpec::Options(o) => (&o.root, o.variant.as_ref(), &o.descend),
    }
}
fn scalar_rule<'a>(
    fields: &'a BTreeMap<String, FieldRule>,
    path: &str,
) -> Result<Option<&'a FieldRule>, Error> {
    let mut found = fields.get(path);
    for (name, parent) in fields {
        let Some(rest) = path.strip_prefix(&format!("{name}.")) else {
            continue;
        };
        if parent.cardinality != Cardinality::Scalar
            || parent.variant.is_some()
            || parent.raw_type.is_some()
        {
            return Err(invalid(
                path,
                "explicit common scalar predicate ancestor required",
            ));
        }
        if let Some(rule) = scalar_rule(&parent.fields, rest)? {
            if found.is_some() {
                return Err(invalid(path, "ambiguous predicate leaf"));
            }
            found = Some(rule);
        }
    }
    Ok(found)
}
impl SchemaCompiler {
    pub(super) fn table_route(
        &self,
        schema: &FieldSchema,
        spec: &LinkTargetSpec,
        text: bool,
    ) -> Result<Route, Error> {
        let (root, selection, descent) = target_parts(spec);
        self.common_route(
            schema,
            root,
            selection,
            descent,
            &[],
            if text {
                Terminal::Value(ValueType::String)
            } else {
                Terminal::Object
            },
        )
    }
    pub(super) fn table_reference_field(&self, path: &str, rule: &FieldRule) -> Result<(), Error> {
        if rule.keyword_tuple.is_some() {
            return Err(invalid(path, "reference tuples are not supported"));
        }
        self.text_step(path, path, rule, None).map(|_| ())
    }
    pub(super) fn forbidden_target_fields(
        &self,
        schema: &FieldSchema,
        spec: &LinkTargetSpec,
        fields: &[String],
    ) -> Result<(), Error> {
        let (root, selection, descent) = target_parts(spec);
        let rule = schema
            .fields
            .get(root)
            .ok_or_else(|| invalid(root, "explicit predicate owner required"))?;
        let (_, branches) =
            self.compile_route_details(root, rule, selection, descent, Terminal::Object)?;
        let absolute = descent
            .iter()
            .fold(root.to_owned(), |p, s| full(&p, &s.field));
        for field in fields {
            let path = full(&absolute, field);
            let kind = self
                .reference
                .fields
                .get(&path)
                .map(|f| f.kind.as_str())
                .or_else(|| self.extensions.get(&path).map(|f| f.kind.as_str()));
            for branch in &branches {
                let mut rule = scalar_rule(&branch.rule.fields, field)?;
                let mut forbidden = branch.forbidden.clone();
                for case in &branch.cases {
                    if let Some(selected) = scalar_rule(&case.fields, field)? {
                        if rule.is_some() {
                            return Err(invalid(field, "ambiguous common/variant predicate leaf"));
                        }
                        rule = Some(selected);
                    }
                    forbidden.extend(case.forbidden.iter().map(|p| full(&absolute, p)));
                }
                if forbidden
                    .iter()
                    .any(|p| *p == path || path.starts_with(&format!("{p}.")))
                {
                    return Err(invalid(
                        field,
                        "predicate leaf forbidden in selected branch",
                    ));
                }
                let rule = rule.ok_or_else(|| {
                    invalid(field, "predicate leaf must exist in each selected branch")
                })?;
                if kind.is_none_or(|k| matches!(k, "object" | "nested" | "flattened"))
                    || rule.cardinality != Cardinality::Scalar
                    || !rule.fields.is_empty()
                    || rule.variant.is_some()
                    || rule.raw_type.is_some()
                    || rule.keyword_tuple.is_some()
                {
                    return Err(invalid(field, "explicit scalar predicate leaf required"));
                }
            }
        }
        Ok(())
    }
}
impl Route {
    pub(super) fn is_descendant_of(&self, owner: &Self) -> bool {
        if owner.terminal != Terminal::Object {
            return false;
        }
        (self.steps.len() > owner.steps.len() && self.steps.starts_with(&owner.steps))
            || match (self.steps.first(), owner.steps.as_slice()) {
                (Some(first), [base]) => {
                    base.shape == RouteShape::Scalar
                        && base.selection.is_none()
                        && first.field.starts_with(&format!("{}.", base.field))
                }
                _ => false,
            }
    }
}

impl SchemaCompiler {
    pub(super) fn inline_target_route(
        &self,
        schema: &FieldSchema,
        spec: &LinkTargetSpec,
    ) -> Result<Route, Error> {
        let kind = match spec {
            LinkTargetSpec::Root(_) => None,
            LinkTargetSpec::Options(o) => {
                if o.unique
                    || o.within.is_some()
                    || (o.predicates.is_some() && o.value_type.is_none())
                {
                    return Err(invalid(
                        &o.root,
                        "table controls forbidden on inline targets",
                    ));
                }
                if let Some(dictionary) = o.dictionary {
                    if o.value_type != Some(ValueType::String) || o.predicates.is_some() {
                        return Err(invalid(
                            &o.root,
                            "dictionary targets require string type without predicates",
                        ));
                    }
                    let rule = schema
                        .fields
                        .get(&o.root)
                        .ok_or_else(|| invalid(&o.root, "declared dictionary root required"))?;
                    let (mut route, branches) = self.compile_route_details(
                        &o.root,
                        rule,
                        o.variant.as_ref(),
                        &o.descend,
                        Terminal::Object,
                    )?;
                    if branches.is_empty()
                        || branches
                            .iter()
                            .any(|b| b.rule.dictionary_values != Some(ValueType::String))
                    {
                        return Err(invalid(
                            &o.root,
                            "terminal keyword dictionary declaration required",
                        ));
                    }
                    route.terminal = Terminal::Dictionary(dictionary);
                    return Ok(route);
                }
                o.value_type
            }
        };
        let (root, selection, descent) = target_parts(spec);
        self.common_route(
            schema,
            root,
            selection,
            descent,
            &[],
            kind.map_or(Terminal::Object, Terminal::Value),
        )
    }
    pub(super) fn required_target_field(
        &self,
        schema: &FieldSchema,
        spec: &LinkTargetSpec,
        field: &str,
    ) -> Result<(), Error> {
        let (root, _, descent) = target_parts(spec);
        if !descent.is_empty() {
            return Err(invalid(field, "requires selects common target-root fields"));
        }
        let rule = schema
            .fields
            .get(root)
            .and_then(|r| r.fields.get(field))
            .ok_or_else(|| invalid(field, "explicit common target selector required"))?;
        let step = self.text_step(&full(root, field), field, rule, None)?;
        if step.shape == RouteShape::Array || rule.keyword_tuple.is_some() {
            return Err(invalid(field, "string scalar target selector required"));
        }
        Ok(())
    }
}
impl Route {
    pub(super) fn disjoint_from(&self, other: &Self) -> bool {
        let (Some(left), Some(right)) = (self.steps.first(), other.steps.first()) else {
            return false;
        };
        if left.field != right.field {
            return true;
        }
        if left.shape != right.shape {
            return false;
        }
        for (left, right) in self.steps.iter().skip(1).zip(other.steps.iter().skip(1)) {
            if left.field != right.field {
                return !left.field.starts_with(&format!("{}.", right.field))
                    && !right.field.starts_with(&format!("{}.", left.field));
            }
            if left.shape != right.shape {
                return false;
            }
        }
        if self.terminal != Terminal::Object
            || other.terminal != Terminal::Object
            || self.steps.iter().zip(&other.steps).any(|(a, b)| a != b)
        {
            return false;
        }
        let (short, long) = if self.steps.len() < other.steps.len() {
            (&self.steps, &other.steps)
        } else {
            (&other.steps, &self.steps)
        };
        long.get(short.len())
            .and_then(|s| s.field.split('.').next())
            .is_some_and(|s| !s.is_empty() && !s.bytes().all(|b| b.is_ascii_digit()))
    }
}

impl SchemaCompiler {
    pub(super) fn reference_target_owner_field(
        &self,
        schema: &FieldSchema,
        spec: &LinkTargetSpec,
        field: &str,
    ) -> Result<(), Error> {
        let (_, _, descent) = target_parts(spec);
        self.reference_owner_field(schema, spec, descent.len(), field, false, false)
    }
    pub(super) fn reference_owner_field(
        &self,
        schema: &FieldSchema,
        spec: &LinkTargetSpec,
        depth: usize,
        field: &str,
        required: bool,
        selected: bool,
    ) -> Result<(), Error> {
        let (root, selection, descent) = target_parts(spec);
        let descent = descent
            .get(..depth)
            .ok_or_else(|| invalid(field, "owner depth outside route"))?;
        let rule = schema
            .fields
            .get(root)
            .ok_or_else(|| invalid(root, "common owner root required"))?;
        let absolute = descent
            .iter()
            .fold(root.to_owned(), |base, step| full(&base, &step.field));
        let common = (|| {
            let mut current = rule;
            for step in descent {
                current = current
                    .fields
                    .get(&step.field)
                    .ok_or_else(|| invalid(field, "common owner prefix required"))?;
            }
            self.reference_owner_leaf(current, &absolute, field, required)
        })();
        if (common.is_ok() && !required)
            || !selected
            || (selection.is_none() && descent.iter().all(|s| s.variant.is_none()))
        {
            return common;
        }
        let (_, branches) =
            self.compile_route_details(root, rule, selection, descent, Terminal::Object)?;
        if branches.is_empty() {
            return Err(invalid(field, "selected owner branches required"));
        }
        // A selected reference may establish its required owner in the selected
        // case. Reuse route compilation to intersect common and case leaf types
        // and cardinalities; every selected branch must still require the owner.
        if required {
            let mut leaf_descent = descent.to_vec();
            leaf_descent.push(LinkDescentSpec {
                field: field.to_owned(),
                variant: None,
            });
            let (leaf, _) = self.compile_route_details(
                root,
                rule,
                selection,
                &leaf_descent,
                Terminal::Value(ValueType::String),
            )?;
            if leaf
                .steps
                .last()
                .is_none_or(|step| step.shape != RouteShape::Scalar)
            {
                return Err(invalid(field, "selected owner must be scalar text"));
            }
        }
        let absolute_field = full(&absolute, field);
        for branch in branches {
            if branch
                .forbidden
                .iter()
                .cloned()
                .chain(
                    branch
                        .rule
                        .forbidden
                        .iter()
                        .chain(branch.cases.iter().flat_map(|case| &case.forbidden))
                        .map(|p| full(&absolute, p)),
                )
                .any(|p| absolute_field == p || absolute_field.starts_with(&format!("{p}.")))
            {
                return Err(invalid(field, "selected owner is forbidden"));
            }
            if required {
                let leaves = branch.rule.fields.get(field).into_iter().chain(
                    branch
                        .cases
                        .iter()
                        .filter_map(|case| case.fields.get(field)),
                );
                if !leaves.clone().any(|leaf| leaf.required)
                    || leaves.clone().any(|leaf| leaf.keyword_tuple.is_some())
                {
                    return Err(invalid(
                        field,
                        "every selected owner branch must require scalar text",
                    ));
                }
            } else {
                self.reference_owner_leaf(branch.rule, &absolute, field, false)?;
            }
        }
        Ok(())
    }
    fn reference_owner_leaf(
        &self,
        owner: &FieldRule,
        absolute: &str,
        field: &str,
        required: bool,
    ) -> Result<(), Error> {
        if field.is_empty()
            || field.contains(['/', '~'])
            || field.chars().any(char::is_control)
            || field.split('.').any(|p| p.is_empty())
            || field.split('.').count() > 17
        {
            return Err(invalid(field, "bounded local owner field required"));
        }
        let rule = if let Some(rule) = owner.fields.get(field) {
            rule
        } else if !required {
            let mut current = owner;
            let mut parts = field.split('.').peekable();
            loop {
                let part = parts
                    .next()
                    .ok_or_else(|| invalid(field, "common owner field required"))?;
                let next = current
                    .fields
                    .get(part)
                    .ok_or_else(|| invalid(field, "common owner field required"))?;
                if parts.peek().is_none() {
                    break next;
                }
                if next.cardinality != Cardinality::Scalar
                    || next.fields.is_empty()
                    || next.raw_type.is_some()
                    || next.dictionary_values.is_some()
                    || next.flattened_value.is_some()
                {
                    return Err(invalid(
                        field,
                        "scalar structured common owner prefix required",
                    ));
                }
                current = next;
            }
        } else {
            return Err(invalid(field, "required common owner field missing"));
        };
        let step = self.text_step(&full(absolute, field), field, rule, None)?;
        if (required && !rule.required)
            || step.shape != RouteShape::Scalar
            || rule.keyword_tuple.is_some()
        {
            return Err(invalid(
                field,
                "scalar string owner field with required presence needed",
            ));
        }
        Ok(())
    }
}
impl Route {
    pub(super) fn owner_depth(&self, owner: &str) -> Option<usize> {
        let mut prefix = String::new();
        for (index, step) in self.steps.iter().enumerate() {
            if index != 0 {
                prefix.push('.');
            }
            prefix.push_str(&step.field);
            if prefix == owner && self.has_owner(index) {
                return Some(index);
            }
        }
        None
    }
    pub(super) fn has_owner(&self, depth: usize) -> bool {
        depth < self.steps.len().saturating_sub(1)
    }
    pub(super) fn same_owner_prefix(&self, other: &Self, depth: usize) -> bool {
        self.has_owner(depth)
            && other.has_owner(depth)
            && self
                .steps
                .iter()
                .zip(&other.steps)
                .take(depth + 1)
                .all(|(a, b)| a.field == b.field && a.shape == b.shape)
    }
    pub(super) fn matches_link_record_path(&self, path: &str, scope: Option<(&str, &str)>) -> bool {
        let route = self
            .steps
            .iter()
            .map(|step| step.field.as_str())
            .collect::<Vec<_>>();
        if !self.is_object() || route.join(".") != path {
            return false;
        }
        let Some((field, value)) = scope else {
            return true;
        };
        self.steps
            .last()
            .and_then(|step| step.selection.as_ref())
            .is_none_or(|selection| selection.field == field && selection.cases.contains(value))
    }

    pub(super) fn matches_unconditional_owner(&self, owner: &str) -> bool {
        self.when.is_none()
            && self.steps.iter().all(|step| step.selection.is_none())
            && self.matches_link_record_path(owner, None)
    }

    pub(super) fn requires_link_record_scope(&self, (field, value): (&str, &str)) -> bool {
        self.steps
            .last()
            .and_then(|step| step.selection.as_ref())
            .is_some_and(|selection| {
                selection.field == field
                    && selection.cases.len() == 1
                    && selection.cases.contains(value)
                    && !selection.untagged
            })
    }

    pub(super) fn is_object(&self) -> bool {
        self.terminal == Terminal::Object
    }
}

impl Route {
    pub(super) fn dictionary(&self) -> Option<DictionarySelection> {
        if let Terminal::Dictionary(selection) = self.terminal {
            Some(selection)
        } else {
            None
        }
    }
    pub(super) fn is_string(&self) -> bool {
        self.terminal == Terminal::Value(ValueType::String)
    }
    pub(super) fn text_array(&self) -> Option<bool> {
        let (last, owners) = self.steps.split_last()?;
        if !self.is_string()
            || owners
                .iter()
                .skip(1)
                .any(|owner| owner.shape != RouteShape::Scalar)
        {
            return None;
        }
        match last.shape {
            RouteShape::Scalar => Some(false),
            RouteShape::Array => Some(true),
            RouteShape::Either => None,
        }
    }
    pub(super) fn is_container_label_keys(&self) -> bool {
        self.terminal == Terminal::Dictionary(DictionarySelection::Keys)
            && self.steps.len() == 2
            && self.steps[0].field == "container"
            && self.steps[1].field == "labels"
            && self.steps[1].shape == RouteShape::Scalar
            && self.steps.iter().all(|s| s.selection.is_none())
    }
    pub(super) fn validates_entry_owner(&self, value: &Self, depth: usize, field: &str) -> bool {
        self.when == value.when
            && self.steps.len() == depth + 2
            && self
                .steps
                .iter()
                .zip(&value.steps)
                .take(depth + 1)
                .all(|(a, b)| a == b)
            && self.steps.last().is_some_and(|s| {
                s.field == field && s.shape == RouteShape::Scalar && s.selection.is_none()
            })
    }
}

impl Route {
    pub(super) fn static_path(&self) -> String {
        self.steps
            .iter()
            .fold(String::new(), |prefix, step| pointer(&prefix, &step.field))
    }
}

impl Route {
    pub(super) fn is_number(&self) -> bool {
        self.terminal == Terminal::Value(ValueType::Number)
    }
    pub(super) fn is_string_or_number(&self) -> bool {
        self.is_string() || self.is_number()
    }
}
impl SchemaCompiler {
    pub(super) fn inline_target_forbidden(
        &self,
        schema: &FieldSchema,
        spec: &LinkTargetSpec,
    ) -> Result<Vec<Vec<String>>, Error> {
        let (root, selection, descent) = target_parts(spec);
        let kind = match spec {
            LinkTargetSpec::Root(_) => None,
            LinkTargetSpec::Options(o) => o.value_type,
        };
        let forbidden = |root: &str,
                         selection: Option<&LinkVariantSpec>,
                         descent: &[LinkDescentSpec]|
         -> Result<Vec<String>, Error> {
            let rule = schema
                .fields
                .get(root)
                .ok_or_else(|| invalid(root, "common target root required"))?;
            let (_, branches) = self.compile_route_details(
                root,
                rule,
                selection,
                descent,
                kind.map_or(Terminal::Object, Terminal::Value),
            )?;
            Ok(branches.into_iter().flat_map(|b| b.forbidden).collect())
        };
        let mut result = vec![forbidden(root, selection, descent)?];
        if let LinkTargetSpec::Options(o) = spec {
            for a in o.alternatives.iter().flatten() {
                result.push(forbidden(&a.root, a.variant.as_ref(), &a.descend)?);
            }
        }
        Ok(result)
    }
}

impl SchemaCompiler {
    pub(super) fn inline_geo_target(
        &self,
        schema: &FieldSchema,
        spec: &LinkTargetSpec,
    ) -> Result<(), Error> {
        let (root, selection, descent) = target_parts(spec);
        let scope = descent
            .iter()
            .fold(root.to_owned(), |prefix, step| full(&prefix, &step.field));
        let absolute = full(&scope, "location");
        if self
            .reference
            .fields
            .get(&absolute)
            .is_none_or(|f| f.kind != "geo_point")
            || matches!(spec,LinkTargetSpec::Options(o) if o.value_type.is_some() || o.dictionary.is_some() || o.predicates.is_some())
        {
            return Err(invalid(&scope, "native geographic object scope required"));
        }
        let valid_leaf = |r: &FieldRule| {
            matches!(r.cardinality, Cardinality::Native | Cardinality::Scalar)
                && r.raw_type.is_none()
                && r.dictionary_values.is_none()
                && r.flattened_value.is_none()
                && r.keyword_tuple.is_none()
                && r.fields.is_empty()
                && r.variant.is_none()
                && r.value_variants.is_empty()
        };
        let Some(rule) = schema.fields.get(root) else {
            return if schema.fields.get(&absolute).is_some_and(valid_leaf) {
                Ok(())
            } else {
                Err(invalid(
                    &absolute,
                    "declared singular native point required",
                ))
            };
        };
        let branches = self.geo_route_branches(rule, root, selection, descent)?;
        for branch in branches {
            let mut leaves = Vec::new();
            if let Some(leaf) = branch.rule.fields.get("location") {
                leaves.push(leaf);
            }
            let mut forbidden = branch.forbidden;
            forbidden.extend(branch.rule.forbidden.iter().map(|p| full(&scope, p)));
            for case in branch.cases {
                if let Some(leaf) = case.fields.get("location") {
                    leaves.push(leaf);
                }
                forbidden.extend(case.forbidden.iter().map(|p| full(&scope, p)));
            }
            for variant in &branch.rule.value_variants {
                for case in variant.cases.values().chain(variant.untagged.iter()) {
                    if case.fields.get("location").is_some_and(|r| !valid_leaf(r)) {
                        return Err(invalid(&absolute, "point refinement must stay singular"));
                    }
                    forbidden.extend(case.forbidden.iter().map(|p| full(&scope, p)));
                }
            }
            if leaves.len() != 1
                || !valid_leaf(leaves[0])
                || branch.rule.raw_type.is_some()
                || branch.rule.dictionary_values.is_some()
                || branch.rule.flattened_value.is_some()
                || forbidden
                    .iter()
                    .any(|p| absolute == *p || absolute.starts_with(&format!("{p}.")))
            {
                return Err(invalid(
                    &absolute,
                    "one singular native location in every reachable branch required",
                ));
            }
        }
        Ok(())
    }
    fn geo_cases<'a>(
        &self,
        rule: &'a FieldRule,
        absolute: &str,
        selection: Option<&LinkVariantSpec>,
    ) -> Result<Vec<Vec<&'a VariantCase>>, Error> {
        let (_, selected) = self.object_step(absolute, absolute, rule, selection)?;
        let cases = if let Some(v) = rule.variant.as_ref().filter(|_| selection.is_none()) {
            v.cases
                .values()
                .map(Some)
                .chain((!v.required).then_some(v.untagged.as_ref()))
                .collect()
        } else {
            selected
        };
        let mut branches = Vec::new();
        for case in cases {
            branches.extend(layers(case)?);
            if branches.len() > MAX_BRANCHES {
                return Err(invalid(absolute, "geo branch budget exceeded (4096)"));
            }
        }
        Ok(branches)
    }
    fn geo_route_branches<'a>(
        &self,
        rule: &'a FieldRule,
        root: &str,
        selection: Option<&LinkVariantSpec>,
        descent: &[LinkDescentSpec],
    ) -> Result<Vec<Branch<'a>>, Error> {
        let mut branches = self
            .geo_cases(rule, root, selection)?
            .into_iter()
            .map(|cases| Branch {
                rule,
                cases,
                forbidden: Vec::new(),
            })
            .collect::<Vec<_>>();
        let mut absolute = root.to_owned();
        for step in descent {
            let ancestor = absolute;
            absolute = full(&ancestor, &step.field);
            let mut next = Vec::new();
            for branch in branches {
                let mut target = branch.rule.fields.get(&step.field);
                let mut forbidden = branch.forbidden;
                forbidden.extend(branch.rule.forbidden.iter().map(|p| full(&ancestor, p)));
                for variant in &branch.rule.value_variants {
                    for case in variant.cases.values().chain(variant.untagged.iter()) {
                        forbidden.extend(case.forbidden.iter().map(|p| full(&ancestor, p)));
                    }
                }
                for case in branch.cases {
                    if let Some(leaf) = case.fields.get(&step.field) {
                        if target.is_some() {
                            return Err(invalid(&absolute, "ambiguous geographic owner branch"));
                        }
                        target = Some(leaf);
                    }
                    forbidden.extend(case.forbidden.iter().map(|p| full(&ancestor, p)));
                }
                if forbidden
                    .iter()
                    .any(|p| absolute == *p || absolute.starts_with(&format!("{p}.")))
                {
                    return Err(invalid(&absolute, "forbidden geographic owner"));
                }
                let target = target.ok_or_else(|| {
                    invalid(&absolute, "geographic owner missing in reachable branch")
                })?;
                for cases in self.geo_cases(target, &absolute, step.variant.as_ref())? {
                    if next.len() >= MAX_BRANCHES {
                        return Err(invalid(&absolute, "geo branch budget exceeded (4096)"));
                    }
                    next.push(Branch {
                        rule: target,
                        cases,
                        forbidden: forbidden.clone(),
                    });
                }
            }
            branches = next;
        }
        Ok(branches)
    }
}

fn mirror_declared<'a>(
    fields: &'a BTreeMap<String, FieldRule>,
    path: &str,
) -> Option<&'a FieldRule> {
    fields.get(path).or_else(|| {
        fields.iter().find_map(|(prefix, rule)| {
            path.strip_prefix(prefix)
                .and_then(|s| s.strip_prefix('.'))
                .and_then(|rest| mirror_declared(&rule.fields, rest))
        })
    })
}
impl SchemaCompiler {
    pub(super) fn mirror_owner_field(
        &self,
        schema: &FieldSchema,
        spec: &LinkTargetSpec,
        depth: Option<usize>,
        field: &str,
    ) -> Result<(), Error> {
        reference_ownership::field_pointer(field)?;
        if field.split('.').count() > 17 {
            return Err(invalid(field, "mirror owner pointer exceeds depth bound"));
        }
        let (root, _, descent) = target_parts(spec);
        let descent = descent
            .get(..depth.unwrap_or(descent.len()))
            .ok_or_else(|| invalid(field, "mirror owner depth outside source"))?;
        let mut rule = schema
            .fields
            .get(root)
            .ok_or_else(|| invalid(root, "declared common mirror owner required"))?;
        let mut absolute = root.to_owned();
        for step in descent {
            rule = rule
                .fields
                .get(&step.field)
                .ok_or_else(|| invalid(&step.field, "common mirror owner route required"))?;
            absolute = full(&absolute, &step.field);
        }
        let mut rest = field;
        for _ in 0..16 {
            if let Some(leaf) = rule.fields.get(rest) {
                let step = self.text_step(&full(&absolute, rest), rest, leaf, None)?;
                return if step.shape == RouteShape::Scalar && leaf.keyword_tuple.is_none() {
                    Ok(())
                } else {
                    Err(invalid(field, "scalar mirror owner reference required"))
                };
            }
            let (key, child, tail) = rule
                .fields
                .iter()
                .find_map(|(key, child)| {
                    rest.strip_prefix(key)
                        .and_then(|s| s.strip_prefix('.'))
                        .map(|tail| (key, child, tail))
                })
                .ok_or_else(|| invalid(field, "declared mirror owner reference required"))?;
            absolute = full(&absolute, key);
            if self.object_step(&absolute, key, child, None)?.0.shape != RouteShape::Scalar {
                return Err(invalid(field, "scalar mirror owner ancestor required"));
            }
            rule = child;
            rest = tail;
        }
        Err(invalid(field, "mirror owner depth exceeds 16"))
    }
    pub(super) fn mirror_routes(
        &self,
        schema: &FieldSchema,
        spec: &LinkTargetSpec,
    ) -> Result<Vec<Route>, Error> {
        if matches!(spec,LinkTargetSpec::Options(o) if o.value_type.is_some() || o.predicates.is_some() || o.dictionary.is_some())
        {
            return Err(invalid("mirror", "native object routes required"));
        }
        let mut routes = vec![self.inline_target_route(schema, spec)?];
        if let LinkTargetSpec::Options(o) = spec
            && let Some(alternatives) = &o.alternatives
        {
            if alternatives.is_empty() {
                return Err(invalid("mirror", "nonempty alternatives required"));
            }
            for a in alternatives {
                if a.alternatives.is_some()
                    || a.value_type.is_some()
                    || a.predicates.is_some()
                    || a.dictionary.is_some()
                    || a.unique
                    || a.within.is_some()
                {
                    return Err(invalid(
                        "mirror",
                        "simple native object alternatives required",
                    ));
                }
                let route = self.common_route(
                    schema,
                    &a.root,
                    a.variant.as_ref(),
                    &a.descend,
                    &[],
                    Terminal::Object,
                )?;
                if routes.iter().any(|r| !r.disjoint_from(&route)) {
                    return Err(invalid(
                        "mirror",
                        "disjoint native object alternatives required",
                    ));
                }
                routes.push(route);
            }
        }
        Ok(routes)
    }
    pub(super) fn mirror_native_fields(
        &self,
        schema: &FieldSchema,
        route: &Route,
        projection: Option<&str>,
        fields: &[String],
        selected_projection: bool,
    ) -> Result<(), Error> {
        let native = self.reference.paths();
        let mut base = String::new();
        for step in &route.steps {
            base = full(&base, &step.field);
            if native
                .get(base.as_str())
                .is_none_or(|p| !matches!(p.kind(), "object" | "nested"))
            {
                return Err(invalid(&base, "native mirror object container required"));
            }
        }
        if let Some(field) = projection {
            reference_ownership::field_pointer(field)?;
            base = full(&base, field);
            if native
                .get(base.as_str())
                .is_none_or(|p| !matches!(p.kind(), "object" | "nested"))
            {
                return Err(invalid(&base, "native projection container required"));
            }
            let rule = mirror_declared(&schema.fields, &base)
                .ok_or_else(|| invalid(&base, "declared native projection required"))?;
            let shape = self.object_step(&base, field, rule, None)?.0.shape;
            if shape != RouteShape::Scalar && !selected_projection {
                return Err(invalid(
                    &base,
                    "scalar projection or exact selector required",
                ));
            }
        }
        for field in fields {
            if field.contains('.') {
                return Err(invalid(field, "direct mirror leaf required"));
            }
            let absolute = full(&base, field);
            if self
                .reference
                .fields
                .get(&absolute)
                .is_none_or(|f| f.kind != "keyword" || (projection.is_some() && !f.many))
                || mirror_declared(&schema.fields, &absolute).is_none()
            {
                return Err(invalid(
                    &absolute,
                    "declared native keyword leaf and normalized projection array required",
                ));
            }
        }
        Ok(())
    }
}

pub(super) struct TreeNodeView<'a> {
    pub(super) route: Route,
    pub(super) pool: &'a FieldRule,
    pub(super) branches: Vec<Vec<&'a VariantCase>>,
    pub(super) owner_depth: Option<usize>,
}
impl SchemaCompiler {
    pub(super) fn tree_nodes<'a>(
        &self,
        schema: &'a FieldSchema,
        spec: &crate::model::relations::TreeNodes,
    ) -> Result<TreeNodeView<'a>, Error> {
        let rule = schema
            .fields
            .get(&spec.root)
            .ok_or_else(|| invalid(&spec.root, "common structured tree root required"))?;
        if spec.descend.len() > 16 {
            return Err(invalid(&spec.root, "at most 16 node descents permitted"));
        }
        let mut descent = spec.descend.clone();
        let root_selection = if let Some(last) = descent.last_mut() {
            if last.variant.is_some() {
                return Err(invalid(
                    &spec.root,
                    "terminal tree variant must appear only in nodes.variant",
                ));
            }
            last.variant = Some(spec.variant.clone());
            None
        } else {
            Some(&spec.variant)
        };
        let (route, branches) = self.compile_route_details(
            &spec.root,
            rule,
            root_selection,
            &descent,
            Terminal::Object,
        )?;
        let pool = branches
            .first()
            .map(|b| b.rule)
            .ok_or_else(|| invalid(&spec.root, "tree node body missing"))?;
        if branches.iter().any(|b| !std::ptr::eq(b.rule, pool)) {
            return Err(invalid(
                &spec.root,
                "one common terminal node body required",
            ));
        }
        Ok(TreeNodeView {
            route,
            pool,
            branches: branches.into_iter().map(|b| b.cases).collect(),
            owner_depth: spec.descend.len().checked_sub(1),
        })
    }
    pub(super) fn tree_keyword(&self, absolute: &str, rule: &FieldRule) -> Result<(), Error> {
        let kind = self
            .reference
            .fields
            .get(absolute)
            .map(|f| f.kind.as_str())
            .or_else(|| self.extensions.get(absolute).map(|f| f.kind.as_str()));
        if kind != Some("keyword") || !rule.fields.is_empty() {
            return Err(invalid(absolute, "declared keyword reference required"));
        }
        Ok(())
    }
    pub(super) fn tree_fixed_root(&self, schema: &FieldSchema, path: &str) -> Result<Route, Error> {
        let rule = schema
            .fields
            .get(path)
            .ok_or_else(|| invalid(path, "common tree root reference required"))?;
        self.tree_keyword(path, rule)?;
        self.source_text_route(schema, &LinkTargetSpec::Root(path.into()))
    }
}
enum PoolPart<'a> {
    Literal(&'a str),
    Index(bool),
}
impl Route {
    pub(super) fn descent_count(&self) -> usize {
        self.steps.len().saturating_sub(1)
    }
    pub(super) fn tree_qualification(&self) -> Result<(String, BTreeSet<String>), Error> {
        let selection = self
            .steps
            .last()
            .and_then(|s| s.selection.as_ref())
            .ok_or_else(|| invalid("tree", "selected node discriminator required"))?;
        if selection.untagged
            || selection.cases.is_empty()
            || selection.cases.iter().any(String::is_empty)
        {
            return Err(invalid(
                "tree",
                "nonempty finite tagged node selection required",
            ));
        }
        Ok((selection.field.clone(), selection.cases.clone()))
    }
    fn pool_parts(&self) -> Vec<PoolPart<'_>> {
        let mut parts = Vec::new();
        for (i, step) in self.steps.iter().enumerate() {
            parts.extend(step.field.split('.').map(PoolPart::Literal));
            if i + 1 < self.steps.len() && step.shape != RouteShape::Scalar {
                parts.push(PoolPart::Index(step.shape == RouteShape::Either));
            }
        }
        parts
    }
    pub(super) fn overlaps_pool(&self, other: &Self) -> bool {
        let left = self.pool_parts();
        let right = other.pool_parts();
        let mut pending = vec![(0, 0)];
        let mut seen = BTreeSet::new();
        while let Some((a, b)) = pending.pop() {
            if !seen.insert((a, b)) {
                continue;
            }
            if a == left.len() || b == right.len() {
                return true;
            }
            if matches!(left[a], PoolPart::Index(true)) {
                pending.push((a + 1, b));
            }
            if matches!(right[b], PoolPart::Index(true)) {
                pending.push((a, b + 1));
            }
            let is_index = |v: &str| {
                !v.is_empty()
                    && (v == "0" || (!v.starts_with('0') && v.bytes().all(|b| b.is_ascii_digit())))
            };
            let matching = match (&left[a], &right[b]) {
                (PoolPart::Literal(a), PoolPart::Literal(b)) => a == b,
                (PoolPart::Index(_), PoolPart::Literal(v))
                | (PoolPart::Literal(v), PoolPart::Index(_)) => is_index(v),
                (PoolPart::Index(_), PoolPart::Index(_)) => true,
            };
            if matching {
                pending.push((a + 1, b + 1));
            }
        }
        false
    }
}

impl Route {
    pub(super) fn sources_from_pool(&self, pool: &Self, qualified: bool) -> bool {
        if self.steps.len() <= pool.steps.len() {
            return false;
        }
        let (Some(source), Some(owner)) = (self.steps.first(), pool.steps.first()) else {
            return false;
        };
        if source.field != owner.field
            || source.shape != owner.shape
            || (pool.steps.len() > 1
                && owner.selection.is_some()
                && source.selection != owner.selection)
            || self
                .steps
                .iter()
                .skip(1)
                .zip(pool.steps.iter().skip(1))
                .any(|(a, b)| a != b)
        {
            return false;
        }
        if !qualified {
            return true;
        }
        let selected = self
            .steps
            .get(pool.steps.len() - 1)
            .and_then(|s| s.selection.as_ref());
        let owned = pool.steps.last().and_then(|s| s.selection.as_ref());
        match (selected, owned) {
            (Some(selected), Some(owned)) => {
                selected.field == owned.field
                    && !selected.untagged
                    && !owned.untagged
                    && !selected.cases.is_empty()
                    && selected.cases.is_subset(&owned.cases)
            }
            _ => false,
        }
    }
}

impl SchemaCompiler {
    pub(super) fn tree_scalar_snapshot(
        &self,
        rule: &FieldRule,
        absolute: &str,
        field: &str,
    ) -> Result<bool, Error> {
        Ok(self.object_step(absolute, field, rule, None)?.0.shape == RouteShape::Scalar)
    }
    pub(super) fn tree_target_branches<'a>(
        &self,
        rule: &'a FieldRule,
        root: &str,
        tag: &str,
    ) -> Result<Vec<Vec<&'a VariantCase>>, Error> {
        let (_, cases) =
            self.object_step(root, root, rule, Some(&LinkVariantSpec::Name(tag.into())))?;
        let mut result = Vec::new();
        for case in cases {
            result.extend(layers(case)?);
        }
        if result.len() > MAX_BRANCHES {
            return Err(invalid(root, "tree target branch budget exceeded (4096)"));
        }
        Ok(result)
    }
}

impl Route {
    pub(super) fn is_unconditional_string_occurrence(&self, path: &str) -> bool {
        if self.when.is_some() || !self.is_string() || self.steps.is_empty() {
            return false;
        }
        let mut remaining = path;
        for (index, step) in self.steps.iter().enumerate() {
            if step.selection.is_some() {
                return false;
            }
            if index + 1 == self.steps.len() {
                return remaining == step.field;
            }
            let Some(rest) = remaining
                .strip_prefix(&step.field)
                .and_then(|s| s.strip_prefix('.'))
            else {
                return false;
            };
            remaining = rest;
        }
        false
    }
    pub(super) fn is_single_variant_string_list(&self) -> bool {
        let [owner, items] = self.steps.as_slice() else {
            return false;
        };
        self.when.is_none()
            && self.is_string()
            && owner.shape == RouteShape::Scalar
            && owner
                .selection
                .as_ref()
                .is_some_and(|tag| !tag.untagged && tag.cases.len() == 1)
            && items.shape == RouteShape::Array
            && items.selection.is_none()
    }

    pub(super) fn is_unconditional_scalar_string(&self, path: &str) -> bool {
        if self.when.is_some() || !self.is_string() || self.steps.is_empty() {
            return false;
        }
        let mut remaining = path;
        for (index, step) in self.steps.iter().enumerate() {
            if step.shape != RouteShape::Scalar || step.selection.is_some() {
                return false;
            }
            if index + 1 == self.steps.len() {
                return remaining == step.field;
            }
            let Some(rest) = remaining
                .strip_prefix(&step.field)
                .and_then(|s| s.strip_prefix('.'))
            else {
                return false;
            };
            remaining = rest;
        }
        false
    }
}

impl Route {
    /// Match a scalar text leaf whose guards are proven by this constructed owner.
    pub(super) fn matches_owner_text(
        &self,
        owner: &str,
        member: &str,
        selectors: &[(&str, Option<&str>)],
    ) -> bool {
        self.matches_owner_string(owner, member, selectors, false)
    }

    /// The caller has already checked each child collection against this native subtree.
    pub(super) fn matches_owner_subtree_text(
        &self,
        owner: &str,
        member: &str,
        selectors: &[(&str, Option<&str>)],
    ) -> bool {
        self.steps
            .last()
            .is_some_and(|step| step.shape == RouteShape::Scalar)
            && self.matches_owner_string(owner, member, selectors, true)
    }

    fn matches_owner_string(
        &self,
        owner: &str,
        member: &str,
        selectors: &[(&str, Option<&str>)],
        child_collections: bool,
    ) -> bool {
        if self.when.is_some() || !self.is_string() || owner.is_empty() || member.is_empty() {
            return false;
        }
        let mut path = String::new();
        let mut found_owner = false;
        for step in &self.steps {
            if !path.is_empty() {
                path.push('.');
            }
            path.push_str(&step.field);
            if path == owner {
                found_owner = true;
            } else if step.shape != RouteShape::Scalar && !(child_collections && found_owner) {
                // A selected owner cannot prove which ancestor occurrence applies.
                return false;
            }
            if let Some(selection) = &step.selection {
                let relative = if path == owner {
                    String::new()
                } else if let Some(rest) =
                    path.strip_prefix(owner).and_then(|s| s.strip_prefix('.'))
                {
                    format!("{rest}.")
                } else {
                    // An owner-local selector cannot prove an ancestor guard.
                    return false;
                };
                let field = format!("{relative}{}", selection.field);
                let Some((_, selected)) = selectors.iter().find(|(p, _)| *p == field) else {
                    return false;
                };
                if !match selected {
                    Some(value) => selection.cases.contains(*value),
                    None => selection.untagged,
                } {
                    return false;
                }
            }
        }
        found_owner && path == format!("{owner}.{member}")
    }
}

#[cfg(test)]
mod insertion_tests {
    use super::*;
    use crate::raw_document::RawDocument;

    fn route() -> Route {
        Route {
            steps: vec![
                Step {
                    field: "owner".into(),
                    shape: RouteShape::Scalar,
                    selection: Some(TagSelection {
                        field: "role".into(),
                        cases: BTreeSet::from(["selected".into()]),
                        untagged: false,
                    }),
                },
                Step {
                    field: "refs".into(),
                    shape: RouteShape::Array,
                    selection: None,
                },
            ],
            when: Some(TagSelection {
                field: "mode".into(),
                cases: BTreeSet::from(["active".into()]),
                untagged: false,
            }),
            terminal: Terminal::Value(ValueType::String),
        }
    }
    #[test]
    fn insertion_checks_original_conditions_with_missing_or_empty_leaf() -> Result<(), Error> {
        let route = route();
        for (raw, expected) in [
            (
                r#"{"mode":"active","owner":{"role":"selected"}}"#,
                vec!["/owner/refs"],
            ),
            (
                r#"{"mode":"active","owner":{"role":"selected","refs":[]}}"#,
                vec!["/owner/refs"],
            ),
            (r#"{"mode":"inactive","owner":{"role":"selected"}}"#, vec![]),
            (
                r#"{"mode":"inactive","owner":{"role":"selected","refs":[]}}"#,
                vec![],
            ),
            (r#"{"mode":"active","owner":{"role":"other"}}"#, vec![]),
            (r#"{"mode":"active"}"#, vec![]),
        ] {
            let document = RawDocument::parse(raw.as_bytes())?;
            let mut paths = Vec::new();
            let mut issues = Vec::new();
            route.visit_insertions(document.root(), &mut issues, |p| paths.push(p.to_owned()));
            assert_eq!(paths, expected);
            assert!(issues.is_empty());
        }
        Ok(())
    }
    #[test]
    fn insertion_preserves_selected_array_owner_and_refuses_wrong_parent_shape() -> Result<(), Error>
    {
        let mut route = route();
        route.steps[0].shape = RouteShape::Array;
        let document = RawDocument::parse(
            br#"{"mode":"active","owner":[{"role":"other"},{"role":"selected"}]}"#,
        )?;
        let mut paths = Vec::new();
        let mut issues = Vec::new();
        route.visit_insertions(document.root(), &mut issues, |p| paths.push(p.to_owned()));
        assert_eq!(paths, ["/owner/1/refs"]);
        assert!(issues.is_empty());
        let wrong = RawDocument::parse(br#"{"mode":"active","owner":{"role":"selected"}}"#)?;
        paths.clear();
        route.visit_insertions(wrong.root(), &mut issues, |p| paths.push(p.to_owned()));
        assert!(paths.is_empty());
        assert!(!issues.is_empty());
        Ok(())
    }
}
