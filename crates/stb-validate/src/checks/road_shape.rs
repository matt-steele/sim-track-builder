//! The road's 3D shape drives well: no grade steeper than 20%, no banking that
//! twists faster than 1% per metre, no crest tighter than a 60 m vertical radius
//! (cars go light), and pit lanes that pass under or over the road leave 4.5 m.
//! All are warnings, like the other community-lore rules.
//!
//! Grades and crests are measured along `ai/fast_lane.ai`; banking and clearance
//! probe the road collision meshes ([`RoadSurface`]).

use stb_core::acdata::AiPoint;

use super::{is_point_to_point, parsed_kn5s};
use crate::check::{Check, Finding};
use crate::geometry::ground_distance;
use crate::road_surface::RoadSurface;
use crate::track::{FAST_LANE, PIT_LANE, TrackFolder};

/// Steepest grade that drives comfortably, as rise over run (20%).
pub const MAX_GRADE: f64 = 0.20;
/// Fastest the cross slope may change along the road, per metre (1% per metre).
pub const MAX_TWIST_PER_M: f64 = 0.01;
/// Tightest crest, as a vertical radius in metres, before cars go light.
pub const MIN_CREST_RADIUS_M: f64 = 60.0;
/// Least vertical clearance where a pit lane passes under or over the road, metres.
pub const MIN_CLEARANCE_M: f64 = stb_core::pit::MIN_CROSSOVER_CLEARANCE_M;
/// Height difference below which a pit lane is on the road (at a merge), not crossing it, metres.
pub const SAME_LEVEL_M: f64 = 1.0;
/// Run over which grades are measured, metres, so one noisy point doesn't count.
const GRADE_RUN_M: f64 = 10.0;
/// Run either side of a point over which vertical curvature is measured, metres.
const CURVE_RUN_M: f64 = 15.0;
/// Run over which a change in banking is measured, metres.
const TWIST_RUN_M: f64 = 5.0;
/// How far either side of the line the banking probes reach, at most, metres.
const PROBE_M: f64 = 2.0;
/// Share of the room to the road edge a probe may use, so it stays on the road.
const PROBE_ROOM: f64 = 0.9;
/// Shortest probe that still measures a slope, metres.
const MIN_PROBE_M: f64 = 0.5;

/// Checks grades, crests, twist and pit crossover clearance.
pub struct RoadShape;

impl Check for RoadShape {
    fn id(&self) -> &'static str {
        "road-shape"
    }

    fn description(&self) -> &'static str {
        "grades, crests, banking twist and pit crossover clearance are drivable"
    }

    fn run(&self, track: &TrackFolder) -> Vec<Finding> {
        // Lines that can't be read are the AI check's to report.
        let road = RoadSurface::road_from_kn5s(parsed_kn5s(track).map(|(_, k)| k));
        let mut out = Vec::new();
        if let Ok(line) = track.fast_lane() {
            let profile = Profile::new(line, !is_point_to_point(track));
            out.extend(steepest(&profile).map(|(at, g)| warn_grade(at, g)));
            out.extend(tightest_crest(&profile).map(|(at, r)| warn_crest(at, r)));
            out.extend(fastest_twist(&profile, &road).map(|(at, t)| warn_twist(at, t)));
        }
        if let Ok(pit) = track.pit_lane() {
            out.extend(least_clearance(pit, &road).map(|(at, gap)| warn_clearance(at, gap)));
        }
        out
    }
}

/// A line with the ground distance to each point: round the loop when closed, or
/// from start to end on a point-to-point track (T-071).
struct Profile<'a> {
    /// The points.
    line: &'a [AiPoint],
    /// Ground distance from the first point to each one, metres.
    along: Vec<f64>,
    /// Ground length of the whole loop (or open line), metres.
    length: f64,
    /// Whether the last point joins the first.
    closed: bool,
}

impl<'a> Profile<'a> {
    /// The profile of a line: closed (the last point joins the first) or open.
    fn new(line: &'a [AiPoint], closed: bool) -> Self {
        // Running sum of ground steps, then the closing step on a loop.
        let mut along = Vec::with_capacity(line.len());
        let mut total = 0.0;
        for (i, p) in line.iter().enumerate() {
            along.push(total);
            if closed || i + 1 < line.len() {
                total += ground_distance(p.position, line[(i + 1) % line.len()].position);
            }
        }
        Self {
            line,
            along,
            length: total,
            closed,
        }
    }

    /// Ground distance from point `i` forward to point `j`, round the loop when closed
    /// (negative on an open line when `j` is behind `i`).
    fn run(&self, i: usize, j: usize) -> f64 {
        let ahead = self.along[j] - self.along[i];
        if self.closed {
            ahead.rem_euclid(self.length)
        } else {
            ahead
        }
    }

    /// The point `k` steps ahead of `i` (or behind, with `back`): round the loop when
    /// closed, `None` past an open line's end.
    fn step(&self, i: usize, k: usize, back: bool) -> Option<usize> {
        let n = self.line.len();
        match (self.closed, back) {
            (true, true) => Some((i + n - k) % n),
            (true, false) => Some((i + k) % n),
            (false, true) => i.checked_sub(k),
            (false, false) => Some(i + k).filter(|&j| j < n),
        }
    }

    /// The first point at least `run_m` ahead of `i` (or behind, with `back`), or
    /// `None` when the loop (or the line to its end) is shorter than that.
    fn reach(&self, i: usize, run_m: f64, back: bool) -> Option<usize> {
        // Walk along until far enough, giving up after one lap or at an open end.
        let n = self.line.len();
        (1..n).map_while(|k| self.step(i, k, back)).find(|&j| {
            let run = if back { self.run(j, i) } else { self.run(i, j) };
            run >= run_m
        })
    }

    /// Height of point `i`, metres.
    fn y(&self, i: usize) -> f64 {
        self.line[i].position.y
    }
}

/// The steepest grade along the line: `(distance there, grade)`.
fn steepest(p: &Profile) -> Option<(f32, f64)> {
    // Rise over each run of at least GRADE_RUN_M.
    (0..p.line.len())
        .filter_map(|i| {
            let j = p.reach(i, GRADE_RUN_M, false)?;
            Some((p.line[i].distance, (p.y(j) - p.y(i)).abs() / p.run(i, j)))
        })
        .filter(|(_, grade)| *grade > MAX_GRADE)
        .max_by(|a, b| a.1.total_cmp(&b.1))
}

/// The tightest crest along the line: `(distance there, vertical radius in metres)`.
fn tightest_crest(p: &Profile) -> Option<(f32, f64)> {
    // Second difference of height over runs of CURVE_RUN_M either side.
    (0..p.line.len())
        .filter_map(|i| {
            let (k, j) = (
                p.reach(i, CURVE_RUN_M, true)?,
                p.reach(i, CURVE_RUN_M, false)?,
            );
            let (back, ahead) = (p.run(k, i), p.run(i, j));
            let bend =
                2.0 * ((p.y(j) - p.y(i)) / ahead - (p.y(i) - p.y(k)) / back) / (back + ahead);
            // A crest bends down; its radius is one over the bend.
            (bend < 0.0).then(|| (p.line[i].distance, -1.0 / bend))
        })
        .filter(|(_, radius)| *radius < MIN_CREST_RADIUS_M)
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// The road's cross slope at line point `i` (rise per metre towards its left), probing
/// the road either side; `None` off the road or with no room to probe.
fn cross_slope(p: &Profile, road: &RoadSurface, i: usize) -> Option<f64> {
    // Probe square to the heading on the ground, staying inside the road edges.
    let point = &p.line[i];
    let reach = PROBE_M.min(f64::from(point.left.min(point.right)) * PROBE_ROOM);
    let (fx, fz) = (point.forward.x, point.forward.z);
    let len = fx.hypot(fz);
    if reach < MIN_PROBE_M || len == 0.0 {
        return None;
    }
    let (sx, sz) = (fz / len, -fx / len);
    let at = |lateral: f64| {
        let (x, z) = (
            point.position.x + sx * lateral,
            point.position.z + sz * lateral,
        );
        // Of the road layers there (a bridge over it), take the one nearest the line.
        road.heights_at(x, z).into_iter().min_by(|a, b| {
            (a - point.position.y)
                .abs()
                .total_cmp(&(b - point.position.y).abs())
        })
    };
    Some((at(reach)? - at(-reach)?) / (2.0 * reach))
}

/// The fastest change in banking along the line: `(distance there, change per metre)`.
fn fastest_twist(p: &Profile, road: &RoadSurface) -> Option<(f32, f64)> {
    // Compare the cross slope at each point with the one TWIST_RUN_M ahead.
    if road.is_empty() {
        return None;
    }
    let slopes: Vec<Option<f64>> = (0..p.line.len()).map(|i| cross_slope(p, road, i)).collect();
    (0..p.line.len())
        .filter_map(|i| {
            let j = p.reach(i, TWIST_RUN_M, false)?;
            let change = (slopes[j]? - slopes[i]?).abs() / p.run(i, j);
            Some((p.line[i].distance, change))
        })
        .filter(|(_, twist)| *twist > MAX_TWIST_PER_M)
        .max_by(|a, b| a.1.total_cmp(&b.1))
}

/// The least clearance between the pit lane and a road above or below it:
/// `(distance along the pit lane, gap in metres)`.
fn least_clearance(pit: &[AiPoint], road: &RoadSurface) -> Option<(f32, f64)> {
    // Every road layer straight above or below each pit point, ignoring the road it merges onto.
    pit.iter()
        .flat_map(|p| {
            road.heights_at(p.position.x, p.position.z)
                .into_iter()
                .map(move |h| (p.distance, (h - p.position.y).abs()))
        })
        .filter(|(_, gap)| (SAME_LEVEL_M..MIN_CLEARANCE_M).contains(gap))
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// The warning for a steep grade.
fn warn_grade(at: f32, grade: f64) -> Finding {
    Finding::warning(
        FAST_LANE,
        format!(
            "the road climbs or drops {:.0}% near {at:.0} m (over {:.0}% is hard to drive)",
            grade * 100.0,
            MAX_GRADE * 100.0
        ),
    )
}

/// The warning for a tight crest.
fn warn_crest(at: f32, radius: f64) -> Finding {
    Finding::warning(
        FAST_LANE,
        format!(
            "a crest near {at:.0} m has a {radius:.0} m vertical radius (under {MIN_CREST_RADIUS_M:.0} m, cars go light)"
        ),
    )
}

/// The warning for a fast-changing banking.
fn warn_twist(at: f32, twist: f64) -> Finding {
    Finding::warning(
        FAST_LANE,
        format!(
            "the banking changes {:.1}% per metre near {at:.0} m (over {:.0}% per metre twists the car)",
            twist * 100.0,
            MAX_TWIST_PER_M * 100.0
        ),
    )
}

/// The warning for a low crossover.
fn warn_clearance(at: f32, gap: f64) -> Finding {
    Finding::warning(
        PIT_LANE,
        format!(
            "the pit lane passes {gap:.1} m from the road above or below near {at:.0} m (at least {MIN_CLEARANCE_M} m is needed)"
        ),
    )
}

#[cfg(test)]
mod tests;
