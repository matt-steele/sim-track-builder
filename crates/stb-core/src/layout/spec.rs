//! The serializable description of a layout: the elements the user builds.
//! Field names match the web app's saves (`.stbtrack`), so its files load as is.

use serde::{Deserialize, Serialize};

/// A position and heading in the plan view.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Pose {
    /// East, metres.
    pub x: f64,
    /// North, metres.
    pub y: f64,
    /// Heading, radians counter-clockwise from east.
    pub heading: f64,
}

/// Which way a corner turns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TurnDirection {
    /// Turns left (counter-clockwise).
    Left,
    /// Turns right.
    Right,
}

/// One apex or two (TRK-4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ApexType {
    /// One apex.
    Single,
    /// Two apexes with an easing between.
    Multi,
}

/// Order of a chicane's two corners (TRK-5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChicaneDirection {
    /// Left first, then right.
    #[serde(rename = "left-right")]
    LeftRight,
    /// Right first, then left.
    #[serde(rename = "right-left")]
    RightLeft,
}

/// A straight piece of track.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StraightSpec {
    /// Track width, metres (5 to 20).
    pub width_m: f64,
    /// Length, metres; `None` uses the default from the width.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length_m: Option<f64>,
}

/// A single corner (TRK-4). Its length follows from radius and degrees.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CornerSpec {
    /// Track width at the entry, metres.
    pub width_m: f64,
    /// Which way it turns.
    pub direction: TurnDirection,
    /// Corner speed: 0 fast sweeper, 0.5 medium, 1 hairpin. Sets the radius.
    pub tightness: f64,
    /// Degrees of turn, 0 to 270.
    pub turn_deg: f64,
    /// -1 tightens toward the exit, 0 constant, 1 opens up.
    #[serde(default)]
    pub radius_change: f64,
    /// -1 narrows to 70 % at the exit, 0 constant, 1 widens to 130 %.
    #[serde(default)]
    pub width_change: f64,
    /// One apex or two.
    pub apex_type: ApexType,
}

/// Two short opposite corners (TRK-5).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChicaneSpec {
    /// Track width, metres.
    pub width_m: f64,
    /// Length, metres; `None` uses the default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length_m: Option<f64>,
    /// Order of the two corners.
    pub direction: ChicaneDirection,
    /// 0 open, 0.5 medium, 1 tight.
    pub restriction: f64,
}

/// Any element, tagged by `kind` as in the saves.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ElementSpec {
    /// A straight.
    Straight(StraightSpec),
    /// A corner.
    Corner(CornerSpec),
    /// A chicane.
    Chicane(ChicaneSpec),
}

impl ElementSpec {
    /// The element's set width, metres.
    #[must_use]
    pub fn width_m(&self) -> f64 {
        match self {
            Self::Straight(s) => s.width_m,
            Self::Corner(c) => c.width_m,
            Self::Chicane(c) => c.width_m,
        }
    }

    /// Sets the element's width, metres (the caller keeps it in range).
    pub fn set_width_m(&mut self, width_m: f64) {
        match self {
            Self::Straight(s) => s.width_m = width_m,
            Self::Corner(c) => c.width_m = width_m,
            Self::Chicane(c) => c.width_m = width_m,
        }
    }
}

/// A whole layout (TRK-1).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackSpec {
    /// Elements in driving order.
    pub elements: Vec<ElementSpec>,
    /// Where the first element starts; `None` is the origin heading east.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<Pose>,
    /// Rotation of the whole layout about the origin, radians counter-clockwise (TRK-18).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation_rad: Option<f64>,
    /// True when the user closed the layout into a circuit (TRK-12).
    #[serde(default)]
    pub closed: bool,
}
