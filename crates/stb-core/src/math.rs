//! Minimal 3D vector maths for track geometry. Units are metres; Y is up.

use std::ops::{Add, Mul, Neg, Sub};

/// A 3D vector or point in metres, X/Z on the ground and Y up.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3 {
    /// X, metres.
    pub x: f64,
    /// Y (up), metres.
    pub y: f64,
    /// Z, metres.
    pub z: f64,
}

/// World up.
pub const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);

impl Vec3 {
    /// A vector from its components.
    #[must_use]
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// Dot product.
    #[must_use]
    pub fn dot(self, o: Self) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    /// Cross product (right-handed).
    #[must_use]
    pub fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    /// Length.
    #[must_use]
    pub fn length(self) -> f64 {
        self.dot(self).sqrt()
    }

    /// The unit vector in the same direction, or zero for a zero vector.
    #[must_use]
    pub fn normalized(self) -> Self {
        // Avoid dividing by zero for degenerate input.
        let len = self.length();
        if len > 0.0 {
            self * (1.0 / len)
        } else {
            Self::default()
        }
    }

    /// Linear interpolation: `self` at `t = 0`, `o` at `t = 1`.
    #[must_use]
    pub fn lerp(self, o: Self, t: f64) -> Self {
        self + (o - self) * t
    }

    /// The components as `f32`, the precision file formats store.
    #[must_use]
    pub fn to_f32(self) -> [f32; 3] {
        [self.x as f32, self.y as f32, self.z as f32]
    }
}

impl Add for Vec3 {
    type Output = Self;
    /// Component-wise sum.
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl Sub for Vec3 {
    type Output = Self;
    /// Component-wise difference.
    fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl Mul<f64> for Vec3 {
    type Output = Self;
    /// Scales every component.
    fn mul(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }
}

impl Neg for Vec3 {
    type Output = Self;
    /// Reverses the direction.
    fn neg(self) -> Self {
        self * -1.0
    }
}

#[cfg(test)]
mod tests;
