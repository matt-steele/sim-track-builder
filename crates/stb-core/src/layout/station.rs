//! A place on a layout that follows its element through edits: an element id and a
//! fraction along that element. Edits to other elements never move it. Shared by the
//! pit lane's merges (T-039) and the road profile and elevation points.

use serde::{Deserialize, Serialize};

use super::build::Layout;

/// A place along one element of a layout.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Station {
    /// Id of the element it sits on.
    pub element: String,
    /// How far along that element, 0 (its start) to 1 (its end).
    pub fraction: f64,
}

impl Station {
    /// A station on element `element`, `fraction` along it.
    #[must_use]
    pub fn new(element: &str, fraction: f64) -> Self {
        Self {
            element: element.to_owned(),
            fraction,
        }
    }
}

/// The centreline distance of `station` on `layout`, metres, or `None` when its
/// element is not in `ids` (the layout's element ids, in order).
#[must_use]
pub fn station_s(station: &Station, ids: &[String], layout: &Layout) -> Option<f64> {
    let index = ids.iter().position(|id| *id == station.element)?;
    let start = *layout.element_starts.get(index)?;
    Some(start + station.fraction * layout.element_length_m(index))
}

/// The station at centreline distance `s` on `layout`: the element it falls in and the
/// fraction along it. `None` when `ids` does not match the layout's elements.
#[must_use]
pub fn station_at(s: f64, ids: &[String], layout: &Layout) -> Option<Station> {
    if ids.len() != layout.element_starts.len() || ids.is_empty() {
        return None;
    }
    let s = s.clamp(0.0, layout.length_m);
    // The last element whose start is at or before s.
    let index = layout
        .element_starts
        .partition_point(|start| *start <= s)
        .saturating_sub(1);
    let length = layout.element_length_m(index);
    let fraction = if length > 0.0 {
        ((s - layout.element_starts[index]) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    Some(Station::new(&ids[index], fraction))
}

#[cfg(test)]
mod tests;
