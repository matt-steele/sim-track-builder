//! Reversing the driving direction (Matt's direction request): the same road, driven
//! the other way. The elements run in the opposite order, each one mirrored so its
//! shape is unchanged when driven backwards; the layout starts where it used to end,
//! facing back; the start line keeps its place on the start/finish straight; and the
//! racing line edits move with the road (see `reverse_line`). The grid, the pits and
//! the export follow the new direction because they are all built from the layout. A
//! pit lane is turned round with it (see `pit::reversed_pit`).
//!
//! Element ids are kept, so the selection, the start/finish choice and each element's
//! memory of its other kinds follow their elements. Reversing twice gives back the
//! layout it started from, except for a corner that narrows by more than the width
//! slider can widen (see [`reversed_element`]). One reversal is one undo step.

use std::f64::consts::PI;

use super::document::{Document, EditError};
use super::reverse_line::{default_line, reversed_line_edits};
use super::runs::plain_run;
use super::state::{Editor, Placement};
use crate::layout::{
    CornerSpec, ElementSpec, Layout, MAX_WIDTH_CHANGE, Pose, TurnDirection, build_layout,
    clamp_change, exit_width_m, rotate_pose,
};
use crate::pit::reversed_pit;

/// `element` as it looks driven the other way, so the reversed layout keeps the same road.
///
/// - A straight is unchanged.
/// - A corner turns the other way; a radius that tightened toward the exit now tightens
///   toward the entry (the slider's sign flips); it starts at the width it used to end
///   at, and its width change is the inverse ratio. A corner that narrows by more than
///   about 23 % would need to widen by more than the slider's 30 %, so it widens by 30 %.
#[must_use]
pub fn reversed_element(element: &ElementSpec) -> ElementSpec {
    match element {
        ElementSpec::Corner(c) => ElementSpec::Corner(reversed_corner(c)),
        ElementSpec::Straight(_) => element.clone(),
    }
}

/// A corner driven the other way; see [`reversed_element`].
fn reversed_corner(c: &CornerSpec) -> CornerSpec {
    // Exit width w * (1 + k * c) becomes the entry width; the new change c' satisfies
    // 1 + k * c' = 1 / (1 + k * c), which is c' = -c / (1 + k * c).
    let change = clamp_change(c.width_change);
    let width_change = clamp_change(-change / (1.0 + MAX_WIDTH_CHANGE * change));
    CornerSpec {
        width_m: exit_width_m(&ElementSpec::Corner(c.clone())),
        direction: match c.direction {
            TurnDirection::Left => TurnDirection::Right,
            TurnDirection::Right => TurnDirection::Left,
        },
        radius_change: -c.radius_change,
        width_change,
        // Tightness, degrees and the apex type (one or two) read the same both ways.
        ..c.clone()
    }
}

/// The unrotated start pose of the reversed layout: where `layout` ends (on a circuit,
/// where it starts, so the lap's start stays put), facing back the way it came.
fn reversed_start(layout: &Layout, rotation_rad: f64) -> Pose {
    let at = if layout.closed {
        layout.samples[0].pose
    } else {
        layout.samples[layout.samples.len() - 1].pose
    };
    let flipped = Pose {
        heading: at.heading + PI,
        ..at
    };
    // The layout's rotation is applied on top of the start pose when it is built.
    rotate_pose(flipped, -rotation_rad)
}

impl Document {
    /// Reverses the elements and their memories, starts the layout at `start`, and keeps
    /// the start line at the same place on the start/finish straight, which `layout`
    /// (this document's built layout) measures.
    fn reverse_elements(&mut self, start: Pose, layout: &Layout) {
        self.track.elements.reverse();
        for element in &mut self.track.elements {
            *element = reversed_element(element);
        }
        self.ids.reverse();
        for memory in self.kind_memory.values_mut() {
            for spec in memory.values_mut() {
                *spec = reversed_element(spec);
            }
        }
        self.track.start = Some(start);
        // Elevation points and profile slices stay where they were on the road.
        self.reverse_elevation();
        self.reverse_slices();
        // So do off-track areas and kerbs.
        self.reverse_runoff();
        self.reverse_kerbs();
        // And walls, tree bands and sector lines.
        self.reverse_walls();
        self.reverse_edge_trims();
        self.reverse_tree_bands();
        self.reverse_sector_lines();
        self.reverse_timing_line();
        // The line keeps its place: its distance from the straight's other end.
        if let (Some(run), Some(line_m)) = (self.start_run_before_reversal(), self.start_line_m) {
            let length: f64 = run.map(|i| layout.element_length_m(i)).sum();
            self.start_line_m = Some(length - line_m);
        }
    }

    /// Indices of the plain straights round the start/finish straight, which its saved
    /// line distance counts from (see `runs::plain_run`), in the order before reversal,
    /// read after the ids were reversed.
    fn start_run_before_reversal(&self) -> Option<std::ops::RangeInclusive<usize>> {
        let run = plain_run(&self.track.elements, self.start_element()?);
        let last = self.ids.len() - 1;
        Some((last - run.end())..=(last - run.start()))
    }
}

impl Editor {
    /// Reverses the driving direction; one undo step. The road stays where it is.
    ///
    /// # Errors
    /// [`EditError::BadField`] with the reason when the pit lane cannot be turned round
    /// (see [`reversed_pit`]); [`EditError::Layout`] if the reversed layout does not build.
    pub fn reverse_direction(&mut self, now_ms: u64) -> Result<(), EditError> {
        let rotation = self.document().track.rotation_rad.unwrap_or(0.0);
        let mut next = self.document().clone();
        // The pit lane is turned round on the layout as it is now, before the ids reverse.
        next.pit = next
            .pit
            .as_ref()
            .map(|pit| reversed_pit(pit, self.document().ids(), self.layout()))
            .transpose()
            .map_err(|e| EditError::BadField(e.to_string()))?;
        next.reverse_elements(reversed_start(self.layout(), rotation), self.layout());
        // The line edits are moved by matching the old line onto the reversed road.
        let reversed = build_layout(next.track()).map_err(EditError::Layout)?;
        next.line = reversed_line_edits(
            self.racing_line(),
            self.document().line_edits(),
            &default_line(&reversed),
            &reversed,
        );
        self.apply_placed(Placement::AsEdited, None, now_ms, move |doc| {
            *doc = next;
            Ok(None)
        })
    }
}

#[cfg(test)]
mod pit_tests;
#[cfg(test)]
mod tests;
