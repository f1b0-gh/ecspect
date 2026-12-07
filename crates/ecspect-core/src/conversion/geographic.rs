//! Exact coordinate facts from a pinned OCSF object occurrence.
//! This does not choose a target owner or certify complete source conformance.
use super::{SourceObjectOccurrence, SourceObjectSelector, invalid};
use crate::{
    Error,
    raw_document::{RawDocument, RawNode},
    validation::geo::Geo,
};
use std::fmt;

/// The published 1.10 location profile adds this scalar object and promotes it
/// to an alternative location anchor. It has no reviewed native projection.
pub(super) fn unprojected_physical_site(
    release: super::OcsfRelease,
    attributes: &serde_json::Map<String, serde_json::Value>,
) -> Result<Option<&'static str>, Error> {
    match (release, attributes.get("physical_site")) {
        (super::OcsfRelease::V1_9_0, None) => Ok(None),
        (super::OcsfRelease::V1_10_0, Some(field))
            if field["type"] == "object_t"
                && field["object_type"] == "physical_site"
                && matches!(
                    field.get("is_array"),
                    None | Some(serde_json::Value::Bool(false))
                )
                && field["profiles"] == serde_json::json!(["physical_site"]) =>
        {
            Ok(Some("physical_site"))
        }
        _ => Err(invalid(
            "OCSF physical site differs from the selected location vocabulary",
        )),
    }
}

/// Whole-location projections cannot represent this source object, including an empty one.
pub(super) fn require_projectable_location(source: RawNode<'_>) -> Result<(), super::Refusal> {
    if source.get("physical_site").is_some() {
        return Err(super::Refusal::Representation);
    }
    Ok(())
}

/// Original number nodes, with longitude first for a complete OCSF point.
/// A missing axis is never inferred from another occurrence or replaced by zero.
pub enum Coordinates<'a> {
    Absent,
    Latitude(RawNode<'a>),
    Longitude(RawNode<'a>),
    Point {
        longitude: RawNode<'a>,
        latitude: RawNode<'a>,
    },
}
/// One source object and its coordinate facts; unrelated source fields survive.
pub struct GeographicOccurrence<'a> {
    pub source: SourceObjectOccurrence<'a>,
    pub coordinates: Coordinates<'a>,
}
/// Complete successful selection. Any invalid occurrence refuses the whole read.
pub struct GeographicSelection<'a> {
    pub occurrences: Vec<GeographicOccurrence<'a>>,
    pub absent: Vec<String>,
    pub empty_collections: Vec<String>,
}
#[derive(Debug, PartialEq, Eq)]
pub enum CoordinateRefusal {
    Type,
    Range,
    Conflict,
}
#[derive(Debug)]
pub enum GeographicError {
    Traversal(Error),
    Coordinate {
        pointer: String,
        field: &'static str,
        reason: CoordinateRefusal,
    },
}
impl fmt::Display for GeographicError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Traversal(error) => write!(f, "geographic source traversal: {error}"),
            Self::Coordinate {
                pointer,
                field,
                reason,
            } => write!(f, "geographic source {pointer}/{field}: {reason:?}"),
        }
    }
}
impl std::error::Error for GeographicError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Traversal(error) => Some(error),
            _ => None,
        }
    }
}
pub struct GeographicSourcePlan {
    selector: SourceObjectSelector,
    bounds: Geo,
}
impl GeographicSourcePlan {
    /// Bind coordinate interpretation to a source selector compiled against OCSF.
    ///
    /// # Errors
    /// Refuses owners other than the two reviewed OCSF geographic objects, or
    /// failure to prepare exact geographic limits. No target role is inferred.
    pub fn new(selector: SourceObjectSelector) -> Result<Self, Error> {
        if !matches!(
            selector.object_type(),
            "location" | "unmanned_system_operating_area"
        ) {
            return Err(invalid(
                "geographic source requires a reviewed OCSF location owner",
            ));
        }
        Ok(Self {
            selector,
            bounds: Geo::new()?,
        })
    }
    /// Read complete or partial coordinates without changing the input.
    ///
    /// Both legacy and modern forms must agree exactly when present. Modern
    /// fields supply the retained number token in that case. The source object
    /// still exposes every original token. Legacy arrays require exactly two
    /// numbers, even though native geo_point validation also admits other forms.
    /// This is coordinate validation, not activity routing or complete OCSF
    /// validation (including the location object's other required information).
    ///
    /// # Errors
    /// Preserves traversal refusals, and refuses null, wrong types, out-of-range
    /// axes or inconsistent redundant coordinates. Diagnostics contain source
    /// locations and field names, never their observed coordinate values.
    pub fn select<'a>(
        &self,
        raw: &'a RawDocument<'_>,
    ) -> Result<GeographicSelection<'a>, GeographicError> {
        let selected = self
            .selector
            .select(raw)
            .map_err(GeographicError::Traversal)?;
        Ok(GeographicSelection {
            occurrences: selected
                .occurrences
                .into_iter()
                .map(|source| {
                    let coordinates = self.read(source.value).map_err(|(field, reason)| {
                        GeographicError::Coordinate {
                            pointer: source.pointer.clone(),
                            field,
                            reason,
                        }
                    })?;
                    Ok(GeographicOccurrence {
                        source,
                        coordinates,
                    })
                })
                .collect::<Result<_, GeographicError>>()?,
            absent: selected.absent,
            empty_collections: selected.empty_collections,
        })
    }

    pub(super) fn read<'a>(
        &self,
        object: RawNode<'a>,
    ) -> Result<Coordinates<'a>, (&'static str, CoordinateRefusal)> {
        read_coordinates(&self.bounds, object)
    }
}

fn axis<'a>(
    bounds: &Geo,
    node: RawNode<'a>,
    latitude: bool,
) -> Result<RawNode<'a>, CoordinateRefusal> {
    if node.number().is_none() {
        return Err(CoordinateRefusal::Type);
    }
    if !(if latitude {
        bounds.latitude(node)
    } else {
        bounds.longitude(node)
    }) {
        return Err(CoordinateRefusal::Range);
    }
    Ok(node)
}

pub(super) fn read_coordinates<'a>(
    bounds: &Geo,
    object: RawNode<'a>,
) -> Result<Coordinates<'a>, (&'static str, CoordinateRefusal)> {
    let legacy = object
        .get("coordinates")
        .map(|node| {
            let mut items = node
                .items()
                .filter(|items| items.len() == 2)
                .ok_or(("coordinates", CoordinateRefusal::Type))?;
            let longitude = items
                .next()
                .ok_or(("coordinates", CoordinateRefusal::Type))?;
            let latitude = items
                .next()
                .ok_or(("coordinates", CoordinateRefusal::Type))?;
            Ok((
                axis(bounds, longitude, false).map_err(|e| ("coordinates", e))?,
                axis(bounds, latitude, true).map_err(|e| ("coordinates", e))?,
            ))
        })
        .transpose()?;
    let latitude = object
        .get("lat")
        .map(|v| axis(bounds, v, true))
        .transpose()
        .map_err(|e| ("lat", e))?;
    let longitude = object
        .get("long")
        .map(|v| axis(bounds, v, false))
        .transpose()
        .map_err(|e| ("long", e))?;
    if let Some((old_longitude, old_latitude)) = legacy {
        for (modern, old, field) in [
            (latitude, old_latitude, "lat"),
            (longitude, old_longitude, "long"),
        ] {
            if modern.is_some_and(|node| node.number() != old.number()) {
                return Err((field, CoordinateRefusal::Conflict));
            }
        }
    }
    let longitude = longitude.or_else(|| legacy.map(|pair| pair.0));
    let latitude = latitude.or_else(|| legacy.map(|pair| pair.1));
    Ok(match (longitude, latitude) {
        (Some(longitude), Some(latitude)) => Coordinates::Point {
            longitude,
            latitude,
        },
        (Some(longitude), None) => Coordinates::Longitude(longitude),
        (None, Some(latitude)) => Coordinates::Latitude(latitude),
        (None, None) => Coordinates::Absent,
    })
}

#[cfg(test)]
#[path = "geographic_tests.rs"]
mod tests;
