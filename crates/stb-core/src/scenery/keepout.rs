//! Where trees may not stand (T-043): the road and its kerbs, the pit lane, the
//! drivable areas and the walls, each with a clearance, bucketed on a plan grid so
//! a scatter of thousands of trees tests only what is near each one.
//!
//! Every shape is a capsule (a segment with a radius) or a ring (an area's outline,
//! whose inside is closed too). A road capsule also remembers its lap distance: road
//! from another part of the track (the other leg of a hairpin, an infield road) has
//! no wall known to stand in front of it, so a tree keeps the band's wider
//! unprotected gap from it, not just [`ROAD_CLEAR_M`].

use std::collections::HashMap;

use crate::ground::point_in_ring;
use crate::layout::PlanPoint;

/// Least gap between a tree and the road (past any kerb), the pit lane or a
/// drivable area, metres, whatever else allows.
pub const ROAD_CLEAR_M: f64 = 2.0;
/// Least gap between a tree and a wall's faces, metres.
pub const WALL_CLEAR_M: f64 = 1.0;
/// Side of a grid cell, metres: about a road's width plus its clearance.
const CELL_M: f64 = 16.0;
/// Road this much further along the lap than twice its distance from a tree (plus
/// this slack) is another part of the track, metres.
const OWN_ROAD_SLACK_M: f64 = 10.0;

/// A grid cell index: plan `(x, y)` divided by [`CELL_M`].
type Cell = (i64, i64);

/// A segment with a radius round it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Capsule {
    /// One end, plan metres.
    a: PlanPoint,
    /// The other end.
    b: PlanPoint,
    /// No tree within this distance of the segment, metres.
    radius_m: f64,
    /// For a road segment, its lap distance, metres; `None` for anything else.
    road_s: Option<f64>,
}

/// A closed outline whose inside no tree may stand in, with its bounding box.
#[derive(Debug, Clone, PartialEq)]
struct Ring {
    /// The outline, plan metres.
    points: Vec<PlanPoint>,
    /// The smallest corner of its bounding box.
    min: PlanPoint,
    /// The largest corner.
    max: PlanPoint,
}

/// The distance from `p` to the segment `a`-`b`, metres.
fn segment_distance(p: PlanPoint, a: PlanPoint, b: PlanPoint) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length2 = dx * dx + dy * dy;
    // The nearest point's place along the segment, held to its ends.
    let t = if length2 > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

/// The cell holding plan point `p`.
fn cell_of(p: PlanPoint) -> Cell {
    ((p.0 / CELL_M).floor() as i64, (p.1 / CELL_M).floor() as i64)
}

/// Everything a tree must keep clear of.
#[derive(Debug, Clone, Default)]
pub struct Keepout {
    /// Every capsule.
    capsules: Vec<Capsule>,
    /// Every ring.
    rings: Vec<Ring>,
    /// Capsule indexes by the cells their reach touches.
    cells: HashMap<Cell, Vec<usize>>,
    /// The lap's length, metres, for distances along it.
    lap_m: f64,
    /// Whether the lap is a circuit, so distances along it wrap.
    closed: bool,
}

impl Keepout {
    /// Nothing to keep clear of yet, on a lap of `lap_m` metres (`closed` for a circuit).
    #[must_use]
    pub fn new(lap_m: f64, closed: bool) -> Self {
        Self {
            lap_m,
            closed,
            ..Self::default()
        }
    }

    /// Keeps trees `radius_m` from the segment `a`-`b`.
    pub fn add_segment(&mut self, a: PlanPoint, b: PlanPoint, radius_m: f64) {
        self.insert(Capsule {
            a,
            b,
            radius_m,
            road_s: None,
        });
    }

    /// Keeps trees `radius_m` from the road's centreline segment `a`-`b`, which
    /// starts `s` metres along the lap.
    pub fn add_road(&mut self, a: PlanPoint, b: PlanPoint, s: f64, radius_m: f64) {
        self.insert(Capsule {
            a,
            b,
            radius_m,
            road_s: Some(s),
        });
    }

    /// Keeps trees out of the closed outline `points` and [`ROAD_CLEAR_M`] from its edge.
    pub fn add_ring(&mut self, points: Vec<PlanPoint>) {
        // Step 1: its edges, so a tree also keeps clear of the outside of the outline.
        for (i, a) in points.iter().enumerate() {
            let b = points[(i + 1) % points.len()];
            self.add_segment(*a, b, ROAD_CLEAR_M);
        }
        // Step 2: the inside, found through the bounding box first.
        let fold = |f: fn(f64, f64) -> f64, start: f64| {
            points
                .iter()
                .fold((start, start), |m, p| (f(m.0, p.0), f(m.1, p.1)))
        };
        let (min, max) = (
            fold(f64::min, f64::INFINITY),
            fold(f64::max, f64::NEG_INFINITY),
        );
        self.rings.push(Ring { points, min, max });
    }

    /// Files `capsule` under every cell its reach touches.
    fn insert(&mut self, capsule: Capsule) {
        let r = capsule.radius_m;
        let low = cell_of((
            capsule.a.0.min(capsule.b.0) - r,
            capsule.a.1.min(capsule.b.1) - r,
        ));
        let high = cell_of((
            capsule.a.0.max(capsule.b.0) + r,
            capsule.a.1.max(capsule.b.1) + r,
        ));
        let index = self.capsules.len();
        self.capsules.push(capsule);
        for cx in low.0..=high.0 {
            for cy in low.1..=high.1 {
                self.cells.entry((cx, cy)).or_default().push(index);
            }
        }
    }

    /// The distance along the lap between `s` and `t`, the short way round a circuit.
    fn lap_gap(&self, s: f64, t: f64) -> f64 {
        if self.closed && self.lap_m > 0.0 {
            let d = (s - t).rem_euclid(self.lap_m);
            d.min(self.lap_m - d)
        } else {
            (s - t).abs()
        }
    }

    /// Whether a tree at plan point `p`, which a band places `s` metres along the
    /// lap, is too close to anything. Road from another part of the track is kept
    /// `extra_m` further away than its own radius.
    #[must_use]
    pub fn blocks(&self, p: PlanPoint, s: f64, extra_m: f64) -> bool {
        self.blocked_by_capsule(p, s, extra_m.max(0.0))
            || self.rings.iter().any(|r| {
                (r.min.0..=r.max.0).contains(&p.0)
                    && (r.min.1..=r.max.1).contains(&p.1)
                    && point_in_ring(p, &r.points)
            })
    }

    /// Whether a capsule near `p` reaches it (see [`Self::blocks`]).
    fn blocked_by_capsule(&self, p: PlanPoint, s: f64, extra_m: f64) -> bool {
        // The cells within reach of the widened road, as well as p's own.
        let reach = (extra_m / CELL_M).ceil() as i64;
        let (cx, cy) = cell_of(p);
        for x in cx - reach..=cx + reach {
            for y in cy - reach..=cy + reach {
                let Some(list) = self.cells.get(&(x, y)) else {
                    continue;
                };
                if list
                    .iter()
                    .any(|&i| self.capsule_blocks(&self.capsules[i], p, s, extra_m))
                {
                    return true;
                }
            }
        }
        false
    }

    /// Whether `capsule` reaches a tree at `p`, `s` metres along the lap.
    fn capsule_blocks(&self, capsule: &Capsule, p: PlanPoint, s: f64, extra_m: f64) -> bool {
        let d = segment_distance(p, capsule.a, capsule.b);
        // Road far along the lap compared with its distance is another part of the track.
        let other_road = capsule
            .road_s
            .is_some_and(|rs| self.lap_gap(rs, s) > 2.0 * d + OWN_ROAD_SLACK_M);
        let radius = capsule.radius_m + if other_road { extra_m } else { 0.0 };
        d < radius
    }
}

#[cfg(test)]
mod tests;
