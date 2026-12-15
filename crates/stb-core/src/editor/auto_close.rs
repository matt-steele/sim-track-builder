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
use crate::layout::{ElementSpec, Layout, TrackSpec, build_layout, closing_elements};
use crate::scene::{SMALLEST_MARKERS, marker_extent, straightest_start};

/// Extra straight beyond what the smallest grid needs, metres, so the corners' easing
/// at either end of a lead straight never bends the grid's stretch.
const GRID_LEAD_MARGIN_M: f64 = 20.0;

/// Why a layout could not be auto-closed.
pub const AUTO_CLOSE_REFUSAL: &str = "no corner, straight and corner join this track's ends; shorten the track or turn its last element and try again";

impl Editor {
    /// True when the layout is open, so auto-close has something to do.
    #[must_use]
    pub fn can_auto_close(&self) -> bool {
        !self.layout().closed
    }

    /// Closes the layout into a circuit, first appending the elements that join its
    /// ends when they are too far apart. Selects the first new element, if any. Does
    /// nothing to a layout that is already closed. One undo step.
    ///
    /// # Errors
    /// [`EditError::BadField`] with [`AUTO_CLOSE_REFUSAL`] when no closing path is found;
    /// [`EditError::TooManyElements`] at the element limit.
    pub fn auto_close(&mut self, now_ms: u64) -> Result<(), EditError> {
        if !self.can_auto_close() {
            return Ok(());
        }
        let doc = self.document();
        let elements = closing_for_export(doc.track(), self.layout(), &doc.grid().shape)
            .ok_or_else(|| EditError::BadField(AUTO_CLOSE_REFUSAL.to_owned()))?;
        // The new elements go after the last, where they leave the rest in place.
        self.apply_placed(Placement::AsEdited, None, now_ms, move |doc| {
            let first = doc.track().elements.len();
            let added = elements.len();
            for element in elements {
                let at = doc.track().elements.len();
                doc.put(at, element)?;
            }
            doc.set_closed(true);
            Ok((added > 0).then_some(first))
        })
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
