//! Literal job URLs in a shared native pool. Existing occurrence pointers never move.
use super::*;
use crate::raw_document::RawNode;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AnchoredRecordUrl {
    pub source: String,
    pub reference: String,
    pub binding: String,
}

pub(super) fn check<'a>(
    rules: &'a [AnchoredRecordUrl],
    sources: &mut BTreeSet<&'a String>,
    targets: &mut BTreeSet<&'a String>,
) -> Result<(), Error> {
    if rules.len() > 8 {
        return Err(invalid("at most eight record URL references are supported"));
    }
    for r in rules {
        if !name(&r.source)
            || !name(&r.reference)
            || !name(&r.binding)
            || !sources.insert(&r.source)
            || !targets.insert(&r.reference)
        {
            return Err(invalid(
                "record URLs require distinct direct members and named bindings",
            ));
        }
    }
    Ok(())
}

pub(super) struct Prepared {
    routes: Vec<Vec<crate::validation::ReferenceInsertionPlan>>,
    pub(super) conditions: Vec<String>,
}
impl Prepared {
    pub(super) fn compile(
        g: &AnchoredRecordGroup,
        reference: &Value,
        plans: &[ValidationPlan],
    ) -> Result<Self, Error> {
        for r in &g.urls {
            let a = &reference["objects"][&g.source_record]["attributes"][&r.source];
            if a["type"] != "url_t" || !super::super::source_text::scalar(reference, a) {
                return Err(invalid(
                    "record URL requires a declared scalar url_t source",
                ));
            }
        }
        let mut routes = Vec::new();
        let mut conditions = Vec::new();
        for plan in plans {
            let mut refs = Vec::new();
            for r in &g.urls {
                let source = format!("{}.{}", g.target_path(), r.reference);
                if !plan.occurrence_scalar(&source, true)
                    || !plan.occurrence_scalar("url.original", true)
                    || !plan.occurrence_scalar("url.ecspect.context.role", true)
                    || !plan.object_selector("url")?.admits_array_leaf()
                {
                    return Err(invalid(
                        "record URLs require native scalar references and an appendable URL pool",
                    ));
                }
                refs.push(plan.reference_insertion(&r.binding, &source, "url.original")?);
                // Conditions on generated records are checked on the finished candidate.
                // Existing URL objects are immutable; new roles are explicit constants.
                conditions.extend(
                    plan.reference_insertion_conditions(&r.binding, &source, "url.original")?
                        .into_iter()
                        .filter(|p| {
                            !p.starts_with(&format!("{}.", g.target_path()))
                                && !p.starts_with("url.")
                        }),
                );
            }
            routes.push(refs);
        }
        Ok(Self { routes, conditions })
    }
    pub(super) fn validate(
        &self,
        route: usize,
        pool: &Pool<'_>,
        text: &str,
    ) -> Result<(), Refusal> {
        if pool.references.is_empty() {
            return Ok(());
        }
        let doc = RawDocument::parse(text.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        let routes = self.routes.get(route).ok_or(Refusal::Representation)?;
        for (index, source, target) in &pool.references {
            if !routes
                .get(*index)
                .is_some_and(|r| r.allows(&doc, source, target))
            {
                return Err(Refusal::Association);
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Default, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub(in crate::conversion) enum Policy {
    #[default]
    ObservedOriginal,
    Untagged,
}
pub(in crate::conversion) struct Pool<'a> {
    root: RawNode<'a>,
    initialized: bool,
    original: Option<RawNode<'a>>,
    original_count: usize,
    scalar: bool,
    index: BTreeMap<(Policy, String), String>,
    additions: Vec<String>,
    references: Vec<(usize, String, String)>,
}
impl<'a> Pool<'a> {
    pub(in crate::conversion) fn new(root: RawNode<'a>) -> Self {
        Self {
            root,
            initialized: false,
            original: None,
            original_count: 0,
            scalar: false,
            index: BTreeMap::new(),
            additions: Vec::new(),
            references: Vec::new(),
        }
    }
    fn index_existing(
        &mut self,
        node: RawNode<'_>,
        pointer: String,
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        if node.kind() != Kind::Object {
            return Err(Refusal::ContextShape);
        }
        let role = observe(node, &["ecspect", "context", "role"]);
        let eligible = match (role.observation.state, role.node) {
            (ObservationState::Absent, _) => true,
            (ObservationState::Present, Some(n)) => n.string() == Some("observed_original_url"),
            _ => return Err(Refusal::ContextShape),
        };
        if eligible && let Some(text) = node.get("original").and_then(RawNode::string) {
            charge(budget, text.len() * 2 + pointer.len() * 2 + 128)?;
            self.index
                .entry((Policy::ObservedOriginal, text.to_owned()))
                .or_insert_with(|| pointer.clone());
            if role.observation.state == ObservationState::Absent {
                self.index
                    .entry((Policy::Untagged, text.to_owned()))
                    .or_insert(pointer);
            }
        }
        Ok(())
    }
    fn initialize(&mut self, budget: &mut usize) -> Result<(), Refusal> {
        if self.initialized {
            return Ok(());
        }
        self.initialized = true;
        self.original = self.root.get("url");
        if let Some(node) = self.original {
            charge(budget, compact(node, *budget)?.len() + 128)?;
            if node.kind() == Kind::Object {
                self.scalar = true;
                self.original_count = 1;
                self.index_existing(node, "/url/original".into(), budget)?;
            } else {
                let items = node.items().ok_or(Refusal::ContextShape)?;
                if items.len() > 4096 {
                    return Err(Refusal::OutputLimit);
                }
                self.original_count = items.len();
                for (i, node) in items.enumerate() {
                    self.index_existing(node, format!("/url/{i}/original"), budget)?;
                }
            }
        }
        Ok(())
    }
    pub(in crate::conversion) fn add(
        &mut self,
        rule: &AnchoredRecordUrl,
        index: usize,
        record: RawNode<'_>,
        pointers: (&str, &str),
        output: (&mut Map<String, Value>, &mut Vec<RecordPair>),
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        self.add_with_policy(
            (rule, Policy::ObservedOriginal),
            index,
            record,
            pointers,
            output,
            budget,
        )
    }
    pub(in crate::conversion) fn add_with_policy(
        &mut self,
        rule: (&AnchoredRecordUrl, Policy),
        index: usize,
        record: RawNode<'_>,
        pointers: (&str, &str),
        output: (&mut Map<String, Value>, &mut Vec<RecordPair>),
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        let (rule, policy) = rule;
        let Some(node) = record.get(&rule.source) else {
            return Ok(());
        };
        let text = node.string().ok_or(Refusal::SourceValue)?;
        self.initialize(budget)?;
        charge(budget, text.len() + 64)?;
        let key = (policy, text.to_owned());
        let pointer = if let Some(pointer) = self.index.get(&key) {
            charge(budget, pointer.len())?;
            pointer.clone()
        } else {
            if self.scalar {
                return Err(Refusal::Representation);
            }
            let position = self.original_count + self.additions.len();
            if position >= 4096 {
                return Err(Refusal::OutputLimit);
            }
            let encoded = compact(node, *budget)?;
            charge(budget, encoded.len() * 2 + text.len() + 256)?;
            let pointer = format!("/url/{position}/original");
            self.additions.push(match policy {
                Policy::ObservedOriginal => format!("{{\"original\":{},\"ecspect\":{{\"context\":{{\"role\":\"observed_original_url\"}}}}}}",encoded),
                Policy::Untagged => format!("{{\"original\":{encoded}}}"),
            });
            self.index.insert(key, pointer.clone());
            if policy == Policy::Untagged {
                charge(budget, text.len() + pointer.len() + 64)?;
                self.index
                    .entry((Policy::ObservedOriginal, text.to_owned()))
                    .or_insert_with(|| pointer.clone());
            }
            pointer
        };
        let (sp, tp) = pointers;
        let (values, pairs) = output;
        charge(
            budget,
            (sp.len() + rule.source.len()) * 2
                + (tp.len() + rule.reference.len()) * 2
                + pointer.len() * 3
                + 192,
        )?;
        let source = format!("{sp}/{}", rule.source);
        let target = format!("{tp}/{}", rule.reference.replace('.', "/"));
        values.insert(rule.reference.clone(), Value::String(pointer.clone()));
        pairs.push(RecordPair {
            source: source.clone(),
            target: pointer.clone(),
        });
        pairs.push(RecordPair {
            source,
            target: target.clone(),
        });
        self.references.push((index, target, pointer));
        Ok(())
    }
    pub(in crate::conversion) fn changed(&self) -> bool {
        !self.additions.is_empty()
    }
    pub(in crate::conversion) fn publish(&self, candidate: String) -> Result<String, Refusal> {
        if self.additions.is_empty() {
            return Ok(candidate);
        }
        let mut output = String::from("[");
        let mut first = true;
        if let Some(original) = self.original {
            for node in original.items().ok_or(Refusal::ContextShape)? {
                if !first {
                    output.push(',');
                }
                first = false;
                output.push_str(&compact(node, 1024 * 1024 - output.len())?);
            }
        }
        for item in &self.additions {
            if !first {
                output.push(',');
            }
            first = false;
            output.push_str(item);
        }
        output.push(']');
        let doc = RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        let values = RawDocument::parse(output.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        let path = [Segment::Key("url")];
        let edits = [LocatedEdit {
            value: values.root(),
            target: &path,
        }];
        let result = if self.original.is_some() {
            edit::render_object_appends_at(doc.root(), &edits)
        } else {
            edit::render_at(doc.root(), &edits)
        };
        result
            .map_err(|_| Refusal::ContextShape)?
            .ok_or(Refusal::OutputLimit)
    }
}

fn compact(node: RawNode<'_>, limit: usize) -> Result<String, Refusal> {
    super::super::projection::compact_json(node, limit)
        .map_err(|_| Refusal::Representation)?
        .ok_or(Refusal::OutputLimit)
}
