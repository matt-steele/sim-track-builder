//! Number formatting shared by every part of the contract document: how many decimals
//! each kind of value keeps, and the small JSON builders that apply them.

use serde::Serialize;
use serde_json::{Value, json};

/// Decimals kept for positions and sizes, metres (0.1 mm).
pub const POSITION_DIGITS: i32 = 4;
/// Decimals kept for distances along the lap, metres (1 mm).
pub const DISTANCE_DIGITS: i32 = 3;
/// Decimals kept for unit vectors.
pub const DIRECTION_DIGITS: i32 = 6;
/// Decimals kept for fractions along an element.
pub const FRACTION_DIGITS: i32 = 6;
/// Decimals kept for the height of a road profile column, metres.
pub const PROFILE_DIGITS: i32 = 5;
/// A value this small counts as zero when deciding whether to write an optional field.
pub const ZERO_EPSILON: f64 = 1e-9;

/// `value` rounded to `digits` decimals.
#[must_use]
pub fn round(value: f64, digits: i32) -> f64 {
    // Scale up, round to a whole number, scale back.
    let scale = 10f64.powi(digits);
    (value * scale).round() / scale
}

/// A JSON triple of `[x, y, z]` rounded to `digits` decimals.
#[must_use]
pub fn vec3(v: [f64; 3], digits: i32) -> Value {
    json!([
        round(v[0], digits),
        round(v[1], digits),
        round(v[2], digits)
    ])
}

/// A JSON triple from a core vector, rounded as a position.
#[must_use]
pub fn point(v: crate::math::Vec3) -> Value {
    vec3([v.x, v.y, v.z], POSITION_DIGITS)
}

/// The serialised name of an enum such as a side or a surface (`left`, `tyreWall`).
///
/// # Panics
/// Never for the plain enums of the core, which always serialise to a string.
#[must_use]
pub fn name_of<T: Serialize>(value: &T) -> Value {
    serde_json::to_value(value).expect("a plain enum serialises")
}

#[cfg(test)]
mod tests;
