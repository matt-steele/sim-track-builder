//! Curvature and width shapes along one element, as functions of position
//! `u` (0 at the element's start, 1 at its end) (TRK-4, TRK-5).

use super::defaults::chicane_layout;
use super::spec::{ApexType, ChicaneDirection, CornerSpec, ElementSpec, TurnDirection};
use std::f64::consts::PI;

/// Most a single corner can turn, degrees (TRK-4).
pub const MAX_TURN_DEG: f64 = 270.0;
/// Width change at a corner's exit for a full narrows or widens setting, fraction of the set width.
pub const MAX_WIDTH_CHANGE: f64 = 0.3;
/// How deep a double apex's easing dips between its peaks (weight 1 - this at the dip).
const MULTI_APEX_DEPTH: f64 = 0.8;
/// Peaks per unit `u` of the double-apex cosine (two peaks need two full periods).
const MULTI_APEX_PERIODS: f64 = 2.0;
/// Where a radius change pivots: curvature is unchanged at the middle of the corner.
const RADIUS_CHANGE_PIVOT: f64 = 0.5;

/// How curvature is spread over an element.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Shape {
    /// No turn.
    Straight,
    /// A corner: `total_turn` radians (positive left) spread by the weights.
    Corner {
        /// Signed total heading change, radians.
        total_turn: f64,
        /// Radius change slider, clamped.
        radius_change: f64,
        /// One apex or two.
        apex: ApexType,
    },
    /// Two opposite arcs with a straight link between.
    Chicane {
        /// +1 if the first arc turns left, -1 if right.
        first: f64,
        /// Turn of each arc, radians.
        lobe_turn: f64,
        /// Fraction of the length each arc takes.
        lobe_fraction: f64,
    },
}

/// Clamps a change slider to -1..1, treating anything that is not a number as 0.
#[must_use]
pub fn clamp_change(value: f64) -> f64 {
    if value.is_finite() {
        value.clamp(-1.0, 1.0)
    } else {
        0.0
    }
}

impl Shape {
    /// The shape of an element.
    pub(super) fn of(element: &ElementSpec) -> Self {
        match element {
            ElementSpec::Straight(_) => Self::Straight,
            ElementSpec::Corner(c) => Self::corner(c),
            ElementSpec::Chicane(c) => {
                let (lobe_turn, lobe_fraction) = chicane_layout(c.restriction);
                let first = if c.direction == ChicaneDirection::LeftRight {
                    1.0
                } else {
                    -1.0
                };
                Self::Chicane {
                    first,
                    lobe_turn,
                    lobe_fraction,
                }
            }
        }
    }

    /// A corner's shape: right turns are exact mirror images of left ones.
    fn corner(c: &CornerSpec) -> Self {
        let sign = if c.direction == TurnDirection::Left {
            1.0
        } else {
            -1.0
        };
        let turn = if c.turn_deg.is_finite() {
            c.turn_deg.clamp(0.0, MAX_TURN_DEG)
        } else {
            0.0
        };
        Self::Corner {
            total_turn: sign * turn.to_radians(),
            radius_change: clamp_change(c.radius_change),
            apex: c.apex_type,
        }
    }

    /// Relative curvature at `u`. Corners: never negative, averaging 1. Chicanes: signed, per lobe.
    pub(super) fn weight(&self, u: f64) -> f64 {
        match *self {
            Self::Straight => 0.0,
            Self::Corner {
                radius_change,
                apex,
                ..
            } => {
                // Decreasing radius grows curvature toward the exit; a double apex has two peaks.
                let radius = 1.0 + radius_change * (RADIUS_CHANGE_PIVOT - u);
                let apex = match apex {
                    ApexType::Single => 1.0,
                    ApexType::Multi => {
                        1.0 - MULTI_APEX_DEPTH * (2.0 * MULTI_APEX_PERIODS * PI * u).cos()
                    }
                };
                radius * apex
            }
            Self::Chicane {
                first,
                lobe_fraction,
                ..
            } => {
                if u < lobe_fraction {
                    first
                } else if u > 1.0 - lobe_fraction {
                    -first
                } else {
                    0.0
                }
            }
        }
    }
}

/// Smooth 0-to-1 ramp with zero slope and curvature at both ends (quintic smootherstep).
#[must_use]
pub fn smootherstep(t: f64) -> f64 {
    let x = t.clamp(0.0, 1.0);
    x * x * x * (x * (x * 6.0 - 15.0) + 10.0)
}

/// Width multiplier through a corner: eases from 1 at the entry to 0.7..1.3 at the exit.
#[must_use]
pub fn width_multiplier(change: f64, u: f64) -> f64 {
    1.0 + MAX_WIDTH_CHANGE * clamp_change(change) * smootherstep(u)
}

#[cfg(test)]
mod tests;
