//! Preserve exact numeric point tokens inside a source-owned directory record.
use super::*;
use crate::{
    conversion::{geographic::read_coordinates, object_geographic},
    validation::{LinkedRecordValue, geo::Geo},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Rule {
    pub point: String,
    pub latitude: String,
    pub longitude: String,
}

pub(super) struct Prepared {
    rule: Rule,
    bounds: Geo,
}

impl Prepared {
    pub(super) fn compile(
        rule: Rule,
        release: crate::conversion::OcsfRelease,
        owner: (&str, &str),
        attrs: &Map<String, Value>,
        native: &ValidationPlan,
        writers: (&mut BTreeSet<String>, &mut BTreeSet<String>),
    ) -> Result<Self, Error> {
        if owner.0 != "location" {
            return Err(invalid("owned geography requires the OCSF location object"));
        }
        let (sources, targets) = writers;
        object_geographic::check_coordinate_members(attrs)?;
        for name in ["coordinates", "lat", "long"] {
            if !sources.insert(name.into()) {
                return Err(invalid("duplicate owned geographic source writer"));
            }
        }
        if let Some(field) =
            crate::conversion::geographic::unprojected_physical_site(release, attrs)?
            && !sources.insert(field.into())
        {
            return Err(invalid(
                "unprojected physical site overlaps a source writer",
            ));
        }
        let scoped = crate::crosswalk::excluded_shared_ocsf_attributes_for_release(release)?;
        for name in attrs.keys() {
            if scoped.contains(&format!("objects.location.attributes.{name}"))
                && !sources.insert(name.clone())
            {
                return Err(invalid("excluded location attribute has a writer"));
            }
        }
        for (path, kind) in [
            (&rule.point, LinkedRecordValue::GeoPoint),
            (&rule.latitude, LinkedRecordValue::Text),
            (&rule.longitude, LinkedRecordValue::Text),
        ] {
            if !super::path(path) || !reserve(targets, path) {
                return Err(invalid("overlapping owned geographic target"));
            }
            check_scalar_parents(native, owner.1, path)?;
            if !native.linked_record_value(owner.1, path, &[], kind) {
                return Err(invalid(
                    "owned geographic target differs from its native domain",
                ));
            }
        }
        Ok(Self {
            rule,
            bounds: Geo::new()?,
        })
    }

    pub(super) fn project(
        &self,
        source: RawNode<'_>,
        prior: Option<RawNode<'_>>,
        (from, to): (&str, &str),
        work: &mut Construction<'_>,
    ) -> Result<(), Refusal> {
        crate::conversion::geographic::require_projectable_location(source)?;
        let coordinates =
            read_coordinates(&self.bounds, source).map_err(|_| Refusal::SourceValue)?;
        let wanted = object_geographic::desired(coordinates);
        let destinations = [&self.rule.point, &self.rule.latitude, &self.rule.longitude];
        for (value, path) in wanted.iter().zip(destinations) {
            if !value.present() {
                continue;
            }
            let prior = prior
                .map(|owner| lookup(owner, path))
                .transpose()?
                .flatten();
            let encoded = match prior {
                Some(node) if value.matches(node) => compact(node)?,
                Some(_) => return Err(Refusal::TargetConflict),
                None => value.encoded()?,
            };
            let destination = format!("{to}/{}", path.replace('.', "/"));
            charge(&mut work.budget, encoded.len() + destination.len() + 64)?;
            work.exact_fields.push((destination, encoded));
        }
        for (index, (name, path)) in ["coordinates", "lat", "long"]
            .into_iter()
            .zip(destinations)
            .enumerate()
        {
            if source.get(name).is_none() {
                continue;
            }
            let path = if wanted[0].present() {
                &self.rule.point
            } else {
                path
            };
            if !wanted[0].present() && !wanted[index].present() {
                return Err(Refusal::SourceValue);
            }
            charge(
                &mut work.budget,
                from.len() + to.len() + path.len() + name.len() + 64,
            )?;
            work.fields.push(RecordPair {
                source: format!("{from}/{name}"),
                target: format!("{to}/{}", path.replace('.', "/")),
            });
        }
        Ok(())
    }
}

pub(super) fn encode_record(
    value: &Value,
    target: &str,
    exact_fields: &[(String, String)],
) -> Result<String, Refusal> {
    let encoded = serde_json::to_string(value).map_err(|_| Refusal::Representation)?;
    if exact_fields.is_empty() {
        return Ok(encoded);
    }
    let record = RawDocument::parse(encoded.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
    let fields = exact_fields
        .iter()
        .map(|(_, text)| RawDocument::parse(text.as_bytes()).map_err(|_| Refusal::OutputLimit))
        .collect::<Result<Vec<_>, _>>()?;
    let paths = exact_fields
        .iter()
        .map(|(pointer, _)| {
            let relative = pointer
                .strip_prefix(target)
                .and_then(|suffix| suffix.strip_prefix('/'))
                .ok_or(Refusal::Representation)?;
            let mut cursor = Some(record.root());
            relative
                .split('/')
                .map(|part| {
                    if cursor.is_some_and(|node| node.kind() == Kind::Array) {
                        let index = part.parse().map_err(|_| Refusal::Representation)?;
                        cursor = cursor.and_then(|node| node.at(index));
                        Ok(Segment::Index(index))
                    } else {
                        cursor = cursor.and_then(|node| node.get(part));
                        Ok(Segment::Key(part))
                    }
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .collect::<Result<Vec<_>, _>>()?;
    let edits = fields
        .iter()
        .zip(&paths)
        .map(|(value, path)| LocatedEdit {
            value: value.root(),
            target: path,
        })
        .collect::<Vec<_>>();
    edit::render_at(record.root(), &edits)
        .map_err(|_| Refusal::Representation)?
        .ok_or(Refusal::OutputLimit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn exact_coordinates_are_inserted_without_float_rounding() -> Result<(), Error> {
        let old = json!({"user":{"directory":{"places":[{"name":"observed"}]}}});
        let exact = "[2.36000000000000000001,4.886e1]";
        let output = encode_record(
            &old,
            "/pool/2",
            &[("/pool/2/user/directory/places/0/point".into(), exact.into())],
        )
        .map_err(|_| invalid("cannot encode exact point"))?;
        assert!(output.contains(exact));
        assert!(output.contains("\"name\":\"observed\""));
        Ok(())
    }

    #[test]
    fn owned_location_refuses_physical_site_before_writing_coordinate_fields() -> Result<(), Error>
    {
        let prepared = Prepared {
            rule: Rule {
                point: "point".into(),
                latitude: "latitude".into(),
                longitude: "longitude".into(),
            },
            bounds: Geo::new()?,
        };
        let empty = RawDocument::parse(b"{}")?;
        let mut work = Construction {
            original: empty.root(),
            exact_fields: Vec::new(),
            advisories: Vec::new(),
            pools: BTreeMap::new(),
            scalars: BTreeMap::new(),
            urls: urls::Pool::new(empty.root()),
            fields: Vec::new(),
            references: Vec::new(),
            budget: BUDGET,
            records: 0,
        };
        let unsupported=RawDocument::parse(br#"{"country":"FR","coordinates":[2,48.000000000000001],"physical_site":{"uid":"building-3"}}"#)?;
        assert!(matches!(
            prepared.project(
                unsupported.root(),
                None,
                ("/user/location", "/target"),
                &mut work
            ),
            Err(Refusal::Representation)
        ));
        assert!(work.exact_fields.is_empty());
        assert!(work.fields.is_empty());
        let supported =
            RawDocument::parse(br#"{"country":"FR","coordinates":[2,48.000000000000001]}"#)?;
        prepared
            .project(
                supported.root(),
                None,
                ("/user/location", "/target"),
                &mut work,
            )
            .map_err(|why| invalid(&format!("{why:?}")))?;
        assert_eq!(work.exact_fields.len(), 1);
        assert!(work.exact_fields[0].1.contains("48.000000000000001"));
        Ok(())
    }
}
