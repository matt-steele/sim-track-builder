//! How the land leaves a drivable surface when the road was fitted to the terrain
//! (T-228, under T-226): a **hold** distance where the land keeps the surface edge's own
//! height (a level bench), then a **falloff** over which it slopes to meet the natural
//! ground. A hold and falloff of zero make a cliff at the edge.
//!
//! One [`SeamShape`] is the uniform default; a [`ShapeProfile`] varies it along the lap
//! through the elevation markers' own overrides, blending smoothly between markers.

use serde::{Deserialize, Serialize};

use super::smoothstep;

/// Default hold distance, metres (25 ft).
pub const DEFAULT_HOLD_M: f64 = 7.5;
/// Default falloff distance, metres (25 ft).
pub const DEFAULT_FALLOFF_M: f64 = 7.5;
/// Longest hold or falloff the editor offers, metres (about 300 ft).
pub const MAX_SHAPE_M: f64 = 90.0;

/// How far the land holds a seam's height and how far it then takes to meet the natural
/// ground. Field names are camelCase in a save.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeamShape {
    /// Distance past the surface's edge held at the edge's height, metres.
    pub hold_m: f64,
    /// Distance past the hold over which the land slopes to the natural ground, metres.
    pub falloff_m: f64,
}

impl Default for SeamShape {
    /// The approved defaults: 25 ft held, 25 ft of falloff.
    fn default() -> Self {
        Self {
            hold_m: DEFAULT_HOLD_M,
            falloff_m: DEFAULT_FALLOFF_M,
        }
    }
}

impl SeamShape {
    /// Checks both distances are numbers from 0 to [`MAX_SHAPE_M`].
    ///
    /// # Errors
    /// A message naming the distance that is out of range.
    pub fn check(&self) -> Result<(), String> {
        // Range tests fail for NaN too.
        for (name, value) in [("hold", self.hold_m), ("falloff", self.falloff_m)] {
            if !(0.0..=MAX_SHAPE_M).contains(&value) {
                return Err(format!(
                    "the {name} distance must be between 0 m and {MAX_SHAPE_M} m"
                ));
            }
        }
        Ok(())
    }

    /// How far past the surface's edge the land can differ from the natural ground, metres.
    #[must_use]
    pub fn reach_m(&self) -> f64 {
        self.hold_m + self.falloff_m
    }

    /// How much of the edge's offset the land keeps `distance_m` past the edge: all of it
    /// within the hold, none past the falloff, and an eased slope between (never
    /// rising again, so the bank cannot overhang the road).
    #[must_use]
    pub fn strength(&self, distance_m: f64) -> f64 {
        if distance_m <= self.hold_m {
            1.0
        } else if self.falloff_m > 0.0 {
            1.0 - smoothstep((distance_m - self.hold_m) / self.falloff_m)
        } else {
            0.0
        }
    }

    /// The shape `t` of the way from this one to `other` (eased), `t` from 0 to 1.
    #[must_use]
    pub fn mixed(&self, other: &Self, t: f64) -> Self {
        let k = smoothstep(t);
        Self {
            hold_m: self.hold_m + (other.hold_m - self.hold_m) * k,
            falloff_m: self.falloff_m + (other.falloff_m - self.falloff_m) * k,
        }
    }
}

/// The shape at every place along the lap: the shape at each elevation marker, mixed
/// smoothly between neighbouring markers (a marker with no override has the default).
#[derive(Debug, Clone, PartialEq)]
pub struct ShapeProfile {
    /// The default, used with no markers.
    default: SeamShape,
    /// Each marker's lap distance and shape, in lap order.
    marks: Vec<(f64, SeamShape)>,
    /// Lap (or section) length, metres.
    length_m: f64,
    /// Whether the lap is closed, so the last marker mixes into the first.
    closed: bool,
}

impl ShapeProfile {
    /// A profile over a lap of `length_m` through `marks` (any order).
    #[must_use]
    pub fn new(
        default: SeamShape,
        mut marks: Vec<(f64, SeamShape)>,
        length_m: f64,
        closed: bool,
    ) -> Self {
        marks.sort_by(|a, b| a.0.total_cmp(&b.0));
        Self {
            default,
            marks,
            length_m,
            closed,
        }
    }

    /// Whether every marker has the default shape, so the profile is the same everywhere.
    #[must_use]
    pub fn is_uniform(&self) -> bool {
        self.marks.iter().all(|(_, shape)| *shape == self.default)
    }

    /// The shape at lap distance `s`.
    #[must_use]
    pub fn at(&self, s: f64) -> SeamShape {
        let (Some(first), Some(last)) = (self.marks.first(), self.marks.last()) else {
            return self.default;
        };
        // Past the ends an open section holds the end markers' shapes; a circuit mixes
        // from the last marker round to the first.
        let after = self.marks.partition_point(|(at, _)| *at <= s);
        let (from, to) = match (after.checked_sub(1), self.marks.get(after)) {
            (Some(i), Some(next)) => (self.marks[i], *next),
            (Some(_), None) if self.closed => (*last, (first.0 + self.length_m, first.1)),
            (Some(_), None) => return last.1,
            (None, _) if self.closed => ((last.0 - self.length_m, last.1), *first),
            (None, _) => return first.1,
        };
        let span = to.0 - from.0;
        if span <= 0.0 {
            return from.1;
        }
        from.1.mixed(&to.1, (s - from.0) / span)
    }
}

#[cfg(test)]
mod tests;
