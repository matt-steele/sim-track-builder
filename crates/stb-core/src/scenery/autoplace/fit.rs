//! Fitting an item on the ground: the first spot out from the road edge where its whole
//! footprint is allowed. A footprint is a rectangle, checked at points every `sample_m`.
//! A spot is allowed when no point is blocked (road, kerb, pit lane, drivable areas,
//! walls: see [`PlacementSite`]), it keeps `edge_gap_m` from the road edge and behind the
//! farthest wall there, and clears every item already placed by `clearance_m`.

use super::road::Frame;
use super::rules::PlacementRules;
use super::vec2::{Point, add, dot, left_of, scale, sub};
use crate::pit::Side;

/// What the ground allows, supplied by the editor (or a test).
pub trait PlacementSite {
    /// Whether plan point `p`, which an item places `s` metres along the lap, is on
    /// something it must keep off. `verge` is for braking boards, which may stand on
    /// run-off (drivable areas are ground for them, T-107).
    fn blocked(&self, p: Point, s: f64, verge: bool) -> bool;

    /// How far out from the road edge the farthest wall on `side` reaches at `s`, metres;
    /// 0 with no wall there. Items stand behind it, never in the run-off before it.
    fn barrier_m(&self, s: f64, side: Side) -> f64;
}

/// An item's plan footprint: a rectangle centred on `centre`, its front facing `front`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    /// The middle.
    pub centre: Point,
    /// The unit vector its front faces.
    pub front: Point,
    /// Length along its front, metres.
    pub width_m: f64,
    /// Depth front to back, metres.
    pub depth_m: f64,
}

impl Rect {
    /// Whether `p` lies inside the rectangle grown by `margin` on every side.
    #[must_use]
    pub fn contains(&self, p: Point, margin: f64) -> bool {
        let d = sub(p, self.centre);
        dot(d, left_of(self.front)).abs() <= self.width_m / 2.0 + margin
            && dot(d, self.front).abs() <= self.depth_m / 2.0 + margin
    }

    /// Points over the rectangle, edges included, no further apart than `step_m`.
    #[must_use]
    pub fn samples(&self, step_m: f64) -> Vec<Point> {
        let steps = |len: f64| ((len / step_m).ceil() as usize).max(1);
        let (nu, nv) = (steps(self.width_m), steps(self.depth_m));
        let u = left_of(self.front);
        let mut points = Vec::with_capacity((nu + 1) * (nv + 1));
        for i in 0..=nu {
            let a = (i as f64 / nu as f64 - 0.5) * self.width_m;
            for j in 0..=nv {
                let b = (j as f64 / nv as f64 - 0.5) * self.depth_m;
                points.push(add(self.centre, add(scale(u, a), scale(self.front, b))));
            }
        }
        points
    }

    /// Distance from the centre to the farthest corner, metres.
    #[must_use]
    pub fn reach_m(&self) -> f64 {
        self.width_m.hypot(self.depth_m) / 2.0
    }

    /// How far the rectangle extends along the unit vector `dir` from its centre, metres.
    #[must_use]
    pub fn extent_along(&self, dir: Point) -> f64 {
        dot(dir, left_of(self.front)).abs() * self.width_m / 2.0
            + dot(dir, self.front).abs() * self.depth_m / 2.0
    }

    /// The same rectangle moved to `centre`.
    #[must_use]
    pub fn at(&self, centre: Point) -> Self {
        Self { centre, ..*self }
    }

    /// Whether this rectangle comes within `margin` of `other`.
    #[must_use]
    pub fn touches(&self, other: &Rect, margin: f64, step_m: f64) -> bool {
        self.samples(step_m)
            .iter()
            .any(|p| other.contains(*p, margin))
            || other
                .samples(step_m)
                .iter()
                .any(|p| self.contains(*p, margin))
    }
}

/// Where an item stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fitted {
    /// Its centre.
    pub centre: Point,
    /// The unit vector its front faces.
    pub front: Point,
}

/// What to fit: a shape out from one road edge point.
#[derive(Debug, Clone, Copy)]
pub struct Ask {
    /// The road edge frame the item belongs to.
    pub frame: Frame,
    /// Distance along the lap, metres.
    pub s: f64,
    /// The road side.
    pub side: Side,
    /// The footprint, whose `centre` is a placeholder.
    pub shape: Rect,
    /// Whether it may stand on run-off (braking boards).
    pub verge: bool,
    /// Least gap from the road edge, metres.
    pub edge_gap_m: f64,
}

/// Whether `shape` at its centre is allowed on `site` and clear of `obstacles`.
fn allowed(
    shape: &Rect,
    ask: &Ask,
    site: &dyn PlacementSite,
    obstacles: &[Rect],
    rules: &PlacementRules,
) -> bool {
    // Step 1: no point of the footprint on something it must keep off.
    if shape
        .samples(rules.sample_m)
        .iter()
        .any(|p| site.blocked(*p, ask.s, ask.verge))
    {
        return false;
    }
    // Step 2: clear of every item already placed.
    !obstacles
        .iter()
        .any(|o| shape.touches(o, rules.clearance_m, rules.sample_m))
}

/// The items in `obstacles` that could touch an item fitted within `reach_m` of `centre`.
fn near(obstacles: &[Rect], centre: Point, reach_m: f64, own_m: f64, margin: f64) -> Vec<Rect> {
    obstacles
        .iter()
        .filter(|o| {
            super::vec2::length(sub(o.centre, centre)) <= reach_m + o.reach_m() + own_m + margin
        })
        .copied()
        .collect()
}

/// The first spot out from the road edge along its normal that `ask`'s shape is allowed
/// at, or `None` when there is none within `search_max_m`.
#[must_use]
pub fn fit_along(
    ask: &Ask,
    site: &dyn PlacementSite,
    obstacles: &[Rect],
    rules: &PlacementRules,
) -> Option<Fitted> {
    // Step 1: where the search starts: past the edge gap and the farthest wall, with the
    // footprint's own half extent so no part of it is nearer than that.
    let half = ask.shape.extent_along(ask.frame.normal);
    let gap = ask
        .edge_gap_m
        .max(site.barrier_m(ask.s, ask.side) + rules.clearance_m);
    let start = gap + half;
    // Step 2: only the obstacles the search can reach.
    let reach = rules.search_max_m.max(start) + half;
    let close = near(
        obstacles,
        ask.frame.edge,
        reach,
        ask.shape.reach_m(),
        rules.clearance_m,
    );
    // Step 3: march outward, taking the first spot that is allowed.
    let mut offset = start;
    while offset <= rules.search_max_m.max(start) {
        let centre = add(ask.frame.edge, scale(ask.frame.normal, offset));
        let shape = ask.shape.at(centre);
        if allowed(&shape, ask, site, &close, rules) {
            return Some(Fitted {
                centre,
                front: shape.front,
            });
        }
        offset += rules.search_step_m;
    }
    None
}

/// `shape` where it stands, if that spot is allowed (cones beside a post).
#[must_use]
pub fn fit_at(
    shape: &Rect,
    s: f64,
    site: &dyn PlacementSite,
    obstacles: &[Rect],
    rules: &PlacementRules,
) -> Option<Fitted> {
    let ask = Ask {
        frame: Frame {
            edge: shape.centre,
            normal: shape.front,
            forward: shape.front,
        },
        s,
        side: Side::Left,
        shape: *shape,
        verge: false,
        edge_gap_m: 0.0,
    };
    let close = near(
        obstacles,
        shape.centre,
        0.0,
        shape.reach_m(),
        rules.clearance_m,
    );
    allowed(shape, &ask, site, &close, rules).then_some(Fitted {
        centre: shape.centre,
        front: shape.front,
    })
}

#[cfg(test)]
pub(super) mod tests;
