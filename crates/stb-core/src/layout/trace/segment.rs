//! Cutting a traced path into straights and constant-radius corners. A path made of
//! straights and arcs has a heading that is a broken line against distance: flat along
//! a straight and sloped by the curvature through an arc. So the heading is cut into runs
//! that each fit a line well (a least-squares fit with a cost per run, which shrugs off
//! clicks a little off the road's centre), each run is read as a straight or a corner,
//! and neighbours that are really one element are merged.

use super::curve::Path;
use crate::layout::MAX_CORNER_RADIUS_M;

/// One element-to-be: where it starts on the path, how long it is and how far it turns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Piece {
    /// Index of its first path point.
    pub start: usize,
    /// Length along the path, metres.
    pub length_m: f64,
    /// Signed turn, radians, positive left; exactly 0 for a straight.
    pub turn_rad: f64,
    /// Heading at its start, radians.
    pub heading_rad: f64,
}

impl Piece {
    /// True for a straight.
    pub fn is_straight(&self) -> bool {
        self.turn_rad == 0.0
    }

    /// Radius of a corner, metres (infinite for a straight).
    pub fn radius_m(&self) -> f64 {
        self.length_m / self.turn_rad.abs()
    }
}

/// How the heading is simplified and read.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct SegmentRules {
    /// Cost of one more run, in squared radians of heading error summed over the points:
    /// higher gives fewer, longer elements.
    pub run_penalty: f64,
    /// Fewest path points in one run.
    pub min_run_points: usize,
    /// A piece turning less than this reads as a straight, radians.
    pub min_corner_turn_rad: f64,
    /// Two corners the same way merge when their radii differ by less than this ratio.
    pub merge_radius_ratio: f64,
    /// A straight shorter than this is folded into its neighbour, metres.
    pub min_straight_m: f64,
}

/// Running sums over the path's headings, so the least-squares line through any run of
/// points (heading against index) and its squared error come in constant time.
struct Sums {
    /// Prefix sums of 1, i, i², θ, θ² and iθ; entry `k` covers points `0..k`.
    prefix: Vec<[f64; 6]>,
}

impl Sums {
    /// The sums for `headings`.
    fn new(headings: &[f64]) -> Self {
        let mut prefix = vec![[0.0; 6]];
        for (i, &h) in headings.iter().enumerate() {
            let x = i as f64;
            let p = prefix[prefix.len() - 1];
            prefix.push([
                p[0] + 1.0,
                p[1] + x,
                p[2] + x * x,
                p[3] + h,
                p[4] + h * h,
                p[5] + x * h,
            ]);
        }
        Self { prefix }
    }

    /// The line `(intercept, slope)` through points `from..to` and its summed squared error.
    fn line(&self, from: usize, to: usize) -> ((f64, f64), f64) {
        // Step 1: the sums over the run.
        let (before, upto) = (self.prefix[from], self.prefix[to]);
        let [count, sx, sxx, sy, syy, sxy] = [0, 1, 2, 3, 4, 5].map(|k| upto[k] - before[k]);
        // Step 2: the least-squares line; a run of one point is flat.
        let spread = count * sxx - sx * sx;
        let slope = if spread > 0.0 {
            (count * sxy - sx * sy) / spread
        } else {
            0.0
        };
        let intercept = (sy - slope * sx) / count;
        // Step 3: the squared error left over, never below 0 from rounding.
        let error = syy - intercept * sy - slope * sxy;
        ((intercept, slope), error.max(0.0))
    }
}

/// Longest run, in path points. A longer straight becomes two runs that are joined again,
/// and the bound keeps the search linear in the path's length on very long tracks.
pub(super) const MAX_RUN_POINTS: usize = 2000;

/// Where the path's heading is best cut into lines: the run starts that minimise the
/// summed squared error of each run's own line plus `penalty` per run (an exact dynamic
/// programme). Runs are at least `min_points` and at most [`MAX_RUN_POINTS`] long. The
/// first start is 0.
pub(super) fn run_starts(headings: &[f64], penalty: f64, min_points: usize) -> Vec<usize> {
    let n = headings.len();
    let sums = Sums::new(headings);
    let min_points = min_points.clamp(1, n);
    // Step 1: best[j] is the least cost of points 0..j, and from[j] where its last run starts.
    let mut best = vec![f64::INFINITY; n + 1];
    let mut from = vec![0; n + 1];
    best[0] = 0.0;
    for j in min_points..=n {
        for i in j.saturating_sub(MAX_RUN_POINTS)..=j - min_points {
            if !best[i].is_finite() {
                continue;
            }
            let cost = best[i] + sums.line(i, j).1 + penalty;
            if cost < best[j] {
                (best[j], from[j]) = (cost, i);
            }
        }
    }
    // Step 2: walk back from the end; a path too short for one run is one run.
    let mut starts = Vec::new();
    let mut j = n;
    while j > 0 && best[j].is_finite() {
        j = from[j];
        starts.push(j);
    }
    if starts.last() != Some(&0) {
        starts.push(0);
    }
    starts.reverse();
    starts
}

/// The heading at each cut between runs (and at both ends): where the lines either side
/// meet, taken halfway between their two values, so neighbouring pieces share it and no
/// heading is lost from one piece to the next.
pub(super) fn cut_headings(headings: &[f64], starts: &[usize]) -> Vec<f64> {
    let sums = Sums::new(headings);
    let n = headings.len();
    let ends: Vec<usize> = starts.iter().skip(1).copied().chain([n]).collect();
    let lines: Vec<(f64, f64)> = starts
        .iter()
        .zip(&ends)
        .map(|(&a, &b)| sums.line(a, b).0)
        .collect();
    let at = |line: (f64, f64), x: f64| line.0 + line.1 * x;
    // The first cut is the first line's start, the last the last line's end.
    let mut cuts = vec![at(lines[0], starts[0] as f64)];
    for k in 1..lines.len() {
        let x = starts[k] as f64 - 0.5;
        cuts.push(0.5 * (at(lines[k - 1], x) + at(lines[k], x)));
    }
    cuts.push(at(lines[lines.len() - 1], (n - 1) as f64));
    cuts
}

/// The runs between `starts` as pieces, each read as a straight or a corner from the
/// headings at its cuts. A straight's small turn is carried into the next corner, so no
/// heading is lost.
pub(super) fn read_pieces(
    path: &Path,
    starts: &[usize],
    cuts: &[f64],
    rules: &SegmentRules,
) -> Vec<Piece> {
    let last = path.points.len() - 1;
    let mut pieces: Vec<Piece> = Vec::with_capacity(starts.len());
    let mut carry = 0.0;
    for (k, &start) in starts.iter().enumerate() {
        // Step 1: the piece's length and turn, plus any turn a straight left behind.
        let end = starts.get(k + 1).copied().unwrap_or(last);
        let length_m = (end - start) as f64 * path.step_m;
        let turn = cuts[k + 1] - cuts[k] + carry;
        // Step 2: almost no turn, or a radius past the widest corner, is a straight.
        let straight =
            turn.abs() < rules.min_corner_turn_rad || length_m / turn.abs() > MAX_CORNER_RADIUS_M;
        carry = if straight { turn } else { 0.0 };
        pieces.push(Piece {
            start,
            length_m,
            turn_rad: if straight { 0.0 } else { turn },
            heading_rad: cuts[k],
        });
    }
    // Step 3: a turn left over at the end goes on the last corner.
    if let Some(last) = pieces.iter_mut().rev().find(|p| !p.is_straight()) {
        last.turn_rad += carry;
    }
    pieces
}

/// True when `b` continues `a` as the same element.
fn same_element(a: &Piece, b: &Piece, rules: &SegmentRules) -> bool {
    match (a.is_straight(), b.is_straight()) {
        (true, true) => true,
        (false, false) => {
            let ratio = a.radius_m().max(b.radius_m()) / a.radius_m().min(b.radius_m());
            a.turn_rad.signum() == b.turn_rad.signum() && ratio < rules.merge_radius_ratio
        }
        _ => false,
    }
}

/// `pieces` with each run of neighbours that are one element joined into one piece.
pub(super) fn join_neighbours(pieces: &[Piece], rules: &SegmentRules) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::with_capacity(pieces.len());
    for piece in pieces {
        // Join the previous piece when they are the same element, else start a new one.
        if let Some(prev) = out
            .last_mut()
            .filter(|prev| same_element(prev, piece, rules))
        {
            prev.length_m += piece.length_m;
            prev.turn_rad += piece.turn_rad;
            continue;
        }
        out.push(*piece);
    }
    out
}

/// `pieces` with neighbours that are one element merged, and straights too short to
/// matter folded into the piece before them (or after, for the first).
pub(super) fn merge_pieces(pieces: &[Piece], rules: &SegmentRules) -> Vec<Piece> {
    // Step 1: join neighbours that are one element.
    let mut out = join_neighbours(pieces, rules);
    // Step 2: fold short straights into a neighbour, keeping the neighbour's turn.
    let mut i = 0;
    while i < out.len() && out.len() > 1 {
        if out[i].is_straight() && out[i].length_m < rules.min_straight_m {
            let short = out.remove(i);
            if i == 0 {
                out[0].start = short.start;
                out[0].heading_rad = short.heading_rad;
                out[0].length_m += short.length_m;
            } else {
                out[i - 1].length_m += short.length_m;
            }
            continue;
        }
        i += 1;
    }
    // Step 3: corners a short straight kept apart may now be one element.
    join_neighbours(&out, rules)
}

/// Sets each piece's start heading from the first piece's and the turns before it, so
/// the headings are exactly the ones the built elements will have.
pub(super) fn chain_headings(pieces: &mut [Piece]) {
    let Some(first) = pieces.first() else {
        return;
    };
    let mut heading = first.heading_rad;
    for piece in pieces {
        piece.heading_rad = heading;
        heading += piece.turn_rad;
    }
}

/// The traced path as pieces, in driving order.
pub(super) fn segment(path: &Path, rules: &SegmentRules) -> Vec<Piece> {
    let starts = run_starts(&path.headings, rules.run_penalty, rules.min_run_points);
    let cuts = cut_headings(&path.headings, &starts);
    merge_pieces(&read_pieces(path, &starts, &cuts, rules), rules)
}

#[cfg(test)]
mod tests;
