//! Composition rules retain explicit alternatives, conditions and occurrence owners.
use super::*;

impl Association {
    pub(super) fn from_fields(fields: LinkedFields) -> Self {
        Self {
            fields,
            optional_fields: BTreeMap::new(),
            conditions: Vec::new(),
            context_fields: Vec::new(),
            relation: AssociationRelation::SameOccurrence,
        }
    }
}

fn compatible_conditions(left: &[FieldCondition], right: &[FieldCondition]) -> bool {
    left.iter().all(|a| {
        right
            .iter()
            .all(|b| a.field != b.field || condition_intersection(a, b).is_some())
    })
}

fn condition_intersection(a: &FieldCondition, b: &FieldCondition) -> Option<FieldCondition> {
    let insensitive = a.comparison == StringComparison::AsciiCaseInsensitive
        || b.comparison == StringComparison::AsciiCaseInsensitive;
    if a.field != b.field
        || !(a.equals == b.equals || (insensitive && a.equals.eq_ignore_ascii_case(&b.equals)))
    {
        return None;
    }
    // An exact child or parent restricts a case-insensitive condition.
    Some(if a.comparison == StringComparison::Exact {
        a.clone()
    } else {
        b.clone()
    })
}

fn inherit(row: &mut Association, parent: &Association) -> Result<(), &'static str> {
    if !compatible_conditions(&row.conditions, &parent.conditions) {
        return Err("conditions incompatibles avec un prérequis");
    }
    for condition in &parent.conditions {
        if let Some(existing) = row
            .conditions
            .iter_mut()
            .find(|item| item.field == condition.field)
        {
            *existing = condition_intersection(existing, condition)
                .ok_or("conditions incompatibles avec un prérequis")?;
        } else {
            row.conditions.push(condition.clone());
        }
    }
    for context in &parent.context_fields {
        if !row.context_fields.contains(context) {
            row.context_fields.push(context.clone());
        }
    }
    for (key, path) in &parent.optional_fields {
        if let Some(required) = row.fields.get(key) {
            if required != path {
                return Err("composant optionnel hérité remplacé par un autre champ");
            }
        } else if let Some(selected) = row.optional_fields.get(key) {
            if selected != path {
                return Err("composant optionnel hérité remplacé par un autre champ");
            }
        } else {
            row.optional_fields.insert(key.clone(), path.clone());
        }
    }
    if parent.relation == AssociationRelation::NetworkFlow {
        row.relation = AssociationRelation::NetworkFlow;
    }
    budget::row_shape(row).map_err(|_| "inherited association exceeds component budget")?;
    Ok(())
}

fn owners_for(
    row: &Association,
    prerequisites: &[&ResolvedObservable],
) -> Result<BTreeMap<String, String>, &'static str> {
    let mut owners = BTreeMap::new();
    for path in row.fields.values().chain(row.optional_fields.values()) {
        let found: BTreeSet<_> = prerequisites
            .iter()
            .filter_map(|p| p.field_owners.get(path))
            .collect();
        if found.len() != 1 {
            return Err("propriétaire unique requis pour chaque champ sélectionné");
        }
        if let Some(owner) = found.first() {
            owners.insert(path.clone(), (*owner).clone());
        }
    }
    Ok(owners)
}

fn validate_relation(
    row: &Association,
    owners: &BTreeMap<String, String>,
) -> Result<(), &'static str> {
    match row.relation {
        AssociationRelation::SameOccurrence => {
            if owners.values().collect::<BTreeSet<_>>().len() != 1 {
                return Err(
                    "tous les composants doivent conserver le même propriétaire, NAT compris",
                );
            }
        }
        AssociationRelation::NetworkFlow => {
            let values: BTreeSet<_> = row.fields.values().map(String::as_str).collect();
            let suffix = if values.contains("source.nat.ip") {
                ".nat"
            } else {
                ""
            };
            let source = format!("source{suffix}");
            let destination = format!("destination{suffix}");
            let expected = BTreeSet::from([
                format!("{source}.ip"),
                format!("{destination}.ip"),
                "network.transport".into(),
            ]);
            if row.fields.len() != 3 || values != expected.iter().map(String::as_str).collect() {
                return Err(
                    "flux : IP source/destination du même contexte NAT et transport natif requis",
                );
            }
            let ports = BTreeSet::from([format!("{source}.port"), format!("{destination}.port")]);
            if row.optional_fields.values().any(|p| !ports.contains(p))
                || row.optional_fields.values().collect::<BTreeSet<_>>().len()
                    != row.optional_fields.len()
                || owners
                    .values()
                    .any(|owner| owner != &source && owner != &destination && owner != "network")
            {
                return Err(
                    "flux : ports et contexte doivent appartenir aux endpoints sélectionnés",
                );
            }
        }
    }
    Ok(())
}

pub(super) fn compose(
    name: &str,
    definition: &ObservableDef,
    resolved: &BTreeMap<String, ResolvedObservable>,
    types: &NativeFields<'_>,
    object_arrays: &BTreeSet<String>,
    output_budget: &mut budget::Budget,
) -> Result<ResolvedObservable, Finding> {
    let subject = format!("{CATALOGUE_ID}#{name}");
    let failure = |code, message: &str| err(code, &subject, message);
    let prerequisites: Vec<_> = definition
        .required_observables
        .iter()
        .filter_map(|r| resolved.get(r))
        .collect();
    let optional: Vec<_> = definition
        .optional_observables
        .iter()
        .filter_map(|r| resolved.get(r))
        .collect();
    let components: BTreeSet<_> = prerequisites
        .iter()
        .flat_map(|r| r.associations.iter().flat_map(|row| row.fields.keys()))
        .collect();
    let mut rows = match (&definition.associations, &definition.linked_fields) {
        (Some(rows), None) => rows.clone(),
        (None, Some(rows)) => rows.iter().cloned().map(Association::from_fields).collect(),
        (None, None) if prerequisites.len() == 1 => prerequisites
            .first()
            .map(|p| p.associations.clone())
            .unwrap_or_default(),
        _ => {
            return Err(failure(
                "OBS4",
                "associations explicites requises pour plusieurs prérequis",
            ));
        }
    };
    if let Some(algorithm) = definition.algorithm {
        if prerequisites.iter().any(|p| !p.selectors.is_empty())
            || components.len() != 1
            || !components
                .iter()
                .any(|c| matches!(c.as_str(), "hash" | "x509-fingerprint"))
        {
            return Err(failure(
                "OBS5",
                "algorithm exige une seule famille hash ou x509-fingerprint",
            ));
        }
        let suffix = match algorithm {
            HashAlgorithm::Md5 => ".hash.md5",
            HashAlgorithm::Sha1 => ".hash.sha1",
            HashAlgorithm::Sha256 => ".hash.sha256",
            HashAlgorithm::Sha384 => ".hash.sha384",
            HashAlgorithm::Sha512 => ".hash.sha512",
        };
        if (definition.linked_fields.is_some() || definition.associations.is_some())
            && rows
                .iter()
                .any(|row| row.fields.values().any(|p| !p.ends_with(suffix)))
        {
            return Err(failure(
                "OBS5",
                "champ incompatible avec l'algorithme sélectionné",
            ));
        }
        rows.retain(|row| row.fields.values().all(|p| p.ends_with(suffix)));
    }
    if rows.is_empty() {
        return Err(failure("OBS4", "au moins une association complète requise"));
    }
    // Optional components are atomic. A composite must not become partially
    // present merely because it was listed as optional by another composite.
    for item in &optional {
        if item.associations.iter().any(|row| {
            row.fields.len() != 1
                || !row.optional_fields.is_empty()
                || !row.conditions.is_empty()
                || !row.context_fields.is_empty()
                || row.relation != AssociationRelation::SameOccurrence
        }) {
            return Err(failure(
                "OBS4",
                "composant optionnel atomique et inconditionnel requis",
            ));
        }
    }
    let all: Vec<_> = prerequisites.iter().chain(&optional).copied().collect();
    let mut seen = BTreeSet::new();
    let mut all_owners = BTreeMap::new();
    let mut used_optional = BTreeSet::new();
    let mut selectors: Selectors = BTreeMap::new();
    for row in &mut rows {
        if row.fields.keys().collect::<BTreeSet<_>>() != components {
            return Err(failure("OBS4", "composants requis exacts attendus"));
        }
        for prerequisite in &prerequisites {
            let allowed: Vec<_> = prerequisite
                .associations
                .iter()
                .filter(|allowed| {
                    allowed
                        .fields
                        .iter()
                        .all(|(k, v)| row.fields.get(k) == Some(v))
                        && compatible_conditions(&row.conditions, &allowed.conditions)
                })
                .collect();
            if allowed.len() != 1 {
                return Err(failure(
                    "OBS4",
                    "alternative de prérequis absente ou ambiguë ; qualifier les conditions",
                ));
            }
            if let Some(parent) = allowed.first() {
                inherit(row, parent).map_err(|message| failure("OBS4", message))?;
            }
        }
        for (key, path) in &row.optional_fields {
            if row.fields.contains_key(key) {
                return Err(failure("OBS4", "composant à la fois requis et optionnel"));
            }
            let inherited = prerequisites.iter().any(|p| {
                p.associations.iter().any(|a| {
                    a.fields.iter().all(|(k, v)| row.fields.get(k) == Some(v))
                        && compatible_conditions(&row.conditions, &a.conditions)
                        && a.optional_fields.get(key) == Some(path)
                })
            });
            let mut admitted = inherited;
            for (index, item) in optional.iter().enumerate() {
                if item
                    .associations
                    .iter()
                    .any(|a| a.fields.get(key) == Some(path))
                {
                    admitted = true;
                    used_optional.insert(index);
                }
            }
            if !admitted {
                return Err(failure(
                    "OBS4",
                    "champ optionnel absent des prérequis autorisés",
                ));
            }
        }
        let mut owners = owners_for(row, &all).map_err(|m| failure("OBS4", m))?;
        for (key, path) in row.fields.iter().chain(&row.optional_fields) {
            for item in &all {
                if let Some(selector) = item.selectors.get(key).and_then(|paths| paths.get(path)) {
                    let paths = selectors.entry(key.clone()).or_default();
                    if paths.get(path).is_some_and(|existing| existing != selector) {
                        return Err(failure(
                            "OBS4",
                            "sélections incompatibles pour un même composant",
                        ));
                    }
                    paths.insert(path.clone(), selector.clone());
                }
            }
        }
        // A container may hold independent From/To/CC arrays. Its owner alone
        // cannot associate an address with a display name in another mailbox.
        let mailbox_inputs: BTreeSet<_> = row
            .fields
            .iter()
            .chain(&row.optional_fields)
            .filter(|(key, path)| {
                matches!(
                    selectors.get(*key).and_then(|paths| paths.get(*path)),
                    Some(ValueSelector::Mailbox { .. })
                )
            })
            .map(|(_, path)| path)
            .collect();
        if mailbox_inputs.len() > 1 {
            return Err(failure(
                "OBS4",
                "les parties de boîte mail doivent partager le même champ d'entrée",
            ));
        }
        let mut context_paths = BTreeSet::new();
        for context in &row.context_fields {
            let kind = types.kind(&context.path);
            let endpoint = kind == Some("ip")
                || context.path.ends_with(".port")
                || context.path.ends_with(".domain");
            if !context_paths.insert(&context.path)
                || context.selector.is_some()
                || kind.is_none()
                || !dotted(&context.owner)
                || !preserves_array_owner(context, object_arrays)
                || (endpoint
                    && context.path.rsplit_once('.').map(|(parent, _)| parent)
                        != Some(context.owner.as_str()))
                || !context.path.starts_with(&format!("{}.", context.owner))
                || context.path.len() <= context.owner.len() + 1
            {
                return Err(failure(
                    "OBS2",
                    "champ de contexte unique déclaré avec propriétaire strict requis",
                ));
            }
            if owners
                .get(&context.path)
                .is_some_and(|owner| owner != &context.owner)
            {
                return Err(failure(
                    "OBS2",
                    "propriétaires contradictoires pour un même champ",
                ));
            }
            owners.insert(context.path.clone(), context.owner.clone());
        }
        let mut condition_fields = BTreeSet::new();
        for condition in &row.conditions {
            if !condition_fields.insert(&condition.field)
                || !row.fields.values().any(|p| p == &condition.field)
                || !compatible(Some(ValueType::String), types.kind(&condition.field))
            {
                return Err(failure(
                    "OBS4",
                    "condition unique sur un champ textuel requis de l'association attendue",
                ));
            }
        }
        validate_relation(row, &owners).map_err(|m| failure("OBS4", m))?;
        for condition in &mut row.conditions {
            if condition.comparison == StringComparison::AsciiCaseInsensitive {
                condition.equals.make_ascii_lowercase();
            }
        }
        row.conditions.sort();
        row.context_fields.sort();
        output_budget.row(row)?;
        if !seen.insert(row.clone()) {
            return Err(failure("OBS4", "associations uniques requises"));
        }
        for (path, owner) in owners {
            if all_owners
                .get(&path)
                .is_some_and(|existing| existing != &owner)
            {
                return Err(failure(
                    "OBS2",
                    "propriétaires contradictoires entre alternatives",
                ));
            }
            all_owners.insert(path, owner);
        }
    }
    if used_optional.len() != optional.len() {
        return Err(failure(
            "OBS4",
            "chaque prérequis optionnel doit être sélectionné par une alternative",
        ));
    }
    let role = definition.role.clone().or_else(|| {
        if prerequisites.len() == 1 {
            prerequisites.first().and_then(|p| p.role.clone())
        } else {
            None
        }
    });
    Ok(ResolvedObservable {
        field_owners: all_owners,
        associations: rows,
        role,
        value_type: if prerequisites.len() == 1 {
            prerequisites.first().and_then(|p| p.value_type)
        } else {
            None
        },
        selectors,
        description: definition.description.clone(),
    })
}
