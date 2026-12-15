//! Symmetric banded linear systems, as used by the path solver (LINE-2).
//! A port of the web app's `core/line/banded-solve.ts`.
// Linear algebra reads best in its own notation (A x = b, L D Lᵀ, rows i, j, k), as in the web app.
#![allow(clippy::many_single_char_names, clippy::needless_range_loop)]

/// A symmetric matrix with nonzeros only near its diagonal.
///
/// `bands[k][i]` is entry `(i, i + k)`; entries below the diagonal mirror it.
/// Entries past the matrix's edge are unused.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Banded {
    /// The main diagonal and the diagonals above it, nearest first.
    pub bands: Vec<Vec<f64>>,
}

impl Banded {
    /// An all-zero `n` × `n` matrix with `width` diagonals above the main one.
    pub fn zero(n: usize, width: usize) -> Self {
        Self {
            bands: vec![vec![0.0; n]; width + 1],
        }
    }

    /// Number of diagonals above the main one.
    pub fn width(&self) -> usize {
        self.bands.len() - 1
    }

    /// Entry `(i, k)`, 0 outside the bands.
    pub fn entry(&self, i: usize, k: usize) -> f64 {
        // The matrix is symmetric, so read the upper triangle.
        self.bands
            .get(i.abs_diff(k))
            .and_then(|band| band.get(i.min(k)))
            .copied()
            .unwrap_or(0.0)
    }

    /// Adds `v` to entry `(i, k)` and its mirror (one stored entry); `k` must be within the band of `i`.
    pub fn add(&mut self, i: usize, k: usize, v: f64) {
        // Only the upper triangle is stored.
        self.bands[i.abs_diff(k)][i.min(k)] += v;
    }

    /// Solves `A x = b` for this symmetric positive definite matrix, by `LDLᵀ` factorisation.
    ///
    /// Runs in time linear in the number of rows, so it is cheap enough to call many times per edit.
    pub fn solve(&self, b: &[f64]) -> Vec<f64> {
        // Step 1: factor into L (unit lower, banded) and D.
        let (l, d) = self.factor();
        let (n, w) = (b.len(), self.width());
        let at = |i: usize, k: usize| lower(&l, w, i, k);
        // Step 2: forward substitution through L.
        let mut z = vec![0.0; n];
        for i in 0..n {
            let mut sum = b[i];
            for m in i.saturating_sub(w)..i {
                sum -= at(i, i - m) * z[m];
            }
            z[i] = sum;
        }
        // Step 3: divide by D, then back substitution through Lᵀ.
        let mut x = vec![0.0; n];
        for i in (0..n).rev() {
            let mut sum = z[i] / d[i];
            for m in i + 1..=(i + w).min(n - 1) {
                sum -= at(m, m - i) * x[m];
            }
            x[i] = sum;
        }
        x
    }

    /// The `LDLᵀ` factors: `L[i][i − k]` held flat at `l[i·w + k − 1]`, and `D`.
    fn factor(&self) -> (Vec<f64>, Vec<f64>) {
        let (n, w) = (self.bands[0].len(), self.width());
        let mut d = vec![0.0; n];
        let mut l = vec![0.0; n * w.max(1)];
        for i in 0..n {
            // L[i][j] = (A[i][j] − Σ_m L[i][m] D[m] L[j][m]) / D[j], over m < j within the band.
            for k in (1..=w.min(i)).rev() {
                let j = i - k;
                let mut sum = self.bands[k][j];
                for m in i.saturating_sub(w)..j {
                    sum -= lower(&l, w, i, i - m) * d[m] * lower(&l, w, j, j - m);
                }
                l[i * w + k - 1] = sum / d[j];
            }
            // D[i] = A[i][i] − Σ_m L[i][m]² D[m].
            let mut diag = self.bands[0][i];
            for m in i.saturating_sub(w)..i {
                diag -= lower(&l, w, i, i - m).powi(2) * d[m];
            }
            d[i] = diag;
        }
        (l, d)
    }
}

/// `L[i][i − k]` from the flat factor, with the unit diagonal at `k = 0`.
fn lower(l: &[f64], w: usize, i: usize, k: usize) -> f64 {
    if k == 0 { 1.0 } else { l[i * w + k - 1] }
}

#[cfg(test)]
mod tests;
