//! Engine-free maths for 3D drag handles (the elevation and depth mode's gizmos).
//!
//! The UI turns a mouse position into a [`Ray`] from the camera, and the
//! constraints here turn that ray into one number: how far a handle has moved
//! along an axis ([`AxisDrag`], for heights) or how far it has turned about an
//! axis ([`RingDrag`], for camber). The model edit is then made with that
//! number, so the Rust core stays the source of truth and the UI only draws.
//!
//! Every constraint implements [`DragConstraint`], so the UI holds one kind of
//! drag whatever the handle edits.

use crate::math::Vec3;

/// Below this, two directions count as parallel and a drag cannot be solved.
pub const PARALLEL_EPSILON: f64 = 1e-9;

/// A ray from the camera through the mouse position, in world metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray {
    /// Where the ray starts (the camera, or the near plane).
    pub origin: Vec3,
    /// Unit direction of the ray.
    pub dir: Vec3,
}

impl Ray {
    /// A ray from `origin` towards `dir`, which is normalised here.
    #[must_use]
    pub fn new(origin: Vec3, dir: Vec3) -> Self {
        Self {
            origin,
            dir: dir.normalized(),
        }
    }

    /// The point `t` metres along the ray.
    #[must_use]
    pub fn at(&self, t: f64) -> Vec3 {
        self.origin + self.dir * t
    }

    /// Distance along the ray to where it meets the plane through `point` with
    /// normal `normal`, or `None` when it runs parallel to the plane or the plane
    /// is behind the ray.
    #[must_use]
    pub fn hit_plane(&self, point: Vec3, normal: Vec3) -> Option<f64> {
        // Solve (origin + dir * t - point) . normal = 0 for t.
        let denom = self.dir.dot(normal);
        if denom.abs() < PARALLEL_EPSILON {
            return None;
        }
        let t = (point - self.origin).dot(normal) / denom;
        (t >= 0.0).then_some(t)
    }

    /// Distance along the ray to the nearest hit on a sphere, or `None` for a
    /// miss or a sphere entirely behind the ray. Used to pick a handle.
    #[must_use]
    pub fn hit_sphere(&self, centre: Vec3, radius: f64) -> Option<f64> {
        // Solve |origin + dir * t - centre|^2 = r^2; dir is unit so a = 1.
        let to_origin = self.origin - centre;
        let b = to_origin.dot(self.dir);
        let c = to_origin.dot(to_origin) - radius * radius;
        let disc = b * b - c;
        if disc < 0.0 {
            return None;
        }
        // Prefer the near root; if the ray starts inside, use the far one.
        let root = disc.sqrt();
        [-b - root, -b + root].into_iter().find(|t| *t >= 0.0)
    }
}

/// One way of turning a mouse ray into a handle value. Each drag remembers
/// where it started, so `update` returns the change since the drag began.
pub trait DragConstraint {
    /// The change since the drag began (metres or radians), or `None` when the
    /// ray gives no answer (for example it runs parallel to the constraint).
    fn update(&self, ray: &Ray) -> Option<f64>;
}

/// A drag along a fixed axis, such as raising a point straight up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AxisDrag {
    /// A point on the axis (the handle's position when the drag began).
    origin: Vec3,
    /// Unit direction of the axis.
    axis: Vec3,
    /// Where on the axis the grab ray was closest, metres from `origin`.
    grab: f64,
}

impl AxisDrag {
    /// Starts a drag of the handle at `origin` along `axis`, grabbed by `ray`.
    /// `None` when the axis is zero or the ray runs along it.
    #[must_use]
    pub fn begin(origin: Vec3, axis: Vec3, ray: &Ray) -> Option<Self> {
        // Normalise the axis and find where the grab ray is closest to it.
        let axis = axis.normalized();
        if axis.length() < PARALLEL_EPSILON {
            return None;
        }
        let grab = closest_on_axis(origin, axis, ray)?;
        Some(Self { origin, axis, grab })
    }

    /// The axis the handle moves along (unit length).
    #[must_use]
    pub fn axis(&self) -> Vec3 {
        self.axis
    }
}

impl DragConstraint for AxisDrag {
    /// Metres moved along the axis since the drag began.
    fn update(&self, ray: &Ray) -> Option<f64> {
        closest_on_axis(self.origin, self.axis, ray).map(|t| t - self.grab)
    }
}

/// Where on the line `origin + axis * s` the ray comes closest, as `s`.
/// `None` when the ray runs along the axis.
fn closest_on_axis(origin: Vec3, axis: Vec3, ray: &Ray) -> Option<f64> {
    // Standard closest points between two lines (both directions unit length).
    let w = origin - ray.origin;
    let b = axis.dot(ray.dir);
    let denom = 1.0 - b * b;
    if denom < PARALLEL_EPSILON {
        return None;
    }
    let d = axis.dot(w);
    let e = ray.dir.dot(w);
    Some((b * e - d) / denom)
}

/// A drag that turns a handle about a fixed axis, such as banking the road
/// about its direction of travel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RingDrag {
    /// The centre the handle turns about.
    centre: Vec3,
    /// Unit axis of the turn; positive angles turn counter-clockwise seen from its tip.
    axis: Vec3,
    /// Unit vector from the centre to where the ring was grabbed, in the ring's plane.
    start: Vec3,
}

impl RingDrag {
    /// Starts a turn about `axis` through `centre`, grabbed by `ray`. `None`
    /// when the ray does not meet the ring's plane or meets it at the centre.
    #[must_use]
    pub fn begin(centre: Vec3, axis: Vec3, ray: &Ray) -> Option<Self> {
        // Find the grab direction in the ring's plane.
        let axis = axis.normalized();
        let start = plane_direction(centre, axis, ray)?;
        Some(Self {
            centre,
            axis,
            start,
        })
    }
}

impl DragConstraint for RingDrag {
    /// Radians turned since the drag began, in (-pi, pi].
    fn update(&self, ray: &Ray) -> Option<f64> {
        // Signed angle from the start direction to the current one about the axis.
        let now = plane_direction(self.centre, self.axis, ray)?;
        let sin = self.start.cross(now).dot(self.axis);
        let cos = self.start.dot(now);
        Some(sin.atan2(cos))
    }
}

/// Unit direction from `centre` to where `ray` meets the plane with normal
/// `axis`, or `None` for no hit or a hit on the centre itself.
fn plane_direction(centre: Vec3, axis: Vec3, ray: &Ray) -> Option<Vec3> {
    // Intersect, then take the direction from the centre.
    if axis.length() < PARALLEL_EPSILON {
        return None;
    }
    let t = ray.hit_plane(centre, axis)?;
    let offset = ray.at(t) - centre;
    (offset.length() >= PARALLEL_EPSILON).then(|| offset.normalized())
}

/// Rounds `value` to the nearest multiple of `step`; a step of zero or less
/// (snapping off) returns the value unchanged.
#[must_use]
pub fn snap(value: f64, step: f64) -> f64 {
    if step > 0.0 {
        (value / step).round() * step
    } else {
        value
    }
}

#[cfg(test)]
mod tests;
