//! The few plan-vector operations placement needs. Plan points are (east, north), metres.

/// A point or vector in the plan view, (east, north), metres.
pub type Point = (f64, f64);

/// `a` + `b`.
#[must_use]
pub fn add(a: Point, b: Point) -> Point {
    (a.0 + b.0, a.1 + b.1)
}

/// `a` - `b`.
#[must_use]
pub fn sub(a: Point, b: Point) -> Point {
    (a.0 - b.0, a.1 - b.1)
}

/// `a` scaled by `k`.
#[must_use]
pub fn scale(a: Point, k: f64) -> Point {
    (a.0 * k, a.1 * k)
}

/// The dot product of `a` and `b`.
#[must_use]
pub fn dot(a: Point, b: Point) -> f64 {
    a.0 * b.0 + a.1 * b.1
}

/// The length of `a`.
#[must_use]
pub fn length(a: Point) -> f64 {
    a.0.hypot(a.1)
}

/// `a` as a unit vector; a zero vector stays zero, so a degenerate road never gives NaN.
#[must_use]
pub fn unit(a: Point) -> Point {
    let n = length(a);
    if n > 0.0 {
        scale(a, 1.0 / n)
    } else {
        (0.0, 0.0)
    }
}

/// `a` turned a quarter turn to the left (counter-clockwise).
#[must_use]
pub fn left_of(a: Point) -> Point {
    (-a.1, a.0)
}

/// The linear blend from `a` (at `t` = 0) to `b` (at `t` = 1).
#[must_use]
pub fn lerp(a: Point, b: Point, t: f64) -> Point {
    add(scale(a, 1.0 - t), scale(b, t))
}

#[cfg(test)]
mod tests;
