//! Axis-aligned boxes in f64 world space, used to size chunks.

use crate::handoff::WorldTransform;
use crate::manifest::{LocalPos, WorldPos};

/// A world-space box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    /// Smallest corner.
    pub min: WorldPos,
    /// Largest corner.
    pub max: WorldPos,
}

impl Aabb {
    /// The box of an object-space box `[min, max]` moved by `position`.
    #[must_use]
    pub fn translated(min: LocalPos, max: LocalPos, position: WorldPos) -> Self {
        // Add the f64 position to each f32 corner component.
        Self {
            min: std::array::from_fn(|a| position[a] + f64::from(min[a])),
            max: std::array::from_fn(|a| position[a] + f64::from(max[a])),
        }
    }

    /// The box around an object-space box `[min, max]` after a world transform.
    #[must_use]
    pub fn transformed(min: LocalPos, max: LocalPos, t: &WorldTransform) -> Self {
        // Move all eight corners through the 3x4 matrix and take their extent.
        let mut out = Self {
            min: [f64::INFINITY; 3],
            max: [f64::NEG_INFINITY; 3],
        };
        for corner in 0..8 {
            let p: [f64; 3] = std::array::from_fn(|a| {
                f64::from(if corner >> a & 1 == 1 { max[a] } else { min[a] })
            });
            // Row r of the matrix is [bx.r, by.r, bz.r, o.r].
            let moved: WorldPos = std::array::from_fn(|r| {
                t[r * 4] * p[0] + t[r * 4 + 1] * p[1] + t[r * 4 + 2] * p[2] + t[r * 4 + 3]
            });
            out = out.union(&Self {
                min: moved,
                max: moved,
            });
        }
        out
    }

    /// The smallest box holding both.
    #[must_use]
    pub fn union(&self, other: &Self) -> Self {
        Self {
            min: std::array::from_fn(|a| self.min[a].min(other.min[a])),
            max: std::array::from_fn(|a| self.max[a].max(other.max[a])),
        }
    }

    /// Height of the middle of the box.
    #[must_use]
    pub fn mid_y(&self) -> f64 {
        f64::midpoint(self.min[1], self.max[1])
    }

    /// The box relative to `origin`, as the float32 chunk-local corners.
    #[must_use]
    pub fn local(&self, origin: WorldPos) -> (LocalPos, LocalPos) {
        // Subtract in f64, then narrow, so the result keeps millimetres far from the origin.
        (
            std::array::from_fn(|a| (self.min[a] - origin[a]) as f32),
            std::array::from_fn(|a| (self.max[a] - origin[a]) as f32),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translated_adds_the_f64_position_to_each_corner() {
        let b = Aabb::translated([-1.0, 0.0, -2.0], [1.0, 3.0, 2.0], [1e6, 10.0, -1e6]);
        assert_eq!(b.min, [1e6 - 1.0, 10.0, -1e6 - 2.0]);
        assert_eq!(b.max, [1e6 + 1.0, 13.0, -1e6 + 2.0]);
    }

    #[test]
    fn transformed_follows_a_quarter_turn_about_y_and_a_move() {
        // Basis: x -> -z, y -> y, z -> x (a quarter turn), origin (5, 0, 0).
        let t = [0.0, 0.0, 1.0, 5.0, 0.0, 1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0];
        let b = Aabb::transformed([0.0, 0.0, 0.0], [2.0, 1.0, 4.0], &t);
        assert_eq!(b.min, [5.0, 0.0, -2.0]);
        assert_eq!(b.max, [9.0, 1.0, 0.0]);
    }

    #[test]
    fn union_mid_y_and_local_combine_and_rebase() {
        let a = Aabb {
            min: [0.0, 0.0, 0.0],
            max: [1.0, 2.0, 1.0],
        };
        let b = Aabb {
            min: [-1.0, 1.0, 0.0],
            max: [0.5, 6.0, 3.0],
        };
        let u = a.union(&b);
        assert_eq!((u.min, u.max), ([-1.0, 0.0, 0.0], [1.0, 6.0, 3.0]));
        assert!((u.mid_y() - 3.0).abs() < 1e-12);
        let (lo, hi) = u.local([1.0, 3.0, 1.0]);
        assert_eq!((lo, hi), ([-2.0, -3.0, -1.0], [0.0, 3.0, 2.0]));
    }
}
