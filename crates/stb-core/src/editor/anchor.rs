//! Keeping the layout still while it is edited (VIZ-12). Elements chain end to
//! end, so changing one would otherwise swing everything after it, and changing
//! the first would swing the whole track. Instead, after an edit, the whole
//! layout is moved by the turn and shift that best match every element it shares
//! with the layout from before the edit. The track's overall place and heading
//! hold, and the change spreads evenly around it.

use std::collections::BTreeMap;

use super::document::Document;
use crate::layout::{Layout, PlanPoint, PointPair, RigidMotion, best_fit, rotate_pose};

/// Points sampled along each element for the fit. Enough to capture a corner's
/// arc; the fit's cost grows linearly with it.
pub const ANCHOR_POINTS_PER_ELEMENT: usize = 8;

/// One element's shape in the reference layout.
#[derive(Debug, Clone, PartialEq)]
struct ElementPoints {
    /// The element's length, metres.
    length_m: f64,
    /// Points spread along it; see [`Layout::element_points`].
    points: Vec<PlanPoint>,
}

/// The layout from before a gesture, kept per element id so an edited layout can
/// be matched back onto it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Anchor {
    /// Element id to its points.
    elements: BTreeMap<String, ElementPoints>,
}

impl Anchor {
    /// The anchor for `doc`, whose built layout is `layout`.
    #[must_use]
    pub fn of(doc: &Document, layout: &Layout) -> Self {
        let elements = doc
            .ids()
            .iter()
            .enumerate()
            .map(|(i, id)| {
                let points = ElementPoints {
                    length_m: layout.element_length_m(i),
                    points: layout.element_points(i, ANCHOR_POINTS_PER_ELEMENT),
                };
                (id.clone(), points)
            })
            .collect();
        Self { elements }
    }

    /// The motion that best puts `layout` (built from `doc`) back onto this anchor,
    /// matching elements by id. `None` when they share no element.
    #[must_use]
    pub fn motion_to(&self, doc: &Document, layout: &Layout) -> Option<RigidMotion> {
        let mut pairs = Vec::new();
        for (i, id) in doc.ids().iter().enumerate() {
            let Some(before) = self.elements.get(id) else {
                continue;
            };
            // Weigh each element by its length, averaged so the fit is the same both ways.
            let length = f64::midpoint(before.length_m, layout.element_length_m(i));
            let weight = length / ANCHOR_POINTS_PER_ELEMENT as f64;
            let now = layout.element_points(i, ANCHOR_POINTS_PER_ELEMENT);
            pairs.extend(
                now.into_iter()
                    .zip(&before.points)
                    .map(|(from, &to)| PointPair { from, to, weight }),
            );
        }
        best_fit(&pairs)
    }

    /// The points kept for element `id`, if it was in the anchored layout.
    #[must_use]
    pub fn points_of(&self, id: &str) -> Option<&[PlanPoint]> {
        self.elements.get(id).map(|e| e.points.as_slice())
    }
}

impl Document {
    /// Moves the whole layout by `motion`, as drawn on the map. The rotation
    /// setting is kept; only the unrotated start pose changes.
    pub fn move_by(&mut self, motion: RigidMotion) {
        let rotation = self.track.rotation_rad.unwrap_or(0.0);
        let drawn = rotate_pose(self.track.start.unwrap_or_default(), rotation);
        self.track.start = Some(rotate_pose(motion.apply(drawn), -rotation));
    }
}

#[cfg(test)]
mod tests;
