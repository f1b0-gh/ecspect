//! Prepare capability references together and publish one in-memory candidate.
use super::{
    Refusal,
    iam_capability_identity::{self, Location},
    iam_privilege_anchor, iam_privilege_values,
};
use crate::{
    packages::transition::edit::{
        LocatedEdit, Segment, render_at_and_append_objects, render_text_appends_at,
    },
    raw_document::{Limits, RawDocument, RawNode},
    validation::resolve_pointer,
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

const POOL: &str = "/event/ecspect/analyzed_permissions";
const POOL_PREFIX: &str = "/event/ecspect/analyzed_permissions/";
const POOL_PATH: &[Segment<'_>] = &[
    Segment::Key("event"),
    Segment::Key("ecspect"),
    Segment::Key("analyzed_permissions"),
];

pub(super) struct Receipt<'a> {
    pub(super) location: Location,
    pub(super) references: Vec<String>,
    pub(super) unconverted: Vec<(usize, &'a str)>,
    pub(super) attack_unconverted: Vec<String>,
}

pub(super) struct Batch<'a> {
    original: RawNode<'a>,
    staged: RawNode<'a>,
    start: usize,
    budget: usize,
    rows: Vec<Value>,
    associations: BTreeMap<usize, iam_privilege_anchor::Prepared<'a>>,
    selected: BTreeSet<Location>,
    written: BTreeSet<String>,
    patches: Vec<(Location, Vec<String>)>,
    fresh: BTreeMap<(usize, usize), Vec<Value>>,
}

impl<'a> Batch<'a> {
    /// The caller validates both native inputs against the selected plan.
    pub(super) fn new(original: RawNode<'a>, staged: RawNode<'a>) -> Result<Self, Refusal> {
        let start = match resolve_pointer(staged, POOL) {
            Some(pool) => pool.items().ok_or(Refusal::ContextShape)?.len(),
            None => 0,
        };
        Ok(Self {
            original,
            staged,
            start,
            budget: Limits::default().max_bytes,
            rows: Vec::new(),
            associations: BTreeMap::new(),
            selected: BTreeSet::new(),
            written: BTreeSet::new(),
            patches: Vec::new(),
            fresh: BTreeMap::new(),
        })
    }

    pub(super) fn add<'source>(
        &mut self,
        prepared: &iam_privilege_values::Prepared,
        source: (RawNode<'source>, RawNode<'source>),
        analysis: usize,
    ) -> Result<Receipt<'source>, Refusal> {
        let selected =
            iam_capability_identity::select(source, analysis, self.original, self.staged)?;
        let mut location = selected.location;
        let service = (location.analysis, location.service);
        if selected.fresh_attack.is_some() {
            location.capability = self.fresh.get(&service).map_or(0, Vec::len);
            if location.capability >= 4096 {
                return Err(Refusal::OutputLimit);
            }
        }
        if self.selected.contains(&location) {
            return Err(Refusal::SourceContextIdentity);
        }
        let path = format!(
            "/event/ecspect/permission_analysis/{analysis}/service_analysis/{}/attack_capabilities/{}/privilege_refs",
            location.service, location.capability,
        );
        let existing = if selected.fresh_attack.is_none() {
            Some(
                resolve_pointer(self.staged, &path)
                    .and_then(RawNode::items)
                    .ok_or(Refusal::ContextShape)?,
            )
        } else {
            None
        };
        let attack_unconverted = iam_capability_identity::unconverted_attack(
            source.1.get("attack").ok_or(Refusal::SourceValue)?,
        )?;
        let source = source
            .1
            .get("privilege_info_list")
            .and_then(RawNode::items)
            .ok_or(Refusal::SourceValue)?;
        if source.len() > 4096 {
            return Err(Refusal::OutputLimit);
        }
        let mut receipt = Receipt {
            location,
            references: Vec::new(),
            unconverted: Vec::new(),
            attack_unconverted,
        };
        let mut budget = self.budget;
        for path in &receipt.attack_unconverted {
            budget = budget
                .checked_sub(path.len() + 32)
                .ok_or(Refusal::OutputLimit)?;
        }
        if let Some(attack) = &selected.fresh_attack {
            let bytes = serde_json::to_vec(attack).map_err(|_| Refusal::Representation)?;
            budget = budget
                .checked_sub(bytes.len() + 128)
                .ok_or(Refusal::OutputLimit)?;
        }
        if source.len() == 0 {
            if existing.is_some_and(|rows| rows.len() != 0) {
                return Err(Refusal::TargetConflict);
            }
            if let Some(attack) = selected.fresh_attack {
                self.fresh
                    .entry(service)
                    .or_default()
                    .push(json!({"attack":attack,"privilege_refs":[]}));
            }
            self.selected.insert(location);
            self.budget = budget;
            return Ok(receipt);
        }

        let grant = match self.associations.entry(analysis) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => entry.insert(
                iam_privilege_anchor::prepare(self.original, self.staged, analysis)?,
            ),
        };
        let mut rows = Vec::new();
        for (index, node) in source.enumerate() {
            let privilege = prepared.read(node)?;
            let witness = grant.bind(privilege.name)?;
            let mut row = privilege.native;
            row.insert("binding".into(), Value::from(witness.role));
            row.insert("owner_ref".into(), Value::from(witness.owner));
            row.insert("value_ref".into(), Value::from(witness.permission));
            let row = Value::Object(row);
            let bytes = serde_json::to_vec(&row).map_err(|_| Refusal::Representation)?;
            let extra = privilege
                .unconverted
                .iter()
                .map(|path| path.len() + 32)
                .sum::<usize>();
            budget = budget
                .checked_sub(bytes.len().saturating_add(extra).saturating_add(128))
                .ok_or(Refusal::OutputLimit)?;
            rows.push(row);
            receipt
                .unconverted
                .extend(privilege.unconverted.into_iter().map(|path| (index, path)));
        }
        if existing.as_ref().is_none_or(|rows| rows.len() == 0) {
            let offset = self.start.saturating_add(self.rows.len());
            if offset.saturating_add(rows.len()) > 4096 {
                return Err(Refusal::OutputLimit);
            }
            receipt.references = (offset..offset + rows.len())
                .map(|index| format!("{POOL}/{index}"))
                .collect();
            if let Some(attack) = selected.fresh_attack {
                self.fresh
                    .entry(service)
                    .or_default()
                    .push(json!({"attack":attack,"privilege_refs":receipt.references}));
            } else {
                self.patches.push((location, receipt.references.clone()));
            }
            self.rows.extend(rows);
        } else if let Some(existing) = existing {
            receipt.references = replay(self.staged, rows, existing, &self.written)?;
        }
        self.written.extend(receipt.references.iter().cloned());
        self.selected.insert(location);
        self.budget = budget;
        Ok(receipt)
    }

    pub(super) fn finish(self) -> Result<Option<String>, Refusal> {
        if self.patches.is_empty() && self.fresh.is_empty() {
            return Ok(None);
        }
        let refs: Vec<_> = self.patches.iter().map(|(_, refs)| refs).collect();
        let services: Vec<_> = self
            .fresh
            .keys()
            .map(|&(analysis, service)| {
                segments(Location {
                    analysis,
                    service,
                    capability: 0,
                })
            })
            .collect();
        let capabilities = self.fresh.values().collect::<Vec<_>>();
        let bundle =
            serde_json::to_vec(&json!({"rows":self.rows,"refs":refs,"capabilities":capabilities}))
                .map_err(|_| Refusal::Representation)?;
        let bundle = RawDocument::parse(&bundle).map_err(|_| Refusal::OutputLimit)?;
        let values = bundle.root();
        let mut appends: Vec<_> = values
            .get("rows")
            .and_then(RawNode::items)
            .ok_or(Refusal::Representation)?
            .map(|value| LocatedEdit {
                value,
                target: POOL_PATH,
            })
            .collect();
        let capabilities = values
            .get("capabilities")
            .and_then(RawNode::items)
            .ok_or(Refusal::Representation)?;
        for (rows, target) in capabilities.zip(&services) {
            for value in rows.items().ok_or(Refusal::Representation)? {
                appends.push(LocatedEdit {
                    value,
                    target: &target[..7],
                });
            }
        }
        let enriched = render_at_and_append_objects(self.staged, &[], &appends)
            .map_err(|_| Refusal::TargetConflict)?
            .ok_or(Refusal::OutputLimit)?;
        if self.patches.is_empty() {
            return Ok(Some(enriched));
        }
        let enriched = RawDocument::parse(enriched.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        let locations: Vec<_> = self
            .patches
            .iter()
            .map(|(index, _)| segments(*index))
            .collect();
        let refs = values
            .get("refs")
            .and_then(RawNode::items)
            .ok_or(Refusal::Representation)?;
        let edits = refs
            .zip(&locations)
            .map(|(value, target)| LocatedEdit { value, target })
            .collect::<Vec<_>>();
        let candidate = render_text_appends_at(enriched.root(), &edits)
            .map_err(|_| Refusal::TargetConflict)?
            .ok_or(Refusal::OutputLimit)?;
        Ok(Some(candidate))
    }
}

fn replay<'a>(
    staged: RawNode<'a>,
    rows: Vec<Value>,
    existing: impl ExactSizeIterator<Item = RawNode<'a>>,
    written: &BTreeSet<String>,
) -> Result<Vec<String>, Refusal> {
    let mut seen = BTreeSet::new();
    if existing.len() != rows.len() {
        return Err(Refusal::TargetConflict);
    }
    let mut result = Vec::new();
    for (reference, row) in existing.zip(&rows) {
        let reference = reference.string().ok_or(Refusal::ContextShape)?;
        let canonical = serde_json::to_vec(row).map_err(|_| Refusal::Representation)?;
        let expected = RawDocument::parse(&canonical).map_err(|_| Refusal::OutputLimit)?;
        if !seen.insert(reference)
            || written.contains(reference)
            || !reference
                .strip_prefix(POOL_PREFIX)
                .is_some_and(|suffix| !suffix.contains('/'))
            || !resolve_pointer(staged, reference)
                .is_some_and(|node| node.same_value(expected.root()))
        {
            return Err(Refusal::TargetConflict);
        }
        result.push(reference.into());
    }
    Ok(result)
}

fn segments(target: Location) -> [Segment<'static>; 9] {
    [
        Segment::Key("event"),
        Segment::Key("ecspect"),
        Segment::Key("permission_analysis"),
        Segment::Index(target.analysis),
        Segment::Key("service_analysis"),
        Segment::Index(target.service),
        Segment::Key("attack_capabilities"),
        Segment::Index(target.capability),
        Segment::Key("privilege_refs"),
    ]
}
