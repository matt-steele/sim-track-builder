//! Heights inside the areas: a membrane (Laplace) solve with the outside of the
//! union of areas held at the outline heights (design, "Interior").
//!
//! The discrete Laplacian uses cotangent weights. On a Delaunay triangulation every
//! interior edge's weight is non-negative, which gives the two properties the design
//! asks for: a plane on the boundary is reproduced exactly inside (so default heights
//! carry the baseline's slope straight across), and no interior height goes above
//! the highest boundary height or below the lowest (no overshoot). The system is
//! symmetric positive definite, so it is solved by conjugate gradients.

use std::collections::BTreeMap;

use super::footprint::GroundMesh;
use super::outline::GroundVertex;

/// The solve stops once the residual is this small relative to the right-hand side.
pub const SOLVER_TOLERANCE: f64 = 1e-12;
/// Most conjugate-gradient steps per solve, which bounds the time a solve can take.
pub const MAX_ITERATIONS: usize = 20_000;

/// The cotangent of the angle at `o` in triangle `o a b`.
fn cot_at(o: GroundVertex, a: GroundVertex, b: GroundVertex) -> f64 {
    let (ux, uy) = (a.x - o.x, a.y - o.y);
    let (vx, vy) = (b.x - o.x, b.y - o.y);
    let cross = (ux * vy - uy * vx).abs();
    if cross > 0.0 {
        (ux * vx + uy * vy) / cross
    } else {
        0.0
    }
}

/// The linear system for the free (unfixed) vertices.
struct System {
    /// Per vertex, its neighbours and the edge weights to them (never negative).
    neighbours: Vec<Vec<(usize, f64)>>,
    /// Per vertex, the sum of its edge weights.
    diagonal: Vec<f64>,
    /// Whether each vertex is solved for (free and connected).
    free: Vec<bool>,
}

impl System {
    /// The system for `mesh`: cotangent weights summed per edge, negatives clamped to 0.
    fn new(mesh: &GroundMesh) -> Self {
        let count = mesh.vertices.len();
        let corners = &mesh.vertices;
        let mut weights: Vec<BTreeMap<usize, f64>> = vec![BTreeMap::new(); count];
        for tri in &mesh.triangles {
            for k in 0..3 {
                // Each corner's cotangent weighs the edge opposite it, half from each side.
                let (apex, from, to) = (tri[k], tri[(k + 1) % 3], tri[(k + 2) % 3]);
                let weight = cot_at(corners[apex], corners[from], corners[to]) / 2.0;
                *weights[from].entry(to).or_default() += weight;
                *weights[to].entry(from).or_default() += weight;
            }
        }
        let neighbours: Vec<Vec<(usize, f64)>> = weights
            .into_iter()
            .map(|m| m.into_iter().map(|(j, w)| (j, w.max(0.0))).collect())
            .collect();
        let diagonal: Vec<f64> = neighbours
            .iter()
            .map(|l| l.iter().map(|e| e.1).sum())
            .collect();
        let free = (0..count)
            .map(|i| !mesh.fixed[i] && diagonal[i] > 0.0)
            .collect();
        Self {
            neighbours,
            diagonal,
            free,
        }
    }

    /// `A x` over the free vertices (zero elsewhere).
    fn apply(&self, x: &[f64], out: &mut [f64]) {
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = if self.free[i] {
                let pull: f64 = self.neighbours[i]
                    .iter()
                    .filter(|(j, _)| self.free[*j])
                    .map(|&(j, w)| w * x[j])
                    .sum();
                self.diagonal[i] * x[i] - pull
            } else {
                0.0
            };
        }
    }

    /// The right-hand side: each free vertex's pull from its fixed neighbours.
    fn rhs(&self, heights: &[f64]) -> Vec<f64> {
        (0..heights.len())
            .map(|i| {
                if !self.free[i] {
                    return 0.0;
                }
                self.neighbours[i]
                    .iter()
                    .filter(|(j, _)| !self.free[*j])
                    .map(|&(j, w)| w * heights[j])
                    .sum()
            })
            .collect()
    }
}

/// Dot product of two vectors.
fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Solves `A x = b` by conjugate gradients with a Jacobi preconditioner, starting from
/// `solution` (which holds `x` on return). Returns the number of steps taken.
fn conjugate_gradient(system: &System, rhs: &[f64], solution: &mut [f64]) -> usize {
    let count = solution.len();
    let precondition = |r: &[f64]| -> Vec<f64> {
        (0..count)
            .map(|i| {
                if system.free[i] {
                    r[i] / system.diagonal[i]
                } else {
                    0.0
                }
            })
            .collect()
    };
    let mut product = vec![0.0; count];
    system.apply(solution, &mut product);
    let mut residual: Vec<f64> = (0..count).map(|i| rhs[i] - product[i]).collect();
    let mut direction = precondition(&residual);
    let mut rho = dot(&residual, &direction);
    let limit = SOLVER_TOLERANCE * dot(rhs, rhs).sqrt().max(1.0);
    for step in 0..MAX_ITERATIONS {
        if dot(&residual, &residual).sqrt() <= limit {
            return step;
        }
        // Step along the direction as far as minimises the error.
        system.apply(&direction, &mut product);
        let alpha = rho / dot(&direction, &product);
        for i in 0..count {
            solution[i] += alpha * direction[i];
            residual[i] -= alpha * product[i];
        }
        // The next direction is conjugate to the ones before.
        let preconditioned = precondition(&residual);
        let next = dot(&residual, &preconditioned);
        let beta = next / rho;
        rho = next;
        for i in 0..count {
            direction[i] = preconditioned[i] + beta * direction[i];
        }
    }
    MAX_ITERATIONS
}

/// Sets every free vertex's height in `mesh` from the membrane solve. Fixed vertices
/// keep their heights. Returns the number of solver steps taken.
pub fn solve_heights(mesh: &mut GroundMesh) -> usize {
    let system = System::new(mesh);
    let heights: Vec<f64> = mesh.vertices.iter().map(|v| v.height_m).collect();
    // Start free vertices at the mean of the fixed ones: a good guess, and exact for
    // any free patch that touches no fixed vertex (it stays level).
    let fixed: Vec<f64> = (0..heights.len())
        .filter(|&i| !system.free[i])
        .map(|i| heights[i])
        .collect();
    let start = if fixed.is_empty() {
        0.0
    } else {
        fixed.iter().sum::<f64>() / fixed.len() as f64
    };
    let mut x: Vec<f64> = (0..heights.len())
        .map(|i| if system.free[i] { start } else { 0.0 })
        .collect();
    let b = system.rhs(&heights);
    let steps = conjugate_gradient(&system, &b, &mut x);
    for (i, v) in mesh.vertices.iter_mut().enumerate() {
        if system.free[i] {
            v.height_m = x[i];
        }
    }
    steps
}

#[cfg(test)]
mod tests;
