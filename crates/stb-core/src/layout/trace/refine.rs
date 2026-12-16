//! Moving a traced layout onto the traced path. With every piece's heading and turn
//! fixed, where any point of the layout lands is linear in the start position, the
//! straights' lengths and the corners' radii. So one linear least-squares solve finds
//! the lengths and radii that put the layout closest to the path all the way round,
//! instead of letting small heading errors add up along the lap. A closed trace also
//! asks, much more strongly, that the lap ends where it starts.

use super::curve::Path;
use super::segment::Piece;

/// At most about this many path points are compared with the layout (every second
/// point on a lap up to 4 km), which bounds the solve's work on long tracks.
const MAX_COMPARED_POINTS: usize = 2000;
/// How strongly a length or radius keeps its first estimate, per square metre of change,
/// against one square metre of distance from the path at one compared point.
const STIFFNESS: f64 = 0.05;
/// How strongly a closed lap's end is held on its start, against one compared point.
const CLOSURE_WEIGHT: f64 = 1.0e4;
/// How strongly a size the solve pushed past its limit is held at that limit when the
/// solve is run again, against one compared point.
const PIN_WEIGHT: f64 = 1.0e6;
/// Most times the solve is run again with sizes held at their limits.
const PIN_ROUNDS: usize = 4;

/// Where a piece's end lies from its start, per metre of its size (a straight's length
/// or a corner's radius), after a fraction `f` of it, given its start heading.
fn reach(piece: &Piece, heading: f64, f: f64) -> (f64, f64) {
    if piece.is_straight() {
        return (f * heading.cos(), f * heading.sin());
    }
    // A constant-radius arc turning `a` (positive left) from `heading`.
    let a = piece.turn_rad * f;
    let sign = piece.turn_rad.signum();
    (
        sign * ((heading + a).sin() - heading.sin()),
        sign * (heading.cos() - (heading + a).cos()),
    )
}

/// A piece's size: a straight's length or a corner's radius, metres.
fn size_of(piece: &Piece) -> f64 {
    if piece.is_straight() {
        piece.length_m
    } else {
        piece.radius_m()
    }
}

/// Solves the symmetric positive-definite system `m x = b` by Cholesky; `None` if it is not.
pub(super) fn solve(mut m: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    // Step 1: factor m = L Lᵀ in place (L in the lower triangle).
    for j in 0..n {
        let d = m[j][j] - (0..j).map(|k| m[j][k] * m[j][k]).sum::<f64>();
        if d <= 0.0 || !d.is_finite() {
            return None;
        }
        m[j][j] = d.sqrt();
        for i in j + 1..n {
            m[i][j] = (m[i][j] - (0..j).map(|k| m[i][k] * m[j][k]).sum::<f64>()) / m[j][j];
        }
    }
    // Step 2: forward then back substitution.
    for i in 0..n {
        b[i] = (b[i] - (0..i).map(|k| m[i][k] * b[k]).sum::<f64>()) / m[i][i];
    }
    for i in (0..n).rev() {
        b[i] = (b[i] - (i + 1..n).map(|k| m[k][i] * b[k]).sum::<f64>()) / m[i][i];
    }
    Some(b)
}

/// The normal equations being summed: `m` and `rhs` for unknowns (x, y, size per piece).
#[derive(Clone)]
struct Normal {
    /// The matrix Σ w aᵀa.
    m: Vec<Vec<f64>>,
    /// The right-hand side Σ w aᵀ target.
    rhs: Vec<f64>,
}

impl Normal {
    /// Adds one residual row `a · unknowns ≈ target` with weight `w`.
    fn add(&mut self, a: &[(usize, f64)], target: f64, w: f64) {
        for &(i, ai) in a {
            self.rhs[i] += w * ai * target;
            for &(j, aj) in a {
                self.m[i][j] += w * ai * aj;
            }
        }
    }
}

/// The rows for the layout's point after fraction `f` of piece `k`, one per axis, as
/// (unknown, coefficient) lists: the start, every whole piece before `k`, and part of `k`.
fn rows_at(pieces: &[Piece], headings: &[f64], k: usize, f: f64) -> [Vec<(usize, f64)>; 2] {
    let mut rows = [vec![(0, 1.0)], vec![(1, 1.0)]];
    for (m, piece) in pieces.iter().enumerate().take(k + 1) {
        let r = reach(piece, headings[m], if m == k { f } else { 1.0 });
        rows[0].push((2 + m, r.0));
        rows[1].push((2 + m, r.1));
    }
    rows
}

/// The normal equations that pull the layout onto the path: each piece's own points,
/// each size kept near its estimate, and (closed) the lap's end held on its start.
fn gather(path: &Path, pieces: &[Piece], closed: bool) -> Normal {
    let n = 2 + pieces.len();
    let headings: Vec<f64> = pieces.iter().map(|p| p.heading_rad).collect();
    // A closed path's last point is its first, so its indices wrap one short of its length.
    let loop_points = path.points.len() - 1;
    let point = |i: usize| path.points[if closed { i % loop_points } else { i }];
    let stride = path.points.len().div_ceil(MAX_COMPARED_POINTS).max(1);
    let mut normal = Normal {
        m: vec![vec![0.0; n]; n],
        rhs: vec![0.0; n],
    };
    // Step 1: each piece's own points pull the layout onto the path.
    for (k, piece) in pieces.iter().enumerate() {
        let count = (piece.length_m / path.step_m).round() as usize;
        for j in (0..count).step_by(stride) {
            let at = point(piece.start + j);
            let rows = rows_at(pieces, &headings, k, j as f64 / count as f64);
            normal.add(&rows[0], at.0, 1.0);
            normal.add(&rows[1], at.1, 1.0);
        }
    }
    // Step 2: sizes stay near their estimates; a lap's end stays on its start.
    for (k, piece) in pieces.iter().enumerate() {
        normal.add(&[(2 + k, 1.0)], size_of(piece), STIFFNESS);
    }
    if closed {
        let [mut x, mut y] = rows_at(pieces, &headings, pieces.len() - 1, 1.0);
        x.retain(|&(i, _)| i != 0);
        y.retain(|&(i, _)| i != 1);
        normal.add(&x, 0.0, CLOSURE_WEIGHT);
        normal.add(&y, 0.0, CLOSURE_WEIGHT);
    }
    normal
}

/// Solves `normal` with every size inside its `(lowest, highest)` bound: a size the
/// solve pushes past a bound is held there and the rest solved again, so the others
/// make up for it instead of everything after it shifting. `None` if a solve fails.
fn solve_within(normal: &Normal, bounds: &[(f64, f64)]) -> Option<Vec<f64>> {
    let mut pinned: Vec<Option<f64>> = vec![None; bounds.len()];
    let mut solution = Vec::new();
    for _ in 0..PIN_ROUNDS {
        // Step 1: solve with the held sizes pinned hard at their bounds.
        let mut held = normal.clone();
        for (k, pin) in pinned.iter().enumerate() {
            if let Some(at) = pin {
                held.add(&[(2 + k, 1.0)], *at, PIN_WEIGHT);
            }
        }
        solution = solve(held.m, held.rhs)?;
        // Step 2: hold any size now past a bound; stop when none is.
        let mut more = false;
        for (k, &(low, high)) in bounds.iter().enumerate() {
            let size = solution[2 + k];
            if pinned[k].is_none() && !(low..=high).contains(&size) {
                pinned[k] = Some(size.clamp(low, high));
                more = true;
            }
        }
        if !more {
            break;
        }
    }
    // Step 3: whatever is still past a bound is put on it.
    for (k, &(low, high)) in bounds.iter().enumerate() {
        solution[2 + k] = solution[2 + k].clamp(low, high);
    }
    Some(solution)
}

/// Refits the pieces' lengths (and radii) and the start position to the path, keeping
/// each piece's size (a straight's length or a corner's radius) within `bounds`. Each
/// piece's turn and heading are kept. Returns the new start position, or `None` when
/// the equations cannot be solved, leaving the pieces as they were.
pub(super) fn refine(
    path: &Path,
    pieces: &mut [Piece],
    bounds: &[(f64, f64)],
    closed: bool,
) -> Option<(f64, f64)> {
    // Step 1: the equations, solved within the bounds.
    let solution = solve_within(&gather(path, pieces, closed), bounds)?;
    // Step 2: each piece's new length from its size.
    for (piece, &size) in pieces.iter_mut().zip(&solution[2..]) {
        piece.length_m = if piece.is_straight() {
            size
        } else {
            size * piece.turn_rad.abs()
        };
    }
    Some((solution[0], solution[1]))
}

#[cfg(test)]
mod tests;
