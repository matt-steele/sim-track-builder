//! Elevation points in the document (T-018): where they sit, their edge heights,
//! resolving them onto the built layout, and their save field.
//!
//! Each point is anchored to an element by a [`Station`], so editing other
//! elements never moves it along the lap. Heights are metres above the export's
//! zero. The edits themselves are in `elevation_edit.rs`.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::document::Document;
use crate::layout::{Layout, Station, station_s};
use crate::surface::{CurveError, ElevationAnchor, ElevationBaseline, Ends};

/// Save field holding the elevation points. The web app keeps it as an unknown field.
pub const ELEVATION_FIELD: &str = "elevationPoints";
/// Prefix of elevation point ids (`h1`, `h2`, ...).
pub(super) const ELEVATION_ID_PREFIX: &str = "h";

/// One elevation point: a place on the lap with a height at each road edge.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElevationPoint {
    /// Unique id within the document.
    pub id: String,
    /// Where it sits: an element and a fraction along it.
    #[serde(flatten)]
    pub at: Station,
    /// Left edge height, metres.
    pub left_m: f64,
    /// Right edge height, metres.
    pub right_m: f64,
    /// Whether the two edges move together (the default, approved choice 1).
    pub linked: bool,
    /// Whether "Fit to terrain" made it and no one has edited it since (T-227). A refit
    /// replaces these and never touches a point you placed or changed.
    #[serde(default, skip_serializing_if = "is_false")]
    pub auto: bool,
    /// How far the land holds this point's road edge height, metres, when it differs from
    /// the track's default hold (T-228). `None` uses the default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold_m: Option<f64>,
    /// How far the land then takes to slope to the natural ground, metres, when it differs
    /// from the track's default falloff (T-228). `None` uses the default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub falloff_m: Option<f64>,
}

/// Whether `flag` is false, so a plain point's save has no `auto` field.
#[allow(clippy::trivially_copy_pass_by_ref)] // serde's skip_serializing_if passes a reference
fn is_false(flag: &bool) -> bool {
    !*flag
}

impl ElevationPoint {
    /// The point's centre height: the mean of its edges, metres.
    #[must_use]
    pub fn height_m(&self) -> f64 {
        f64::midpoint(self.left_m, self.right_m)
    }
}

/// The curve ends for a layout: wrapping on a circuit, held on an open section.
#[must_use]
pub fn ends_for(layout: &Layout) -> Ends {
    // A closed lap repeats every lap length.
    if layout.closed {
        Ends::Periodic {
            period: layout.length_m,
        }
    } else {
        Ends::Clamped
    }
}

/// Plan distance of `at` on `layout` within one lap (a circuit's end is its start),
/// or `None` when its element is not in `ids`.
#[must_use]
pub fn lap_s(at: &Station, ids: &[String], layout: &Layout) -> Option<f64> {
    // Wrap only on a circuit; an open section's end is a real place.
    let s = station_s(at, ids, layout)?;
    Some(if layout.closed {
        s.rem_euclid(layout.length_m)
    } else {
        s
    })
}

/// The points as anchors on `layout`, in lap order. Points whose element is
/// missing are skipped, and a point at exactly the same place as an earlier one
/// is dropped, so the result always makes a valid curve.
#[must_use]
pub fn resolve(points: &[ElevationPoint], ids: &[String], layout: &Layout) -> Vec<ElevationAnchor> {
    // Resolve, sort by distance, then drop repeats of one place.
    let mut anchors: Vec<ElevationAnchor> = points
        .iter()
        .filter_map(|p| {
            lap_s(&p.at, ids, layout).map(|s| ElevationAnchor {
                s,
                left_m: p.left_m,
                right_m: p.right_m,
            })
        })
        .collect();
    anchors.sort_by(|a, b| a.s.total_cmp(&b.s));
    anchors.dedup_by(|later, earlier| later.s.total_cmp(&earlier.s).is_eq());
    anchors
}

/// Takes the elevation points out of a save's extra fields when they read and
/// every point sits on one of `ids`. Otherwise the field stays in the extras
/// untouched, so saving writes it back exactly as it was read.
pub(super) fn take_elevation(
    extras: &mut Map<String, Value>,
    ids: &[String],
) -> Vec<ElevationPoint> {
    // Read the field; any problem leaves it as an extra.
    let Some(value) = extras.get(ELEVATION_FIELD) else {
        return Vec::new();
    };
    let Ok(points) = serde_json::from_value::<Vec<ElevationPoint>>(value.clone()) else {
        return Vec::new();
    };
    let fits = points.iter().all(|p| {
        ids.contains(&p.at.element)
            && (0.0..=1.0).contains(&p.at.fraction)
            && p.left_m.is_finite()
            && p.right_m.is_finite()
    });
    if !fits {
        return Vec::new();
    }
    extras.remove(ELEVATION_FIELD);
    points
}

impl Document {
    /// The elevation points, in the order they were added.
    #[must_use]
    pub fn elevation_points(&self) -> &[ElevationPoint] {
        &self.elevation
    }

    /// The elevation baseline on `layout` (this document's built layout).
    ///
    /// # Errors
    /// [`CurveError`] only for a layout too degenerate to hold distinct points.
    pub fn elevation_baseline(&self, layout: &Layout) -> Result<ElevationBaseline, CurveError> {
        // Resolve the stations, then fit the edge curves.
        ElevationBaseline::new(
            &resolve(&self.elevation, &self.ids, layout),
            ends_for(layout),
        )
    }

    /// Writes the elevation points into a save, when there are any.
    pub(super) fn write_elevation(&self, save: &mut Map<String, Value>) {
        // Leave the field out entirely when the road is level, as the web app would.
        if !self.elevation.is_empty() {
            save.insert(ELEVATION_FIELD.to_owned(), json!(self.elevation));
        }
    }
}

#[cfg(test)]
mod tests;
