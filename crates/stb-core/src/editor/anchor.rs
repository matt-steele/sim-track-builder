//! Keeping the layout still while it is edited (VIZ-12). Elements chain end to
//! end, so changing one would otherwise swing everything after it, and changing
//! the first would swing the whole track.
//!
//! Instead, after an edit, the longest stretch of elements the edit did not touch
//! (same id, same settings, still joined to the same neighbour) is put back exactly
//! where it was, and the edited part moves around it. That stretch's shape is
//! unchanged, so the fit is exact: no turn and no drift at all. Only when every
//! element changed (all widths at once) is the whole layout best-fitted instead.

use std::collections::BTreeMap;

use super::document::Document;
use crate::layout::{
    ElementSpec, Layout, PlanPoint, PointPair, RigidMotion, best_fit, rotate_pose,
};

/// Points sampled along each element for the fit. Enough to capture a corner's
/// arc; the fit's cost grows linearly with it.
pub const ANCHOR_POINTS_PER_ELEMENT: usize = 8;

/// One element as it was in the reference layout.
#[derive(Debug, Clone, PartialEq)]
struct ElementPoints {
    /// The element's settings, to tell whether an edit changed it.
    spec: ElementSpec,
    /// Id of the element it followed, if any.
    previous: Option<String>,
    /// The element's length, metres.
    length_m: f64,
    /// Points spread along it; see [`Layout::element_points`].
    points: Vec<PlanPoint>,
}

/// The layout from before a gesture, kept per element id so an edited layout can
/// be matched back onto it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Anchor {
    /// Element id to how it was.
    elements: BTreeMap<String, ElementPoints>,
}

impl Anchor {
    /// The anchor for `doc`, whose built layout is `layout`.
    #[must_use]
    pub fn of(doc: &Document, layout: &Layout) -> Self {
        let ids = doc.ids();
        let elements = ids
            .iter()
            .zip(&doc.track().elements)
            .enumerate()
            .map(|(i, (id, spec))| {
                let points = ElementPoints {
                    spec: spec.clone(),
                    previous: i.checked_sub(1).map(|p| ids[p].clone()),
                    length_m: layout.element_length_m(i),
                    points: layout.element_points(i, ANCHOR_POINTS_PER_ELEMENT),
                };
                (id.clone(), points)
            })
            .collect();
        Self { elements }
    }

    /// True when element `index` of `doc` is in the anchor with the same settings.
    fn untouched(&self, doc: &Document, index: usize) -> bool {
        self.elements
            .get(&doc.ids()[index])
            .is_some_and(|e| e.spec == doc.track().elements[index])
    }

    /// True when element `index` of `doc` still follows the element it followed.
    fn still_joined(&self, doc: &Document, index: usize) -> bool {
        let previous = index.checked_sub(1).map(|p| &doc.ids()[p]);
        self.elements
            .get(&doc.ids()[index])
            .is_some_and(|e| e.previous.as_ref() == previous)
    }

    /// The element indexes of `doc` to hold in place: the longest run (by length in
    /// the anchor) of untouched elements joined as before. Empty when none is untouched.
    fn held_run(&self, doc: &Document) -> Vec<usize> {
        let (mut best, mut best_m) = (Vec::new(), 0.0);
        let (mut run, mut run_m) = (Vec::new(), 0.0);
        for i in 0..doc.ids().len() {
            if !self.untouched(doc, i) {
                run.clear();
                run_m = 0.0;
                continue;
            }
            // A break in the chain starts a new run at this element.
            if run.is_empty() || !self.still_joined(doc, i) {
                run.clear();
                run_m = 0.0;
            }
            run.push(i);
            run_m += self.elements[&doc.ids()[i]].length_m;
            if run_m > best_m {
                (best, best_m) = (run.clone(), run_m);
            }
        }
        best
    }

    /// The motion that puts `layout` (built from `doc`) back onto this anchor: the
    /// held run exactly, or every shared element as well as it can when nothing was
    /// left untouched. `None` when they share no element.
    #[must_use]
    pub fn motion_to(&self, doc: &Document, layout: &Layout) -> Option<RigidMotion> {
        let held = self.held_run(doc);
        let indexes: Vec<usize> = if held.is_empty() {
            (0..doc.ids().len()).collect()
        } else {
            held
        };
        let mut pairs = Vec::new();
        for i in indexes {
            let Some(before) = self.elements.get(&doc.ids()[i]) else {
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
