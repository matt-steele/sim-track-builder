//! Dragging elevation points in the 3D preview (T-018): an edge knob drags its
//! height straight up or down, and the slide chevron drags the point along the
//! road. Each drag is one undo step, because the editor merges repeated edits of
//! the same point.

use stb_core::handle::{AxisDrag, DragConstraint, Ray};
use stb_core::math::{UP, Vec3};

use super::Session;
use super::elevation::{EDGE_BOTH, EDGE_LEFT_NAME, EDGE_RIGHT_NAME, ElevationView};

/// The part name the UI passes to grab a point's slide chevron.
pub const PART_SLIDE: &str = "slide";
/// Rounds of plane cutting [`Session::road_hit`] runs; each refines the height
/// it cuts at, so four are plenty on any drivable grade.
const ROAD_HIT_ROUNDS: usize = 4;

/// An elevation drag in progress.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum ElevationDrag {
    /// Raising or lowering one edge (or both) of point `id`.
    Height {
        /// The point's id.
        id: String,
        /// The edge name, as `Session::set_elevation_height` takes it.
        edge: String,
        /// Turns mouse rays into metres up or down.
        constraint: AxisDrag,
        /// The edge's height when the drag began, metres.
        start_m: f64,
    },
    /// Sliding point `id` along the road, following the mouse over a level plane
    /// at the point's height.
    Slide {
        /// The point's id.
        id: String,
        /// Height of the plane the mouse ray is cut with, metres.
        plane_y: f64,
    },
}

/// Where the knob for `part` sits on `view`, and that edge's height.
fn knob(view: &ElevationView, part: &str) -> Option<(Vec3, f64)> {
    match part {
        EDGE_LEFT_NAME => Some((view.left, view.left_m)),
        EDGE_RIGHT_NAME => Some((view.right, view.right_m)),
        EDGE_BOTH => Some((view.centre, f64::midpoint(view.left_m, view.right_m))),
        _ => None,
    }
}

impl Session {
    /// Where the mouse `ray` meets the road, at the road's centre height there, or
    /// `None` when it points off the road or at the sky.
    #[must_use]
    pub fn road_hit(&self, ray: &Ray) -> Option<Vec3> {
        // Cut the ray with a level plane at the road's height under the last cut.
        let layout = self.editor.layout();
        let mut cut = None;
        let mut height = 0.0;
        for _ in 0..ROAD_HIT_ROUNDS {
            let point = ray.at(ray.hit_plane(UP * height, UP)?);
            let (s, _) = layout.position_of(point.x, -point.z, None);
            height = self.editor.road_frame_at(s).ok()?.position.y;
            cut = Some(point);
        }
        let point = cut?;
        self.road_spot(point)?;
        Some(Vec3::new(point.x, height, point.z))
    }

    /// Starts dragging `part` of point `id`: `left`, `right` or `both` for a height,
    /// or [`PART_SLIDE`] to slide it. `ray` is the grabbing mouse ray.
    ///
    /// # Errors
    /// An unknown point or part, or a ray running straight down a knob's axis.
    pub fn grab_elevation(&mut self, id: &str, part: &str, ray: &Ray) -> Result<(), String> {
        // Find the point as drawn, then remember how the drag maps rays to values.
        let view = self
            .elevation_points()
            .into_iter()
            .find(|v| v.id == id)
            .ok_or_else(|| format!("no elevation point `{id}`"))?;
        let drag = if part == PART_SLIDE {
            ElevationDrag::Slide {
                id: id.to_owned(),
                plane_y: view.centre.y,
            }
        } else {
            let (at, start_m) =
                knob(&view, part).ok_or_else(|| format!("unknown part `{part}`"))?;
            let constraint =
                AxisDrag::begin(at, UP, ray).ok_or("look at the knob from the side to drag it")?;
            ElevationDrag::Height {
                id: id.to_owned(),
                edge: part.to_owned(),
                constraint,
                start_m,
            }
        };
        self.elevation_drag = Some(drag);
        Ok(())
    }

    /// Moves the grabbed point to follow `ray`. Returns whether the track changed,
    /// false with no drag or when the ray gives no answer (off the road, say).
    ///
    /// # Errors
    /// A refused edit, such as a height past the limit, as text.
    pub fn drag_elevation(&mut self, ray: &Ray) -> Result<bool, String> {
        match self.elevation_drag.clone() {
            None => Ok(false),
            Some(ElevationDrag::Height {
                id,
                edge,
                constraint,
                start_m,
            }) => {
                let Some(moved) = constraint.update(ray) else {
                    return Ok(false);
                };
                self.set_elevation_height(&id, &edge, start_m + moved)
                    .map(|()| true)
            }
            Some(ElevationDrag::Slide { id, plane_y }) => {
                let Some(t) = ray.hit_plane(UP * plane_y, UP) else {
                    return Ok(false);
                };
                let at = ray.at(t);
                if self.road_spot(at).is_none() {
                    return Ok(false);
                }
                self.slide_elevation(&id, at).map(|()| true)
            }
        }
    }

    /// Ends an elevation drag; returns whether one was in progress.
    pub fn end_elevation_drag(&mut self) -> bool {
        self.elevation_drag.take().is_some()
    }
}

#[cfg(test)]
mod tests;
