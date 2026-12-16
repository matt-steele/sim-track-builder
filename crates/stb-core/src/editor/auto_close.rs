//! Auto-close in the editor (T-014, TRK-12): one action that turns any open layout
//! into a circuit by appending a corner, a straight and a corner at the open end
//! (see [`closing_elements`]), then closing it. The user's elements are not changed
//! and the new ones are ordinary elements with their own ids, so they can be edited,
//! removed or undone like any other. The whole action is one undo step.
//!
//! Export needs a straight stretch for the start grid and pit boxes. When the closed
//! track would have none, the closing elements start with a straight long enough for
//! the smallest grid, so an auto-closed track always exports.

use super::document::EditError;
use super::state::{Editor, Placement};
use crate::grid::GridShape;
use crate::layout::{
    ElementSpec, Layout, TrackSpec, TurnDirection, build_layout, closing_elements,
};
use crate::scene::{SMALLEST_MARKERS, marker_extent, straightest_start};

/// Extra straight beyond what the smallest grid needs, metres, so the corners' easing
/// at either end of a lead straight never bends the grid's stretch.
const GRID_LEAD_MARGIN_M: f64 = 20.0;

/// Why a layout could not be auto-closed.
pub const AUTO_CLOSE_REFUSAL: &str = "no corner, straight and corner join this track's ends; shorten the track or turn its last element and try again";

impl Editor {
    /// True when the layout is open, so auto-close has something to do, and is not a
    /// point-to-point track, whose ends stay apart on purpose (T-071).
    #[must_use]
    pub fn can_auto_close(&self) -> bool {
        !self.layout().closed && !self.document().is_point_to_point()
    }

    /// Closes the layout, first appending the elements that join its ends when they are
    /// too far apart. Elements an earlier auto-close made and the user has not touched
    /// are replaced rather than added to (B-03). Neither the selection nor the view's
    /// place changes (U-07). Does nothing to a layout that is already closed. One undo step.
    ///
    /// # Errors
    /// [`EditError::BadField`] with [`AUTO_CLOSE_REFUSAL`] when no closing path is found;
    /// [`EditError::TooManyElements`] at the element limit.
    pub fn auto_close(&mut self, now_ms: u64) -> Result<AutoCloseReport, EditError> {
        let mut report = AutoCloseReport::default();
        if !self.can_auto_close() {
            return Ok(report);
        }
        let outcome = &mut report;
        // The new elements go after the last, where they leave the rest in place.
        self.apply_placed(Placement::AsEdited, None, now_ms, move |doc| {
            outcome.replaced = doc.remove_generated_tail()?;
            let mut open = doc.track().clone();
            open.closed = false;
            let layout = build_layout(&open).map_err(EditError::Layout)?;
            let elements = closing_for_export(&open, &layout, &doc.grid().shape)
                .ok_or_else(|| EditError::BadField(AUTO_CLOSE_REFUSAL.to_owned()))?;
            let first = doc.track().elements.len();
            for element in &elements {
                let at = doc.track().elements.len();
                doc.put(at, element.clone())?;
            }
            doc.set_closed(true);
            doc.mark_generated(first);
            outcome.added = elements;
            Ok(None)
        })?;
        Ok(report)
    }
}

/// What an auto-close did, for the message under the Track card (U-07).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AutoCloseReport {
    /// The elements it added, in driving order; empty when the ends already met.
    pub added: Vec<ElementSpec>,
    /// How many elements from an earlier auto-close it replaced.
    pub replaced: usize,
}

impl AutoCloseReport {
    /// One line saying what happened, in metres and degrees (the app converts units).
    #[must_use]
    pub fn summary(&self) -> String {
        if self.added.is_empty() {
            return "Closed the loop; the ends already met.".to_owned();
        }
        let parts: Vec<String> = self.added.iter().map(describe_element).collect();
        let noun = if self.added.len() == 1 {
            "element"
        } else {
            "elements"
        };
        let replaced = if self.replaced > 0 {
            format!(
                " (replacing the {} from the last auto-close)",
                self.replaced
            )
        } else {
            String::new()
        };
        format!(
            "Auto-close added {} {noun}{replaced}: {}. Undo removes them.",
            self.added.len(),
            parts.join(", ")
        )
    }
}

/// A short name for an element: "left 120°" or "734 m straight".
fn describe_element(element: &ElementSpec) -> String {
    match element {
        ElementSpec::Straight(s) => format!("{:.0} m straight", s.length_m.unwrap_or_default()),
        ElementSpec::Corner(c) => {
            let side = match c.direction {
                TurnDirection::Left => "left",
                TurnDirection::Right => "right",
            };
            format!("{side} {:.0}°", c.turn_deg)
        }
    }
}

/// Length of the straight that leads the closing elements when the grid, placed in
/// `shape`, needs room, metres.
fn grid_lead_m(shape: &GridShape) -> f64 {
    let (behind, ahead) = marker_extent(SMALLEST_MARKERS, shape);
    behind + ahead + GRID_LEAD_MARGIN_M
}

/// Whether `spec`, built and closed, has a stretch straight enough for the smallest grid
/// placed in `shape`.
fn grid_fits(spec: &TrackSpec, shape: &GridShape) -> bool {
    build_layout(spec)
        .ok()
        .and_then(|layout| layout.centreline().ok())
        .is_some_and(|line| straightest_start(&line, SMALLEST_MARKERS, shape).is_ok())
}

/// The closing elements for `spec` (built as `layout`), led by a straight for the grid
/// when the plain closing would leave the track with no room for one.
fn closing_for_export(
    spec: &TrackSpec,
    layout: &Layout,
    shape: &GridShape,
) -> Option<Vec<ElementSpec>> {
    let plain = closing_elements(spec, layout, 0.0)?;
    let mut closed = spec.clone();
    closed.elements.extend_from_slice(&plain);
    closed.closed = true;
    if grid_fits(&closed, shape) {
        return Some(plain);
    }
    // No room for the grid: lead with a straight for it, or keep the plain closing.
    closing_elements(spec, layout, grid_lead_m(shape)).or(Some(plain))
}

#[cfg(test)]
mod tests;
