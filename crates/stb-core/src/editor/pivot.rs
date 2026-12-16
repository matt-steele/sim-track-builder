//! The point the editor turns the whole layout about (TRK-18).

use super::state::Editor;
use crate::layout::{Pose, rotate_pose};

impl Editor {
    /// The point a rotation turns about: the centre of the layout's box, measured
    /// unrotated, so repeated turns do not drift (TRK-18). Plan metres `(x, y)`.
    #[must_use]
    pub fn rotation_pivot(&self) -> (f64, f64) {
        let rotation = self.doc.track().rotation_rad.unwrap_or(0.0);
        let (mut lo, mut hi) = (
            (f64::INFINITY, f64::INFINITY),
            (f64::NEG_INFINITY, f64::NEG_INFINITY),
        );
        for sample in &self.layout.samples {
            let p = rotate_pose(sample.pose, -rotation);
            lo = (lo.0.min(p.x), lo.1.min(p.y));
            hi = (hi.0.max(p.x), hi.1.max(p.y));
        }
        let centre = Pose {
            x: f64::midpoint(lo.0, hi.0),
            y: f64::midpoint(lo.1, hi.1),
            heading: 0.0,
        };
        let world = rotate_pose(centre, rotation);
        (world.x, world.y)
    }
}
