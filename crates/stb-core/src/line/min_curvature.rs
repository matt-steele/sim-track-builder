//! Minimum-curvature line over a stretch of track, kept inside the usable width (LINE-1, TRK-5).
//!
//! Each row `j` sits on the centreline at `C_j` with left normal `n_j`, and the line
//! passes through `P_j = C_j + o_j n_j`. The line's bend at row `j` is close to its
//! second difference `P_(j−1) − 2 P_j + P_(j+1)`, which is linear in the offsets `o`.
//! Summing its square gives a quadratic with a five-band matrix, solved with the
//! usable width as bounds by a primal-dual active-set loop.
//! A port of the web app's `core/line/min-curvature.ts`.
// Linear algebra reads best in its own notation (A x = b, L D Lᵀ, rows i, j, k), as in the web app.
#![allow(clippy::many_single_char_names, clippy::needless_range_loop)]

use super::banded::Banded;

/// The stretch to optimise, one entry per row in every vector.
#[derive(Debug, Clone, Default)]
pub(super) struct CurvatureProblem {
    /// Centreline east positions, metres.
    pub cx: Vec<f64>,
    /// Centreline north positions, metres.
    pub cy: Vec<f64>,
    /// Left normal, east part.
    pub nx: Vec<f64>,
    /// Left normal, north part.
    pub ny: Vec<f64>,
    /// Largest allowed offset either way, metres.
    pub bound: Vec<f64>,
    /// Starting offsets, metres. The first two and last two rows stay exactly as given.
    pub start: Vec<f64>,
    /// Weight of the bend at each row; empty for 1 everywhere. The path solver passes
    /// 1 / (row spacing along the line)², which turns the second difference into true curvature.
    pub weight: Vec<f64>,
    /// Rows the line must pass through, at the offset given (LINE-2, LINE-3); empty for none.
    pub pins: Vec<Option<f64>>,
}

/// Most active-set rounds before settling for the current answer.
const MAX_ROUNDS: usize = 15;
/// Times a row may switch between free and bound before it stays bound, so the loop cannot cycle.
const MAX_FLIPS: u8 = 6;
/// Tiny diagonal weight that keeps the system strictly positive definite.
const RIDGE: f64 = 1e-9;
/// A free row may pass its bound by this much, metres, before it is pinned there.
const BOUND_SLACK_M: f64 = 1e-6;
/// A bound row is freed only when its gradient pushes inward by more than this.
const FREE_PUSH: f64 = 1e-7;
/// Rows held at each end of the stretch.
const END_ROWS: usize = 2;
/// Band width of the quadratic: the bend at a row couples rows two apart.
const BAND_WIDTH: usize = 2;

impl CurvatureProblem {
    /// Number of rows.
    fn len(&self) -> usize {
        self.cx.len()
    }

    /// The pin at row `i`, if any.
    fn pin(&self, i: usize) -> Option<f64> {
        self.pins.get(i).copied().flatten()
    }

    /// The bend at row `j` (1 to n − 2): vector weights on rows j−1, j, j+1 and a constant, scaled by the row weight.
    fn bend_at(&self, j: usize) -> ([[f64; 2]; 3], [f64; 2]) {
        // P_(j−1) − 2 P_j + P_(j+1), with P = C + o n.
        let s = self.weight.get(j).copied().unwrap_or(1.0);
        let c = [
            s * (self.cx[j - 1] - 2.0 * self.cx[j] + self.cx[j + 1]),
            s * (self.cy[j - 1] - 2.0 * self.cy[j] + self.cy[j + 1]),
        ];
        let w = [
            [s * self.nx[j - 1], s * self.ny[j - 1]],
            [-2.0 * s * self.nx[j], -2.0 * s * self.ny[j]],
            [s * self.nx[j + 1], s * self.ny[j + 1]],
        ];
        (w, c)
    }

    /// The banded matrix H and vector g of the quadratic ½ oᵀ H o + gᵀ o: the total bend squared.
    fn assemble(&self) -> (Banded, Vec<f64>) {
        // Every inner row adds |c + Σ w_k o_(j−1+k)|²: each pairwise dot goes into H, each dot with c into g.
        let n = self.len();
        let (mut h, mut g) = (Banded::zero(n, BAND_WIDTH), vec![0.0; n]);
        for j in 1..n - 1 {
            let (w, c) = self.bend_at(j);
            for a in 0..3 {
                g[j - 1 + a] += w[a][0] * c[0] + w[a][1] * c[1];
                for b in a..3 {
                    h.add(j - 1 + a, j - 1 + b, w[a][0] * w[b][0] + w[a][1] * w[b][1]);
                }
            }
        }
        (h, g)
    }
}

/// Solves the quadratic with some rows held at fixed values.
fn solve_with_fixed(h: &Banded, g: &[f64], fixed: &[Option<f64>]) -> Vec<f64> {
    // Fixed rows become identity rows; their known values move to the right-hand side of free rows.
    let (n, width) = (g.len(), h.width());
    let mut m = Banded::zero(n, width);
    let mut rhs = vec![0.0; n];
    for i in 0..n {
        if let Some(value) = fixed[i] {
            m.bands[0][i] = 1.0;
            rhs[i] = value;
            continue;
        }
        m.bands[0][i] = h.bands[0][i] + RIDGE;
        rhs[i] = -g[i];
        // Below the diagonal only fixed neighbours matter; above it, free ones fill the band.
        for k in i.saturating_sub(width)..i {
            if let Some(value) = fixed[k] {
                rhs[i] -= h.bands[i - k][k] * value;
            }
        }
        for k in i + 1..=(i + width).min(n - 1) {
            match fixed[k] {
                Some(value) => rhs[i] -= h.bands[k - i][i] * value,
                None => m.bands[k - i][i] = h.bands[k - i][i],
            }
        }
    }
    m.solve(&rhs)
}

/// One row of the gradient H x + g of the quadratic.
fn gradient_at(h: &Banded, g: &[f64], x: &[f64], i: usize) -> f64 {
    // Sum the row's band entries times the neighbouring offsets.
    let width = h.width();
    let mut sum = g[i];
    for k in i.saturating_sub(width)..=(i + width).min(x.len() - 1) {
        sum += h.entry(i, k) * x[k];
    }
    sum
}

/// One primal-dual active-set round (Hintermüller, Ito and Kunisch 2002).
///
/// Every free row past its bound is pinned there, and every bound row whose gradient
/// pushes back inward is freed. A row that has flipped too often stays pinned.
/// Returns true when nothing changed (the answer is optimal).
fn update_active_set(
    p: &CurvatureProblem,
    fixed: &mut [Option<f64>],
    flips: &mut [u8],
    x: &[f64],
    grad_at: impl Fn(usize) -> f64,
) -> bool {
    let n = x.len();
    let mut changed = false;
    for i in END_ROWS..n.saturating_sub(END_ROWS) {
        if p.pin(i).is_some() {
            continue;
        }
        match fixed[i] {
            // Step 1: a free row past its bound is pinned at it.
            None => {
                if x[i].abs() <= p.bound[i] + BOUND_SLACK_M {
                    continue;
                }
                fixed[i] = Some(x[i].signum() * p.bound[i]);
            }
            // Step 2: a bound row that wants to move inward is freed, unless it keeps flipping.
            Some(value) => {
                let push = if value > 0.0 { grad_at(i) } else { -grad_at(i) };
                if push <= FREE_PUSH || flips[i] >= MAX_FLIPS {
                    continue;
                }
                fixed[i] = None;
            }
        }
        flips[i] += 1;
        changed = true;
    }
    !changed
}

/// The offsets with the least total bend, inside the bounds, with both ends held.
///
/// Pinned rows are held where they are and never treated as bounds, so the line
/// always passes through them. Needs at least five rows.
pub(super) fn minimum_curvature(p: &CurvatureProblem) -> Vec<f64> {
    // Step 1: build the quadratic; hold the two end rows at each side and the pins.
    let n = p.len();
    let (h, g) = p.assemble();
    let mut fixed: Vec<Option<f64>> = vec![None; n];
    for i in [0, 1, n - 2, n - 1] {
        fixed[i] = Some(p.start[i]);
    }
    for (i, f) in fixed.iter_mut().enumerate() {
        if let Some(pin) = p.pin(i) {
            *f = Some(pin);
        }
    }
    // Step 2: solve, adjust which rows sit on a bound, and repeat until stable.
    let mut flips = vec![0_u8; n];
    let mut x = solve_with_fixed(&h, &g, &fixed);
    for _ in 0..MAX_ROUNDS {
        let done = update_active_set(p, &mut fixed, &mut flips, &x, |i| {
            gradient_at(&h, &g, &x, i)
        });
        if done {
            break;
        }
        x = solve_with_fixed(&h, &g, &fixed);
    }
    // Step 3: clip any last tiny overshoot so the line never breaks its margin; held rows stay exact.
    x.iter()
        .zip(&fixed)
        .zip(&p.bound)
        .map(|((&o, f), &b)| f.unwrap_or_else(|| o.max(-b).min(b)))
        .collect()
}

#[cfg(test)]
mod tests;
