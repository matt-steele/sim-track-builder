//! Applying one cross-section to a whole element with a ramp in and out (T-128,
//! U-12), and the camber a corner wants. One call is one undo step.

use super::document::{Document, EditError};
use super::elevation::lap_s;
use super::profile::{ProfileShape, ProfileSlice};
use super::profile_edit::MIN_SLICE_GAP_M;
use super::state::Editor;
use crate::layout::{ElementSpec, Layout, Station, TurnDirection, station_at, station_s};
use crate::surface::ProfilePreset;

/// Longest ramp offered, metres.
pub const MAX_RAMP_M: f64 = 500.0;

/// The distance of `s` back round a circuit (or clamped on an open section).
fn wrap(s: f64, layout: &Layout) -> f64 {
    // Only a circuit wraps.
    if layout.closed {
        s.rem_euclid(layout.length_m)
    } else {
        s.clamp(0.0, layout.length_m)
    }
}

impl Document {
    /// The camber preset that banks corner `element_id` into the turn (a left
    /// turn falls left), or `None` for a straight or an unknown element.
    #[must_use]
    pub fn camber_preset_for(&self, element_id: &str) -> Option<ProfilePreset> {
        let index = self.ids().iter().position(|id| id == element_id)?;
        match self.track().elements.get(index)? {
            ElementSpec::Corner(c) => Some(match c.direction {
                TurnDirection::Left => ProfilePreset::CamberLeft,
                TurnDirection::Right => ProfilePreset::CamberRight,
            }),
            ElementSpec::Straight(_) => None,
        }
    }

    /// Holds `shape` over all of element `element_id`, easing in from the default
    /// profile over `ramp_m` before it and back out over `ramp_m` after it.
    /// Slices inside that stretch are replaced; a ramp is cut short where the
    /// lap or another slice leaves no room. Returns how many slices it added.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown element or a ramp that is not a number from 0 up.
    pub fn apply_profile_to_element(
        &mut self,
        element_id: &str,
        shape: &ProfileShape,
        ramp_m: f64,
        layout: &Layout,
    ) -> Result<usize, EditError> {
        // Check the ask, then find the element's span.
        if !(0.0..=MAX_RAMP_M).contains(&ramp_m) {
            return Err(EditError::BadField(format!(
                "a ramp must be between 0 and {MAX_RAMP_M} m"
            )));
        }
        let (from, to) = self.element_span(element_id, layout)?;
        // Ramps may not meet each other round the back of a circuit.
        let spare = if layout.closed {
            ((layout.length_m - (to - from)) / 2.0 - MIN_SLICE_GAP_M).max(0.0)
        } else {
            f64::INFINITY
        };
        let ramp = ramp_m.min(spare);
        // Drop the slices in the stretch, then lay the held and ramp slices.
        let (lo, hi) = (from - ramp - MIN_SLICE_GAP_M, to + ramp + MIN_SLICE_GAP_M);
        let mut kept = std::mem::take(&mut self.slices);
        kept.retain(|v| !self.in_stretch(v, lo, hi, layout));
        self.slices = kept;
        let mut added = 0;
        for (s, held) in Self::slice_plan(from, to, ramp, layout) {
            let shape = if held {
                shape.clone()
            } else {
                self.default_profile.clone()
            };
            added += usize::from(self.push_slice(s, shape, layout));
        }
        Ok(added)
    }

    /// The element's start and end distances.
    fn element_span(&self, id: &str, layout: &Layout) -> Result<(f64, f64), EditError> {
        let missing = || EditError::BadField(format!("there is no element {id}"));
        let from = station_s(&Station::new(id, 0.0), self.ids(), layout).ok_or_else(missing)?;
        let to = station_s(&Station::new(id, 1.0), self.ids(), layout).ok_or_else(missing)?;
        Ok((from, to))
    }

    /// Whether `slice` lies in `lo..=hi` (distances may be negative or past the lap on a circuit).
    fn in_stretch(&self, slice: &ProfileSlice, lo: f64, hi: f64, layout: &Layout) -> bool {
        let Some(s) = lap_s(&slice.at, self.ids(), layout) else {
            return false;
        };
        // Try the slice one lap back and forward too, for a stretch crossing the start.
        let lap = if layout.closed { layout.length_m } else { 0.0 };
        [s - lap, s, s + lap].iter().any(|d| (lo..=hi).contains(d))
    }

    /// The `(distance, held)` places to lay: ramp, start, end, ramp (a ramp of 0 is left out).
    fn slice_plan(from: f64, to: f64, ramp: f64, layout: &Layout) -> Vec<(f64, bool)> {
        let mut plan = vec![(from, true)];
        // A very short element is held by one slice in its middle.
        if to - from >= MIN_SLICE_GAP_M {
            plan.push((to, true));
        }
        if ramp >= MIN_SLICE_GAP_M {
            plan.push((from - ramp, false));
            plan.push((to + ramp, false));
        }
        plan.into_iter()
            .map(|(s, held)| (wrap(s, layout), held))
            .collect()
    }

    /// Pushes a slice at distance `s` unless it is off the layout or too near one.
    fn push_slice(&mut self, s: f64, shape: ProfileShape, layout: &Layout) -> bool {
        let Some(at) = station_at(s, self.ids(), layout) else {
            return false;
        };
        let id = self.next_slice_id();
        // Refuse a place the normal checks refuse, without failing the whole edit.
        if self.check_slice_place(&at, layout, None).is_err() {
            return false;
        }
        self.slices.push(ProfileSlice { id, at, shape });
        true
    }
}

impl Editor {
    /// Applies `shape` to element `element_id` with ramps; see
    /// [`Document::apply_profile_to_element`]. One undo step.
    ///
    /// # Errors
    /// See [`Document::apply_profile_to_element`].
    pub fn apply_profile_to_element(
        &mut self,
        element_id: &str,
        shape: &ProfileShape,
        ramp_m: f64,
        now_ms: u64,
    ) -> Result<usize, EditError> {
        self.apply_surface(None, now_ms, |d, layout| {
            d.apply_profile_to_element(element_id, shape, ramp_m, layout)
        })
    }
}

#[cfg(test)]
mod tests;
