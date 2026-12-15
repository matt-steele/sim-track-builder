//! Rearranging elements as the UI sees it (U-06): duplicate one, move one up or down
//! the list, and split a straight where a marker on the map says. The marker is two
//! map points across the road at the chosen share of the straight, and a point on the
//! map converts back to that share, so the marker can be dragged along the straight.

use stb_core::layout::{Layout, MIN_STRAIGHT_LENGTH_M, offset_point};

use super::line::{to_map, to_plan};
use super::{Session, describe_error};

/// The plan distance along the layout of `fraction` along element `index`, if there is
/// such an element.
fn distance_of(layout: &Layout, index: usize, fraction: f64) -> Option<f64> {
    let start = *layout.element_starts.get(index)?;
    Some(start + fraction.clamp(0.0, 1.0) * layout.element_length_m(index))
}

impl Session {
    /// The shortest either half of a split straight may be, metres.
    #[must_use]
    pub fn min_split_length_m() -> f64 {
        MIN_STRAIGHT_LENGTH_M
    }

    /// Duplicates element `index` after itself and selects the copy.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn duplicate_element(&mut self, index: usize) -> Result<(), String> {
        let now = self.now();
        self.editor
            .duplicate_element(index, now)
            .map_err(describe_error)
    }

    /// Moves element `from` to index `to` and selects it there.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn move_element(&mut self, from: usize, to: usize) -> Result<(), String> {
        let now = self.now();
        self.editor
            .move_element(from, to, now)
            .map_err(describe_error)
    }

    /// Splits straight `index` at `fraction` along it (0 to 1).
    ///
    /// # Errors
    /// The reason, as text for the UI (not a straight, or a half under 1 m).
    pub fn split_element(&mut self, index: usize, fraction: f64) -> Result<(), String> {
        let now = self.now();
        self.editor
            .split_element(index, fraction, now)
            .map_err(describe_error)
    }

    /// How far along element `index` (0 to 1) the road point nearest map position `at`
    /// lies. Only the element itself is searched, so a parallel stretch is never picked
    /// and a point past either end gives that end. `None` when there is no such element.
    #[must_use]
    pub fn split_fraction_at(&self, index: usize, at: [f64; 2]) -> Option<f64> {
        let layout = self.editor.layout();
        let start = *layout.element_starts.get(index)?;
        let length = layout.element_length_m(index);
        if length <= 0.0 {
            return None;
        }
        // Step 1: the nearest place along the element itself.
        let (x, y) = to_plan(at);
        let (s, _) = layout.position_of(x, y, Some((start, start + length)));
        // Step 2: its share of the element, held to the element's ends.
        Some(((s - start) / length).clamp(0.0, 1.0))
    }

    /// The marker for a split of element `index` at `fraction`: the map points of the
    /// road's two edges at that place, left then right. `None` when there is no such element.
    #[must_use]
    pub fn split_marker(&self, index: usize, fraction: f64) -> Option<([f32; 2], [f32; 2])> {
        let layout = self.editor.layout();
        let sample = layout.track_at(distance_of(layout, index, fraction)?);
        let (lx, ly) = offset_point(&sample.pose, sample.half_width);
        let (rx, ry) = offset_point(&sample.pose, -sample.half_width);
        Some((to_map(lx, ly), to_map(rx, ry)))
    }
}

#[cfg(test)]
mod tests;
