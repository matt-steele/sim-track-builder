//! Paths that join a layout's open end back to its start (T-014, TRK-12): a corner,
//! a straight and a corner, the shape of a shortest car path between two poses
//! (Dubins' "turn, straight, turn"). Shorter paths with one corner or none are
//! offered too.
//!
//! The corners are the editor's own corner elements, whose curvature is not a
//! constant arc, so each candidate is found numerically from the corners' real end
//! poses: the two turns must add up to the heading change, which leaves one free
//! turn; the straight between them must point at what is left of the gap, which is a
//! one-dimensional root found by scanning that turn and bisecting each sign change.

use std::f64::consts::TAU;

use super::limits::effective_length_m;
use super::place::rotate_pose;
use super::shapes::MAX_TURN_DEG;
use super::spec::{ApexType, CornerSpec, ElementSpec, Pose, StraightSpec, TurnDirection};
use super::table::build_table;

/// Smallest turn a closing corner is built with, degrees; a corner would only be a kink below it.
pub const MIN_CLOSING_TURN_DEG: f64 = 1.0;
/// Step of the scan over the first corner's turn, degrees.
const SCAN_STEP_DEG: f64 = 1.0;
/// Bisection steps once a sign change is bracketed; 1° halved this often is far below a micrometre.
const BISECT_STEPS: usize = 48;
/// Both turn directions, for the four corner pairs.
const DIRECTIONS: [TurnDirection; 2] = [TurnDirection::Left, TurnDirection::Right];

/// One way to join the ends: elements to append, in driving order.
#[derive(Debug, Clone, PartialEq)]
pub struct ClosingPath {
    /// The elements, in driving order (one to three of them).
    pub elements: Vec<ElementSpec>,
    /// Their total length, metres.
    pub length_m: f64,
}

/// How the closing corners are built: their speed and width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CornerStyle {
    /// Corner speed, 0 (fast) to 1 (hairpin); sets the radius.
    pub tightness: f64,
    /// Track width, metres.
    pub width_m: f64,
}

impl CornerStyle {
    /// A constant corner of this style turning `turn_rad` towards `direction`.
    fn corner(self, direction: TurnDirection, turn_rad: f64) -> ElementSpec {
        ElementSpec::Corner(CornerSpec {
            width_m: self.width_m,
            direction,
            tightness: self.tightness,
            turn_deg: turn_rad.to_degrees(),
            radius_change: 0.0,
            width_change: 0.0,
            apex_type: ApexType::Single,
        })
    }

    /// A straight of `length_m` at this style's width.
    fn straight(self, length_m: f64) -> ElementSpec {
        ElementSpec::Straight(StraightSpec {
            width_m: self.width_m,
            length_m: Some(length_m),
        })
    }
}

/// +1 for a left turn, -1 for a right turn (headings grow counter-clockwise).
fn sign(direction: TurnDirection) -> f64 {
    match direction {
        TurnDirection::Left => 1.0,
        TurnDirection::Right => -1.0,
    }
}

/// `to` as seen from `from`: its position in `from`'s frame (x ahead, y left) and the heading change, wrapped to -π..π.
#[must_use]
pub fn relative_pose(from: Pose, to: Pose) -> Pose {
    let local = rotate_pose(
        Pose {
            x: to.x - from.x,
            y: to.y - from.y,
            heading: to.heading - from.heading,
        },
        -from.heading,
    );
    let turn = to.heading - from.heading;
    Pose {
        heading: turn.sin().atan2(turn.cos()),
        ..local
    }
}

/// Where an element ends when it starts at the origin heading east.
fn element_move(element: &ElementSpec) -> Pose {
    build_table(element, Pose::default()).end()
}

/// Whether a turn (radians) is one a closing corner may make.
fn turn_ok(turn_rad: f64) -> bool {
    (MIN_CLOSING_TURN_DEG.to_radians()..=MAX_TURN_DEG.to_radians()).contains(&turn_rad)
}

/// A pair of closing corners: which way each turns.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pair {
    /// The first corner's direction.
    first: TurnDirection,
    /// The second corner's direction.
    second: TurnDirection,
}

/// The straight between a pair's corners for one first turn: its sideways miss and its length.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Fit {
    /// How far left of the straight's line the target is left over, metres; zero at a solution.
    miss_m: f64,
    /// The straight's length, metres (negative means it would run backwards).
    length_m: f64,
    /// The second corner's turn, radians.
    second_rad: f64,
}

impl Pair {
    /// The second turn that makes the heading change `delta` after a first turn of `first_rad`.
    fn second_turn(self, delta: f64, first_rad: f64) -> f64 {
        (sign(self.second) * (delta - sign(self.first) * first_rad)).rem_euclid(TAU)
    }

    /// The straight that joins the corners for a first turn of `first_rad`, or `None`
    /// when the second turn that heading needs is not one a corner can make.
    fn fit(self, target: Pose, style: CornerStyle, first_rad: f64) -> Option<Fit> {
        let second_rad = self.second_turn(target.heading, first_rad);
        if !turn_ok(second_rad) {
            return None;
        }
        // After the first corner, the second corner's own move is turned by its heading.
        let one = element_move(&style.corner(self.first, first_rad));
        let two = rotate_pose(
            element_move(&style.corner(self.second, second_rad)),
            one.heading,
        );
        // What the straight must cover, split along it and across it.
        let (vx, vy) = (target.x - one.x - two.x, target.y - one.y - two.y);
        let (sin, cos) = one.heading.sin_cos();
        Some(Fit {
            miss_m: cos * vy - sin * vx,
            length_m: cos * vx + sin * vy,
            second_rad,
        })
    }

    /// The first turn between `lo` and `hi` (whose misses have opposite signs) where the miss is zero.
    fn bisect(
        self,
        target: Pose,
        style: CornerStyle,
        mut lo: (f64, Fit),
        mut hi: f64,
    ) -> (f64, Fit) {
        for _ in 0..BISECT_STEPS {
            let mid = f64::midpoint(lo.0, hi);
            // Both ends were valid turns and the second turn moves continuously between them.
            let Some(fit) = self.fit(target, style, mid) else {
                break;
            };
            if (fit.miss_m < 0.0) == (lo.1.miss_m < 0.0) {
                lo = (mid, fit);
            } else {
                hi = mid;
            }
        }
        lo
    }

    /// Every corner, straight, corner path of this pair that reaches `target`.
    fn paths(self, target: Pose, style: CornerStyle) -> Vec<ClosingPath> {
        let (step, max) = (SCAN_STEP_DEG.to_radians(), MAX_TURN_DEG.to_radians());
        let mut found = Vec::new();
        let mut last: Option<(f64, Fit)> = None;
        let mut turn = MIN_CLOSING_TURN_DEG.to_radians();
        while turn <= max {
            let here = self.fit(target, style, turn).map(|fit| (turn, fit));
            // A change of sign between two valid turns brackets a solution.
            if let (Some(lo), Some((t, fit))) = (last, here)
                && (lo.1.miss_m < 0.0) != (fit.miss_m < 0.0)
            {
                let (first_rad, root) = self.bisect(target, style, lo, t);
                found.extend(self.path(style, first_rad, root));
            }
            last = here;
            turn += step;
        }
        found
    }

    /// The elements for a solved first turn, or `None` if the straight would run backwards.
    fn path(self, style: CornerStyle, first_rad: f64, fit: Fit) -> Option<ClosingPath> {
        if fit.length_m < 0.0 {
            return None;
        }
        let elements = vec![
            style.corner(self.first, first_rad),
            style.straight(fit.length_m),
            style.corner(self.second, fit.second_rad),
        ];
        Some(ClosingPath::of(without_stub(elements)))
    }
}

/// Drops a straight too short to be an element; the layout's closing tolerance absorbs it.
fn without_stub(elements: Vec<ElementSpec>) -> Vec<ElementSpec> {
    let minimum = super::defaults::MIN_STRAIGHT_LENGTH_M;
    elements
        .into_iter()
        .filter(|e| !matches!(e, ElementSpec::Straight(s) if s.length_m.unwrap_or(0.0) < minimum))
        .collect()
}

impl ClosingPath {
    /// A path of `elements`, measuring its length.
    fn of(elements: Vec<ElementSpec>) -> Self {
        let length_m = elements.iter().map(effective_length_m).sum();
        Self { elements, length_m }
    }
}

/// Paths with one corner or none: a straight, a corner then a straight, or a straight then a corner.
/// They only reach `target` when it happens to lie on them; the caller checks that.
fn short_paths(target: Pose, style: CornerStyle) -> Vec<ClosingPath> {
    let mut found = vec![ClosingPath::of(without_stub(vec![
        style.straight(target.x),
    ]))];
    for direction in DIRECTIONS {
        let turn = (sign(direction) * target.heading).rem_euclid(TAU);
        if !turn_ok(turn) {
            continue;
        }
        let corner = style.corner(direction, turn);
        let moved = element_move(&corner);
        // Corner first: the straight runs along the corner's exit heading.
        let (sin, cos) = moved.heading.sin_cos();
        let after = cos * (target.x - moved.x) + sin * (target.y - moved.y);
        // Straight first: it runs east until the corner's start.
        let before = target.x - moved.x;
        for (elements, length) in [
            (vec![corner.clone(), style.straight(after)], after),
            (vec![style.straight(before), corner.clone()], before),
        ] {
            if length >= 0.0 {
                found.push(ClosingPath::of(without_stub(elements)));
            }
        }
    }
    found
}

/// Every candidate path from the origin (heading east) to `target`, shortest first.
/// Candidates are exact for corner, straight, corner paths; the shorter shapes may
/// miss, so the caller builds each and keeps the first that closes.
#[must_use]
pub fn closing_paths(target: Pose, style: CornerStyle) -> Vec<ClosingPath> {
    let mut found = short_paths(target, style);
    for first in DIRECTIONS {
        for second in DIRECTIONS {
            found.extend(Pair { first, second }.paths(target, style));
        }
    }
    found.retain(|p| !p.elements.is_empty());
    found.sort_by(|a, b| a.length_m.total_cmp(&b.length_m));
    found
}

#[cfg(test)]
mod tests;
