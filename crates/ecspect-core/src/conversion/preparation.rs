//! Per-call source epoch and lazily admitted target preparation; never a global cache.
use super::*;
use crate::{packages::Composition, validation::selection::SelectionPreparation};
use std::{path::Path, sync::Arc};

pub(super) fn decode_spec(nickel: &[u8]) -> Result<contract::Spec, Error> {
    if nickel.len() > 256 * 1024 {
        return Err(invalid("conversion declaration byte limit exceeded"));
    }
    let spec: contract::Spec = capture::metadata(nickel)
        .map_err(|_| invalid("invalid standalone conversion declaration"))?;
    spec.check()?;
    Ok(spec)
}

fn check_epoch(root: &Path, before: &snapshot::Snapshot) -> Result<(), Error> {
    if snapshot::capture(root)? != *before {
        return Err(invalid("catalogue changed during conversion preparation"));
    }
    Ok(())
}

pub(super) struct Preparation<'a> {
    catalogue: &'a Catalogue,
    before: &'a snapshot::Snapshot,
    release: OcsfRelease,
    source: Option<serde_json::Value>,
    reference: Option<EcsReference>,
    selection: Option<SelectionPreparation<'a>>,
    composition: Option<Arc<Composition>>,
}
impl<'a> Preparation<'a> {
    pub(super) fn new(
        catalogue: &'a Catalogue,
        before: &'a snapshot::Snapshot,
        release: OcsfRelease,
    ) -> Self {
        Self {
            catalogue,
            before,
            release,
            source: None,
            reference: None,
            selection: None,
            composition: None,
        }
    }
    pub(super) fn check_sources(&self) -> Result<(), Error> {
        let root = self.catalogue.repository_root()?;
        if self.selection.is_some() {
            crate::packages::check_sources(root, self.composition.as_deref())?;
        }
        check_epoch(root, self.before)
    }
    pub(super) fn compile(
        &mut self,
        nickel: &[u8],
        spec: contract::Spec,
    ) -> Result<ConversionPlan, Error> {
        let fresh = self.catalogue;
        let root = fresh.repository_root()?;
        let before = self.before;
        self.check_sources()?;
        if spec.source.version != self.release.version()
            || spec.source.nickel_sha256 != self.release.nickel_sha256()
        {
            return Err(invalid("OCSF reference differs from the pinned SDK source"));
        }
        if self.source.is_none() {
            EcsReference::check_root(root)?;
            self.source = Some(self.release.load(root)?);
        }
        let source = self
            .source
            .as_ref()
            .ok_or_else(|| invalid("missing OCSF preparation"))?;
        let class = &source["classes"][&spec.source.class];
        if class["uid"].as_u64() != Some(spec.source.class_uid) {
            return Err(invalid("OCSF class UID differs"));
        }
        let category_uid = class["category_uid"]
            .as_u64()
            .ok_or_else(|| invalid("missing OCSF class category UID"))?;
        let attributes = class["attributes"]
            .as_object()
            .ok_or_else(|| invalid("missing OCSF class attributes"))?;
        let activities = attributes
            .get("activity_id")
            .and_then(|v| v.get("enum"))
            .and_then(|v| v.as_object())
            .ok_or_else(|| invalid("missing OCSF activities"))?;
        let expected = activities
            .keys()
            .map(|s| {
                s.parse::<u64>()
                    .map_err(|_| invalid("invalid OCSF activity ID"))
            })
            .collect::<Result<BTreeSet<_>, _>>()?;
        let activity_routes: BTreeMap<_, _> = spec
            .routes
            .iter()
            .enumerate()
            .flat_map(|(index, r)| r.source_activities.iter().map(move |id| (*id, index)))
            .collect();
        if activity_routes.keys().copied().collect::<BTreeSet<_>>() != expected {
            return Err(invalid(
                "all pinned source activities require an explicit route",
            ));
        }
        if self.reference.is_none() {
            self.reference = Some(EcsReference::load()?);
        }
        let reference = self
            .reference
            .as_ref()
            .ok_or_else(|| invalid("missing ECS preparation"))?;
        let mut objects = BTreeMap::new();
        let mut descriptions =
            declaration_descriptions(&spec.rules, &spec.record_groups, source, &spec.source.class)?;
        descriptions.extend(reference_value_descriptions(
            &spec.reference_value_groups,
            source,
            &spec.source.class,
        )?);
        descriptions.extend(anchored_records::descriptions(
            &spec.anchored_record_groups,
            source,
        )?);
        descriptions.extend(source_owned_groups::descriptions(
            &spec.source_owned_groups,
            source,
            &spec.source.class,
        )?);
        descriptions.extend(fresh_records::descriptions(
            spec.fresh_records.as_ref(),
            source,
            &spec.source.class,
        )?);
        descriptions.extend(connection_groups::descriptions(
            spec.connection_records.as_ref(),
            source,
            &spec.source.class,
        )?);
        descriptions.extend(peer_record_descriptions(
            spec.peer_records.as_ref(),
            source,
            &spec.source.class,
        )?);
        descriptions.extend(cloud_origin::descriptions(
            spec.cloud_origin.as_ref(),
            source,
            &spec.source.class,
        )?);
        let mut prepared_groups = Vec::new();
        for group in &spec.record_groups {
            let mut prepared = record_groups::Prepared::compile(group, source, &spec.source.class)?;
            prepared.prepare_singletons(group, source, &spec.source.class, fresh, reference)?;
            prepared_groups.push(prepared);
        }

        let mut enumerations = Vec::new();
        let mut object_enumerations = Vec::new();
        let mut timestamps = Vec::new();
        let mut singletons = Vec::new();
        let mut singleton_strings = Vec::new();
        let mut uid_pairs = Vec::new();
        let mut object_strings = Vec::new();
        let mut object_texts = Vec::new();
        let mut object_timestamps = Vec::new();
        let mut object_timestamp_pairs = Vec::new();
        let mut object_geographics = Vec::new();
        let mut singleton_geographics = Vec::new();
        let mut fingerprints = Vec::new();
        let mut required_scalars = BTreeSet::new();
        let mut port_scalars = BTreeSet::new();
        for rule in &spec.rules {
            fingerprints.push(match rule {
                Rule::RawDataFingerprint(r) => Some(fingerprint::Prepared::compile(
                    r,
                    source,
                    &spec.source.class,
                    fresh,
                    reference,
                )?),
                Rule::ReportedHassh(r) => Some(fingerprint::Prepared::compile_hassh(
                    r,
                    source,
                    &spec.source.class,
                    fresh,
                    reference,
                )?),
                _ => None,
            });
            object_geographics.push(match rule {
                Rule::ObjectGeographic(r) => Some(object_geographic::Prepared::compile(
                    r,
                    source,
                    &spec.source.class,
                )?),
                _ => None,
            });
            singleton_geographics.push(match rule {
                Rule::SingletonGeographic(r) => Some(singleton_geographic::Prepared::compile(
                    r,
                    source,
                    &spec.source.class,
                )?),
                _ => None,
            });
            object_timestamp_pairs.push(match rule {
                Rule::ObjectPreservedTimestampPair(r) => Some(
                    object_timestamp::PreservedPrepared::compile(r, source, &spec.source.class)?,
                ),
                _ => None,
            });
            object_timestamps.push(match rule {
                Rule::ObjectPairedTimestampMillis(r) => Some(object_timestamp::Prepared::compile(
                    r,
                    source,
                    &spec.source.class,
                )?),
                _ => None,
            });
            object_texts.push(match rule {
                Rule::ObjectText(r) => Some(object_text::Prepared::compile(
                    r,
                    source,
                    &spec.source.class,
                )?),
                _ => None,
            });
            object_strings.push(match rule {
                Rule::ObjectString(r) => Some(object_string::Prepared::compile(
                    r,
                    source,
                    &spec.source.class,
                )?),
                Rule::ObjectNonnegativeInteger(r) if !r.reference_witnesses.is_empty() => {
                    Some(object_string::Prepared::compile_source_path(
                        r.object_path(),
                        source,
                        &spec.source.class,
                    )?)
                }
                _ => None,
            });
            uid_pairs.push(match rule {
                Rule::ObjectUidPair(r) => Some(uid_pair::Prepared::compile_object(
                    r,
                    source,
                    &spec.source.class,
                )?),
                Rule::SingletonUidPair(r) => {
                    Some(uid_pair::Prepared::compile(r, source, &spec.source.class)?)
                }
                _ => None,
            });
            singleton_strings.push(match rule {
                Rule::SingletonString(r) => Some(singleton_string::Prepared::compile(
                    r,
                    source,
                    &spec.source.class,
                )?),
                _ => None,
            });
            singletons.push(match rule {
                Rule::SingletonNonnegativeInteger(r) => Some(singleton_integer::Prepared::compile(
                    r,
                    source,
                    &spec.source.class,
                )?),
                _ => None,
            });
            timestamps.push(match rule {
                Rule::PairedTimestampMillis(r) => {
                    Some(temporal::Prepared::compile(r, attributes, reference)?)
                }
                Rule::TimezoneOffsetMinutes(r) => {
                    Some(temporal::check_timezone(r, attributes, reference)?)
                }
                Rule::DurationMillisToNanos(r) => {
                    Some(temporal::check_duration(r, attributes, reference)?)
                }
                _ => None,
            });
            if let Rule::ObjectToJsonText(r) = rule {
                let attr = attributes
                    .get(&r.source_field)
                    .ok_or_else(|| invalid("unknown OCSF source field"))?;
                let source_type = if r.any_json_value {
                    "json_t"
                } else {
                    "object_t"
                };
                if attr["type"] != source_type
                    || attr["is_array"] == true
                    || attr.get("enum").is_some()
                {
                    return Err(invalid(
                        "encoded JSON requires the declared scalar OCSF source type",
                    ));
                }
                if r.any_json_value && attr["requirement"] == "required" {
                    required_scalars.insert(r.source_field.clone());
                }
            }
            if let Rule::IdentityByteCount(r) = rule {
                let attr = attributes
                    .get(&r.source_field)
                    .ok_or_else(|| invalid("unknown OCSF source field"))?;
                if attr["type"] != "long_t"
                    || attr["is_array"] == true
                    || attr.get("enum").is_some()
                {
                    return Err(invalid(
                        "identity_byte_count requires a scalar OCSF long without an enumeration",
                    ));
                }
            }
            if let Rule::GuardedSignedInteger(r) = rule
                && guarded_integer::check_source(r, source, &spec.source.class, &expected)?
            {
                required_scalars.insert(r.source_field.clone());
            }
            if let Rule::IdentityNonnegativeInteger(r) = rule {
                let attr = attributes
                    .get(&r.source_field)
                    .ok_or_else(|| invalid("unknown OCSF source field"))?;
                let valid_domain = if r.enum_codes.is_empty() {
                    attr.get("enum").is_none()
                } else {
                    attr.get("enum")
                        .and_then(serde_json::Value::as_object)
                        .is_some_and(|domain| {
                            domain.len() == r.enum_codes.len()
                                && r.enum_codes
                                    .iter()
                                    .all(|code| domain.contains_key(&code.to_string()))
                        })
                };
                let port_type = &source["dictionary"]["types"]["attributes"]["port_t"];
                let port = attr["type"] == "port_t"
                    && !r.source_array
                    && r.enum_codes.is_empty()
                    && port_type["type"] == "integer_t"
                    && port_type["range"] == serde_json::json!([0, u16::MAX]);
                if !(matches!(attr["type"].as_str(), Some("integer_t" | "long_t")) || port)
                    || (attr["is_array"] == true) != r.source_array
                    || !valid_domain
                {
                    return Err(invalid(
                        "reported integer source type, cardinality or code domain differs",
                    ));
                }
                if port {
                    port_scalars.insert(r.source_field.clone());
                }
                if (port || !r.enum_codes.is_empty()) && attr["requirement"] == "required" {
                    required_scalars.insert(r.source_field.clone());
                }
            }
            if let Rule::SignedIntegerOrDecimal(r) = rule {
                let attr = attributes
                    .get(&r.source_field)
                    .ok_or_else(|| invalid("unknown OCSF source field"))?;
                if !matches!(attr["type"].as_str(), Some("integer_t" | "long_t"))
                    || !matches!(
                        attr.get("is_array"),
                        None | Some(serde_json::Value::Bool(false))
                    )
                    || attr.get("enum").is_some()
                    || !matches!(
                        attr["requirement"].as_str(),
                        Some("required" | "recommended" | "optional")
                    )
                {
                    return Err(invalid(
                        "signed integer fallback requires a scalar unenumerated OCSF integer with explicit presence",
                    ));
                }
                if attr["requirement"] == "required" {
                    required_scalars.insert(r.source_field.clone());
                }
            }
            if let Rule::IdentityString(r) | Rule::LowercaseString(r) = rule {
                let attr = attributes
                    .get(&r.source_field)
                    .ok_or_else(|| invalid("unknown OCSF source field"))?;
                if !source_text::with_shape(source, attr, r.source_array) {
                    return Err(invalid(
                        "text conversion requires the declared OCSF string cardinality, without an enumeration and with explicit presence requirements",
                    ));
                }
                if attr["requirement"] == "required" {
                    required_scalars.insert(r.source_field.clone());
                }
            }
            if let Rule::IdentityBoolean(r) = rule {
                let attr = attributes
                    .get(&r.source_field)
                    .ok_or_else(|| invalid("unknown OCSF source field"))?;
                if attr["type"] != "boolean_t"
                    || attr["is_array"] == true
                    || attr.get("enum").is_some()
                {
                    return Err(invalid(
                        "identity_boolean requires an unconstrained scalar OCSF boolean",
                    ));
                }
            }
            if let Rule::ObjectNonnegativeInteger(r) = rule {
                object_integer::check_source(r, source, &spec.source.class)?;
            }
            for id in rule
                .targets()
                .filter_map(|(path, _)| rule.target_object_at(path))
            {
                if !objects.contains_key(id) {
                    let object = match fresh.typed_definition(id)? {
                        Definition::NativeObject(v) | Definition::ExtensionObject(v) => v,
                        _ => return Err(invalid("target owner must be an object declaration")),
                    };
                    objects.insert(id.to_owned(), object);
                }
            }
            let owner = rule.target_object().and_then(|id| objects.get(id));
            for (path, kind) in rule.targets() {
                // Only the main enum value may use a declared ECS field. The
                // official type/cardinality/vocabulary is checked by Prepared;
                // auxiliary observed labels and codes still need their owner.
                let ecs_enum = matches!(rule, Rule::PairedEnumeration(r)
                    if path == r.target_path && reference.fields.contains_key(path))
                    || matches!(rule, Rule::ObjectPairedEnumeration(r)
                        if path == r.target_path && reference.fields.contains_key(path));
                let ecs_dns_response = matches!(rule, Rule::DnsResponseCode(r) if path == r.target_path)
                    && reference
                        .fields
                        .get(path)
                        .is_some_and(|field| field.kind == "keyword" && !field.many);
                let ecs_integer_enum = matches!(rule, Rule::PairedIntegerEnumeration(_))
                    && reference.fields.get(path).is_some_and(|field| {
                        field.kind == kind && !field.many && field.values.is_empty()
                    });
                let ecs_text = reference.fields.get(path).is_some_and(|field| {
                    field.values.is_empty()
                        && match rule {
                            Rule::IdentityString(r) | Rule::LowercaseString(r) => {
                                field.kind == r.target_kind.as_str() && !field.many
                            }
                            Rule::ObjectText(r) => {
                                field.kind == r.target_kind.as_str()
                                    && (!field.many || r.target_encoding.is_array())
                            }
                            _ => false,
                        }
                });
                let ecs_geographic = (matches!(rule, Rule::ObjectGeographic(r) if path == r.target_path)
                    || matches!(rule, Rule::SingletonGeographic(r) if path == r.target_path))
                    && reference
                        .fields
                        .get(path)
                        .is_some_and(|field| field.kind == "geo_point");
                let ecs_temporal = matches!(
                    rule,
                    Rule::PairedTimestampMillis(_)
                        | Rule::DurationMillisToNanos(_)
                        | Rule::TimezoneOffsetMinutes(_)
                ) && reference.fields.contains_key(path);
                let owner_declares_ecs_field = owner.is_some_and(|owner| {
                    owner
                        .ecs_fields
                        .values()
                        .flatten()
                        .any(|field| field == path)
                });
                let ecs_object_timestamp = matches!(rule, Rule::ObjectPairedTimestampMillis(_))
                    && owner_declares_ecs_field
                    && reference.fields.get(path).is_some_and(|field| {
                        field.kind == "date" && !field.many && field.values.is_empty()
                    });
                let ecs_guarded_integer = matches!(rule, Rule::GuardedSignedInteger(_))
                    && owner_declares_ecs_field
                    && reference.fields.get(path).is_some_and(|field| {
                        field.kind == "long" && !field.many && field.values.is_empty()
                    });
                let ecs_raw_uid_pair = if let Rule::SingletonUidPair(pair) = rule
                    && let Some(carrier) = pair.raw_carrier()
                {
                    let declared_identity = owner.is_some_and(|object| {
                        object
                            .ecs_fields
                            .values()
                            .flatten()
                            .any(|field| field == &pair.target_path)
                    });
                    let exact_identity =
                        reference
                            .fields
                            .get(&pair.target_path)
                            .is_some_and(|field| {
                                field.kind == "keyword" && !field.many && field.values.is_empty()
                            });
                    let scalar_carrier = reference
                        .fields
                        .get(carrier)
                        .is_some_and(|field| field.kind == "object" && !field.many);
                    declared_identity
                        && exact_identity
                        && scalar_carrier
                        && (path == pair.target_path || path == pair.target_numeric_path)
                } else {
                    false
                };
                if !matches!(rule, Rule::RawDataFingerprint(_) | Rule::ReportedHassh(_))
                    && !ecs_raw_uid_pair
                    && !ecs_guarded_integer
                    && !ecs_text
                    && !ecs_enum
                    && !ecs_integer_enum
                    && !ecs_dns_response
                    && !ecs_temporal
                    && !ecs_object_timestamp
                    && !ecs_geographic
                    && !rule
                        .target_object_at(path)
                        .and_then(|id| objects.get(id))
                        .is_some_and(|owner| {
                            owner
                                .fields
                                .iter()
                                .any(|f| f.path == path && f.kind == kind && !f.deprecated)
                        })
                {
                    return Err(invalid(
                        "target owner lacks a current field of the required type",
                    ));
                }
            }
            object_enumerations.push(match rule {
                Rule::ObjectPairedEnumeration(r) => Some(object_enumeration::Prepared::compile(
                    r,
                    source,
                    &spec.source.class,
                    owner.ok_or_else(|| invalid("missing object enum owner"))?,
                    reference,
                )?),
                _ => None,
            });
            enumerations.push(match rule {
                Rule::IdentityBoolean(_)
                | Rule::IdentityString(_)
                | Rule::LowercaseString(_)
                | Rule::SingletonString(_)
                | Rule::SingletonUidPair(_)
                | Rule::ObjectUidPair(_)
                | Rule::ObjectPairedEnumeration(_)
                | Rule::ObjectString(_)
                | Rule::ObjectText(_)
                | Rule::ObjectPairedTimestampMillis(_)
                | Rule::ObjectPreservedTimestampPair(_)
                | Rule::ObjectBoolean(_)
                | Rule::ObjectSignedIntegerOrDecimal(_)
                | Rule::IdentityByteCount(_)
                | Rule::IdentityNonnegativeInteger(_)
                | Rule::GuardedSignedInteger(_)
                | Rule::SignedIntegerOrDecimal(_)
                | Rule::SingletonNonnegativeInteger(_)
                | Rule::ObjectNonnegativeInteger(_)
                | Rule::ObjectGeographic(_)
                | Rule::SingletonGeographic(_)
                | Rule::ObjectToJsonText(_)
                | Rule::PairedTimestampMillis(_)
                | Rule::DurationMillisToNanos(_)
                | Rule::TimezoneOffsetMinutes(_)
                | Rule::RawDataFingerprint(_)
                | Rule::ReportedHassh(_) => None,
                Rule::DnsResponseCode(r) => {
                    let dns_class = matches!(
                        (
                            self.release,
                            spec.source.class.as_str(),
                            spec.source.class_uid
                        ),
                        (_, "dns_activity", 4003)
                            | (OcsfRelease::V1_10_0, "dns_zone_transfer_activity", 4015)
                    );
                    if !dns_class {
                        return Err(invalid("DNS response rule requires a pinned DNS class"));
                    }
                    Some(enumeration::Prepared::compile_pair(
                        attributes,
                        &r.source_field,
                        &r.source_label_field,
                        r.codes().collect(),
                        true,
                    )?)
                }
                Rule::PairedIntegerEnumeration(r) => Some(enumeration::Prepared::compile_pair(
                    attributes,
                    &r.source_field,
                    &r.source_label_field,
                    r.source_codes.iter().copied().collect(),
                    r.require_other_label,
                )?),
                Rule::PairedEnumeration(r) => Some(enumeration::Prepared::compile(
                    r,
                    attributes,
                    owner.ok_or_else(|| invalid("missing enum target owner"))?,
                    reference,
                )?),
            });
        }
        let selections: Vec<_> = spec.routes.iter().map(|r| r.target.clone()).collect();
        if self
            .selection
            .as_ref()
            .is_none_or(|p| !p.can_fit(selections.len()))
        {
            // Drop the old compiler/caches before evaluating another object inventory.
            self.selection = None;
            self.composition = crate::packages::verify(root)?.map(Arc::new);
            crate::packages::check_sources(root, self.composition.as_deref())?;
            let mut check = |_| {
                crate::packages::check_sources(root, self.composition.as_deref())?;
                check_epoch(root, before)
            };
            self.selection = Some(SelectionPreparation::new(
                fresh,
                &mut check,
                None,
                self.composition.as_ref(),
            )?);
        }
        let mut check = |_| {
            crate::packages::check_sources(root, self.composition.as_deref())?;
            check_epoch(root, before)
        };
        let plans = self
            .selection
            .as_mut()
            .ok_or_else(|| invalid("missing target preparation"))?
            .compile(&selections, &mut check, None)?;
        let prepared_cloud_origin = spec
            .cloud_origin
            .as_ref()
            .map(|_| cloud_origin::Prepared::compile(source, &spec.source.class, &plans))
            .transpose()?;
        let prepared_peer_records = spec
            .peer_records
            .as_ref()
            .map(|group| {
                let fields = group.fields.iter().map(String::as_str).collect::<Vec<_>>();
                plans
                    .iter()
                    .map(|plan| {
                        peer_records::Prepared::compile(source, &spec.source.class, &fields, plan)?
                            .with_reported_details(group.reported_details, source, plan)
                    })
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?;
        let prepared_fresh_records = spec
            .fresh_records
            .as_ref()
            .map(|g| fresh_records::Prepared::compile(g, source, &spec.source.class, &plans))
            .transpose()?;
        let prepared_connection_records = spec
            .connection_records
            .as_ref()
            .map(|g| {
                connection_groups::Prepared::compile(
                    g,
                    source,
                    &spec.source.class,
                    &spec.routes,
                    &plans,
                )
            })
            .transpose()?;
        let fresh_paths = spec
            .fresh_records
            .as_ref()
            .map(|g| g.paths())
            .transpose()?
            .unwrap_or_default();
        let value_writers = spec
            .rules
            .iter()
            .flat_map(|r| r.written_paths().map(str::to_owned))
            .chain(
                spec.record_groups
                    .iter()
                    .flat_map(|g| g.owned_paths().into_iter().map(str::to_owned)),
            )
            .chain(
                spec.reference_value_groups
                    .iter()
                    .flat_map(|g| g.owned_paths()),
            )
            .chain(
                spec.anchored_record_groups
                    .iter()
                    .flat_map(|g| g.owned_paths()),
            )
            .chain(
                spec.source_owned_groups
                    .iter()
                    .flat_map(|g| g.owned_paths()),
            )
            .chain(fresh_paths.1.iter().cloned())
            .chain(
                spec.connection_records
                    .as_ref()
                    .map(|g| g.owned_paths())
                    .transpose()?
                    .unwrap_or_default(),
            )
            .chain(spec.peer_records.iter().flat_map(|g| g.owned_paths()))
            .chain(
                spec.cloud_origin
                    .iter()
                    .map(|_| cloud_origin::ROOT.to_owned()),
            )
            .collect::<Vec<_>>();
        let prepared_source_owned_groups = spec
            .source_owned_groups
            .iter()
            .map(|group| {
                source_owned_groups::Prepared::compile(
                    group,
                    source,
                    &spec.source.class,
                    &plans,
                    &value_writers,
                    Some(self.release),
                    Some(self.catalogue),
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        let prepared_anchored_groups = spec
            .anchored_record_groups
            .iter()
            .map(|g| {
                anchored_records::Prepared::compile(
                    g,
                    source,
                    &spec.source.class,
                    &plans,
                    &value_writers,
                    fresh,
                    reference,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        let prepared_value_groups = spec
            .reference_value_groups
            .iter()
            .map(|group| {
                reference_value_groups::Prepared::compile(
                    group,
                    source,
                    &spec.source.class,
                    &plans,
                    &value_writers,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut object_plans = Vec::new();
        let mut context_identities = Vec::new();
        for (plan, route) in plans.iter().zip(&spec.routes) {
            let mut identities = Vec::new();
            for identity in &route.source_identities {
                identities.push(context_identity::Plan::compile(
                    identity,
                    source,
                    &spec.source.class,
                    reference,
                    plan,
                    &spec.rules,
                    (
                        &spec.record_groups,
                        &spec.source_owned_groups,
                        spec.connection_records.as_ref(),
                        &fresh_paths,
                    ),
                )?);
            }
            context_identities.push(identities);
            let mut object_rules = Vec::new();
            for guard in &route.context {
                let path = guard.path();
                // Known ECS types retain their authority; native text must be
                // proven scalar and unconditional by the selected catalogue plan.
                let declared_text = match reference.field_type(path) {
                    Some("keyword") => true,
                    Some(_) => false,
                    None => plan.singleton_scalar(path, true),
                };
                if !declared_text || !plan.replacement_is_current_base_field(path) {
                    return Err(invalid(format!(
                        "context predicate requires a current unconditionally covered ECS keyword or native scalar text field: {path}"
                    )));
                }
                if let ContextGuard::TextEquals { value, .. } = guard {
                    let bytes = serde_json::to_vec(value)?;
                    let document = RawDocument::parse(&bytes)?;
                    // The guard reads supplied context. Validate its common constraints here
                    // and check the active conditional branches on the complete candidate.
                    if !plan.admits_unconditional_projection_scalar(path, document.root()) {
                        return Err(invalid(format!(
                            "binding {:?} route {:?} must admit {path}={value:?}",
                            spec.id, route.source_activities
                        )));
                    }
                }
            }
            if let Some(action) = &route.context_action {
                let bytes = serde_json::to_vec(action)?;
                let document = RawDocument::parse(&bytes)?;
                if !plan.replacement_is_current_base_field("event.action")
                    || !plan.admits_projection_scalar("event.action", document.root())
                {
                    return Err(invalid(
                        "state route must admit its declared context action",
                    ));
                }
            }
            for rule in &spec.rules {
                if let Rule::GuardedSignedInteger(r) = rule
                    && !guarded_integer::check_route(
                        r,
                        route,
                        plan,
                        &spec.rules,
                        &spec.record_groups,
                        reference,
                    )?
                {
                    object_rules.push(None);
                    continue;
                }
                if matches!(
                    rule,
                    Rule::PairedTimestampMillis(_) | Rule::DurationMillisToNanos(_)
                ) && !plan.temporal_scalar(
                    rule.target_path(),
                    matches!(rule, Rule::PairedTimestampMillis(_)),
                ) {
                    return Err(invalid(
                        "temporal targets require unconditional scalar text date or integer paths",
                    ));
                }
                if let Rule::IdentityString(r) | Rule::LowercaseString(r) = rule {
                    let covered = if r.source_array {
                        plan.singleton_text_array(&r.target_path)
                    } else {
                        plan.singleton_scalar(&r.target_path, true)
                    };
                    if !covered {
                        return Err(invalid(
                            "string targets require scalar owners and declared leaf cardinality on every route",
                        ));
                    }
                }
                if let Rule::IdentityNonnegativeInteger(r) = rule
                    && (!r.enum_codes.is_empty() || port_scalars.contains(&r.source_field))
                {
                    let covered = if r.source_array {
                        plan.singleton_integer_array(&r.target_path)
                    } else {
                        plan.singleton_scalar(&r.target_path, false)
                    };
                    if !covered {
                        return Err(invalid(
                            "reported code targets require scalar owners and declared leaf cardinality",
                        ));
                    }
                }
                if let Rule::SignedIntegerOrDecimal(r) = rule {
                    let owner = r.target_path.rsplit_once('.').map(|(owner, _)| owner);
                    let decimal_owner = r
                        .target_decimal_path
                        .rsplit_once('.')
                        .map(|(owner, _)| owner);
                    if owner.is_none()
                        || owner != decimal_owner
                        || !plan.singleton_scalar(&r.target_path, false)
                        || !plan.singleton_scalar(&r.target_decimal_path, true)
                    {
                        return Err(invalid(
                            "integer fallback requires scalar typed leaves within the same unconditional owner",
                        ));
                    }
                }
                if let Rule::RawDataFingerprint(r) = rule {
                    fingerprint::check_target(r, plan)?;
                }
                if let Rule::ReportedHassh(r) = rule {
                    fingerprint::check_target(&r.fingerprint, plan)?;
                    if !plan.singleton_scalar(&r.target_path, true) {
                        return Err(invalid(
                            "HASSH offered algorithms require a scalar native leaf",
                        ));
                    }
                }
                if let Rule::TimezoneOffsetMinutes(r) = rule {
                    timezone::check_target(&r.target_path, plan)?;
                }
                if let Rule::SingletonUidPair(r) = rule {
                    uid_pair::check_target(r, plan)?;
                }
                if let Rule::SingletonString(r) = rule {
                    singleton_string::check_target(r, plan, &spec.rules)?;
                }
                if let Rule::SingletonGeographic(r) = rule {
                    singleton_geographic::check_target(r, plan)?;
                }
                if let Rule::SingletonNonnegativeInteger(r) = rule {
                    singleton_integer::check_target(r, plan)?;
                }
                let object_rule = if let Rule::ObjectPairedEnumeration(r) = rule
                    && r.reference_route.is_some()
                {
                    Some(reference_text::ObjectPlan::References(Box::new(
                        reference_text::Prepared::compile_enumeration(
                            r,
                            source,
                            &spec.source.class,
                            plan,
                            &spec.rules,
                        )?,
                    )))
                } else if let Rule::ObjectNonnegativeInteger(r) = rule
                    && r.reference_route.is_some()
                {
                    Some(reference_text::ObjectPlan::References(Box::new(
                        reference_text::Prepared::compile_nonnegative_integer(
                            r,
                            source,
                            &spec.source.class,
                            plan,
                            &spec.rules,
                        )?,
                    )))
                } else if let Rule::ObjectSignedIntegerOrDecimal(r) = rule {
                    Some(reference_text::ObjectPlan::References(Box::new(
                        reference_text::Prepared::compile_integer(
                            r,
                            source,
                            &spec.source.class,
                            plan,
                            &spec.rules,
                        )?,
                    )))
                } else if let Rule::ObjectPreservedTimestampPair(r) = rule
                    && r.reference_route.is_some()
                {
                    Some(reference_text::ObjectPlan::References(Box::new(
                        reference_text::Prepared::compile_preserved_timestamp(
                            r,
                            source,
                            &spec.source.class,
                            plan,
                            &spec.rules,
                        )?,
                    )))
                } else if let Rule::ObjectBoolean(r) = rule {
                    Some(reference_text::ObjectPlan::References(Box::new(
                        reference_text::Prepared::compile_boolean(
                            r,
                            source,
                            &spec.source.class,
                            plan,
                            &spec.rules,
                        )?,
                    )))
                } else if let Rule::ObjectPairedTimestampMillis(r) = rule
                    && r.reference_route.is_some()
                {
                    Some(reference_text::ObjectPlan::References(Box::new(
                        reference_text::Prepared::compile_timestamp(
                            r,
                            source,
                            &spec.source.class,
                            plan,
                            &spec.rules,
                        )?,
                    )))
                } else if let Rule::ObjectText(r) = rule
                    && r.reference_route.is_some()
                {
                    Some(reference_text::ObjectPlan::References(Box::new(
                        reference_text::Prepared::compile(
                            r,
                            source,
                            &spec.source.class,
                            plan,
                            &spec.rules,
                        )?,
                    )))
                } else {
                    (match rule {
                        Rule::ObjectPairedEnumeration(r) => {
                            Some(object_enumeration::compile_association(
                                r,
                                source,
                                &spec.source.class,
                                plan,
                                &spec.rules,
                            )?)
                        }
                        Rule::ObjectUidPair(r) => Some(object_uid_pair::compile(
                            r,
                            source,
                            &spec.source.class,
                            plan,
                            &spec.rules,
                        )?),
                        Rule::ObjectNonnegativeInteger(r) => Some(object_integer::compile(
                            r,
                            source,
                            &spec.source.class,
                            plan,
                            &spec.rules,
                        )?),
                        Rule::ObjectGeographic(r) => Some(object_geographic::compile_association(
                            r,
                            source,
                            &spec.source.class,
                            plan,
                            &spec.rules,
                        )?),
                        Rule::ObjectPreservedTimestampPair(r) => {
                            Some(object_timestamp::compile_preserved_association(
                                r,
                                source,
                                &spec.source.class,
                                plan,
                                &spec.rules,
                            )?)
                        }
                        Rule::ObjectPairedTimestampMillis(r) => {
                            Some(object_timestamp::compile_association(
                                r,
                                source,
                                &spec.source.class,
                                plan,
                                &spec.rules,
                            )?)
                        }
                        Rule::ObjectText(r) => Some(object_text::compile(
                            r,
                            source,
                            &spec.source.class,
                            plan,
                            &spec.rules,
                        )?),
                        Rule::ObjectString(r) => Some(object_string::compile(
                            r,
                            source,
                            &spec.source.class,
                            plan,
                            &spec.rules,
                        )?),
                        _ => None,
                    })
                    .map(|plan| reference_text::ObjectPlan::Direct(Box::new(plan)))
                };
                if let Rule::DnsResponseCode(r) = rule {
                    dns_response::check_target(r, plan)?;
                } else if rule.written_paths().any(|path| {
                    // The pair check above proved the explicit raw leaf's type and owner.
                    let validated_raw_uid = matches!(rule, Rule::SingletonUidPair(pair)
                        if pair.raw_carrier().is_some() && path == pair.target_numeric_path);
                    !validated_raw_uid
                        && !plan.replacement_is_current_base_field(path)
                        && !object_rule
                            .as_ref()
                            .is_some_and(|compiled| compiled.admits_scoped_target(path))
                }) {
                    return Err(invalid(
                        "every route must validate the current target unconditionally or through an admitted native owner scope",
                    ));
                }
                if let Rule::ObjectText(rule) = rule
                    && matches!(
                        rule.source_encoding,
                        ObjectTextSourceEncoding::JsonValue { .. }
                    )
                    && !plan.covers_exact_json_value(&rule.target_path)
                    && !object_rule.as_ref().is_some_and(|prepared| {
                        prepared.admits_scoped_json_value(&rule.target_path)
                    })
                {
                    return Err(invalid(
                        "every JSON-value route requires exact-value validation at its native destination",
                    ));
                }
                object_rules.push(object_rule);
                if let Rule::ObjectToJsonText(rule) = rule {
                    let covered = if rule.any_json_value {
                        plan.singleton_scalar(&rule.target_path, true)
                            && plan.covers_exact_json_value(&rule.target_path)
                    } else {
                        plan.covers_exact_json_object(&rule.target_path)
                    };
                    if !covered {
                        return Err(invalid(
                            "every encoded JSON route requires unconditional exact validation",
                        ));
                    }
                }
                if let Rule::PairedEnumeration(rule) = rule {
                    enumeration::check_route_values(rule, plan)?;
                } else if let Rule::PairedIntegerEnumeration(rule) = rule {
                    enumeration::check_integer_route_values(rule, plan)?;
                }
            }
            for group in &spec.record_groups {
                record_groups::Prepared::check_target(group, plan)?;
            }
            object_plans.push(object_rules);
        }
        self.check_sources()?;
        Ok(ConversionPlan {
            identity: ProjectionIdentity {
                id: spec.id,
                rule_sha256: hash(nickel),
                catalogue_sha256: before.sha256.clone(),
                source: spec.source,
            },
            category_uid,
            routes: spec.routes,
            rules: spec.rules,
            record_groups: spec.record_groups,
            reference_value_groups: spec.reference_value_groups,
            anchored_record_groups: spec.anchored_record_groups,
            source_owned_groups: spec.source_owned_groups,
            fresh_records: spec.fresh_records,
            connection_records: spec.connection_records,
            peer_records: spec.peer_records,
            prepared_peer_records,
            prepared_cloud_origin,
            cloud_origin: spec.cloud_origin,
            prepared_connection_records,
            prepared_fresh_records,
            prepared_source_owned_groups,
            prepared_anchored_groups,
            prepared_value_groups,
            prepared_groups,
            enumerations,
            object_enumerations,
            timestamps,
            singletons,
            singleton_strings,
            uid_pairs,
            object_strings,
            object_texts,
            object_timestamps,
            object_timestamp_pairs,
            object_geographics,
            singleton_geographics,
            fingerprints,
            required_scalars,
            port_scalars,
            plans,
            object_plans,
            context_identities,
            activity_routes,
            source_attributes: attributes.keys().cloned().collect(),
            source_descriptions: descriptions,
        })
    }
}
