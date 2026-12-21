//! The saved description of a wall: what it is, which side of the road it is on,
//! where it starts and ends, how far it stands from the road edge and how tall it is.
//! Field names are camelCase, as the other `.stbtrack` fields (`walls` in a save).

use std::fmt;

use serde::{Deserialize, Serialize};

use super::layers::{LAYER_DEPTH_M, MAX_LAYERS};
use super::point::{MAX_WALL_POINTS, MIN_POINT_GAP_M, WallPoint};
use crate::layout::Station;
use crate::pit::Side;

/// Most walls one track may have, which bounds memory and export time.
pub const MAX_WALLS: usize = 128;
/// Lowest a wall may be, metres: lower than a tyre's width is a kerb, not a wall.
pub const MIN_HEIGHT_M: f64 = 0.3;
/// Tallest a wall may be, metres (the tallest catch fences are about 6 m).
pub const MAX_HEIGHT_M: f64 = 10.0;
/// Furthest a wall may stand from its road edge, metres.
pub const MAX_OFFSET_M: f64 = 200.0;
/// Gap between the road edge and a new wall's road-facing face, metres: room for a
/// kerb and a strip of verge.
pub const DEFAULT_OFFSET_M: f64 = 3.0;
/// Metres of wall per texture repeat for kinds with no picture of their own scale.
pub const DEFAULT_TILE_M: f64 = 2.0;
/// Distance between Armco posts, metres (10 ft).
pub const ARMCO_POST_SPACING_M: f64 = 3.0;
/// Metres of wall along one repeat of the tyre wall texture: two 2 m sheet panels.
pub const TYRE_TILE_M: f64 = 4.0;
/// Prefix of wall ids (`w1`, `w2`, ...).
pub const WALL_ID_PREFIX: &str = "w";

/// What a wall is. Each kind has its own default height, thickness and look.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WallKind {
    /// A concrete wall: smooth, solid and grey.
    Concrete,
    /// Stacks of tyres, four rows deep and four or five tall, faced with bolted
    /// urethane sheet.
    TyreWall,
    /// Bare galvanised steel guard rail: three stacked ribbed sections on posts.
    Armco,
    /// A tall wire-mesh fence that catches debris and cars.
    CatchFence,
}

impl WallKind {
    /// Every kind, in the order the editor lists them.
    pub const ALL: [Self; 4] = [
        Self::Concrete,
        Self::TyreWall,
        Self::Armco,
        Self::CatchFence,
    ];

    /// The name it saves as, which the editor also passes around (`tyreWall`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Concrete => "concrete",
            Self::TyreWall => "tyreWall",
            Self::Armco => "armco",
            Self::CatchFence => "catchFence",
        }
    }

    /// The words the editor shows for it (`Tyre wall`).
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Concrete => "Concrete wall",
            Self::TyreWall => "Tyre wall",
            Self::Armco => "Metal barrier",
            Self::CatchFence => "Catch fence",
        }
    }

    /// The kind saved as `name`, if any.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.name() == name)
    }

    /// A new wall's height, metres, typical of real circuits.
    #[must_use]
    pub fn default_height_m(self) -> f64 {
        match self {
            Self::Concrete => 1.0,
            Self::TyreWall => 1.2,
            Self::Armco => 0.9,
            Self::CatchFence => 4.0,
        }
    }

    /// How thick the wall is across, metres. Fixed per kind (not edited).
    #[must_use]
    pub fn thickness_m(self) -> f64 {
        match self {
            Self::Concrete => 0.6,
            Self::TyreWall => 2.0,
            Self::Armco => 0.3,
            Self::CatchFence => 0.1,
        }
    }

    /// Metres of wall per texture repeat, along it and up it. The Armco repeat is the
    /// distance between its posts (10 ft); the tyre wall's covers two panels of sheet.
    #[must_use]
    pub fn tile_m(self) -> f64 {
        match self {
            Self::Armco => ARMCO_POST_SPACING_M,
            Self::TyreWall => TYRE_TILE_M,
            Self::Concrete | Self::CatchFence => DEFAULT_TILE_M,
        }
    }

    /// Whether the texture is split into a side band and a top band, so the faces
    /// show different pictures (sheet on the sides, tyres seen from above on top).
    /// The side band always spans the wall's full height and the top band its
    /// full depth, whatever their size.
    #[must_use]
    pub fn banded(self) -> bool {
        matches!(self, Self::TyreWall)
    }
}

/// Why a wall is not valid, or cannot be placed on a layout.
#[derive(Debug, Clone, PartialEq)]
pub enum WallError {
    /// The height is not a number between [`MIN_HEIGHT_M`] and [`MAX_HEIGHT_M`].
    BadHeight(f64),
    /// The gap from the road edge is not a number between 0 and [`MAX_OFFSET_M`].
    BadOffset(f64),
    /// A station's fraction is not a number between 0 and 1.
    BadFraction(f64),
    /// A station sits on an element the track does not have; holds its id.
    NoSuchElement(String),
    /// On an open track the end comes before the start.
    Backwards,
    /// The wall is shorter than the shortest allowed; holds its length, metres.
    TooShort(f64),
    /// The wall is so far inside a turn that it would fold back on itself.
    TooFarInside,
    /// Curve points off the wall or too close together.
    BadPoint,
    /// Energy diffusion layers on something but a metal barrier, or more than allowed;
    /// holds the layer count.
    BadLayers(u8),
    /// More curve points than a wall may have.
    TooManyPoints,
    /// A wall drawn on the map has a bad line (T-278).
    Free(super::free::FreeWallError),
}

impl fmt::Display for WallError {
    /// A one-line description for the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadHeight(h) => write!(
                f,
                "a wall's height must be {MIN_HEIGHT_M} to {MAX_HEIGHT_M} m, not {h}"
            ),
            Self::BadOffset(o) => write!(
                f,
                "a wall must stand 0 to {MAX_OFFSET_M} m from the road edge, not {o}"
            ),
            Self::BadFraction(t) => write!(f, "a wall end must be on an element, not at {t}"),
            Self::NoSuchElement(id) => write!(f, "there is no element {id}"),
            Self::Backwards => write!(f, "a wall must end after it starts"),
            Self::TooShort(m) => write!(
                f,
                "a wall must be at least {} m long, not {m:.2} m",
                super::MIN_WALL_LENGTH_M
            ),
            Self::BadPoint => write!(
                f,
                "curve points must be on the wall, at least {MIN_POINT_GAP_M} m apart and from its ends"
            ),
            Self::BadLayers(n) => write!(
                f,
                "only a metal barrier can have energy diffusion layers, at most {MAX_LAYERS}, not {n}"
            ),
            Self::TooManyPoints => {
                write!(f, "a wall can have at most {MAX_WALL_POINTS} curve points")
            }
            Self::Free(e) => e.fmt(f),
            Self::TooFarInside => write!(
                f,
                "the wall is too far inside a turn; move it closer to the road"
            ),
        }
    }
}

impl std::error::Error for WallError {}

/// A wall, barrier or fence along one side of the road.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Wall {
    /// Unique id within the document (`w1`, `w2`, ...).
    pub id: String,
    /// What it is.
    pub kind: WallKind,
    /// Which side of the road, looking in the driving direction.
    pub side: Side,
    /// Where it starts.
    pub start: Station,
    /// Where it ends, further along in the driving direction (it may run past the
    /// start line of a circuit).
    pub end: Station,
    /// Gap between the road edge and the wall's road-facing face, metres.
    pub offset_m: f64,
    /// Height above the ground, metres.
    pub height_m: f64,
    /// Curve points that set the gap by hand along the wall; none by default.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<WallPoint>,
    /// Energy diffusion layers in front of a metal barrier, 0 to [`MAX_LAYERS`].
    #[serde(default, skip_serializing_if = "is_zero")]
    pub layers: u8,
    /// Whether the outermost layer carries a generic advertising surface.
    #[serde(default, skip_serializing_if = "is_false")]
    pub ad: bool,
}

/// Whether `n` is zero, so serde leaves a default layer count out of a save.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero(n: &u8) -> bool {
    *n == 0
}

/// Whether `b` is false, so serde leaves a default flag out of a save.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_false(b: &bool) -> bool {
    !*b
}

impl Wall {
    /// A wall of `kind` from `start` to `end` on `side`, with the kind's default
    /// height and the default gap from the road.
    #[must_use]
    pub fn new(id: &str, kind: WallKind, side: Side, start: Station, end: Station) -> Self {
        Self {
            id: id.to_owned(),
            kind,
            side,
            start,
            end,
            offset_m: DEFAULT_OFFSET_M,
            height_m: kind.default_height_m(),
            points: Vec::new(),
            layers: 0,
            ad: false,
        }
    }

    /// How thick the wall is across, metres: its kind's, and each diffusion layer's.
    #[must_use]
    pub fn thickness_m(&self) -> f64 {
        self.kind.thickness_m() + f64::from(self.layers) * LAYER_DEPTH_M
    }

    /// Checks the values that do not depend on the layout: height, gap and fractions.
    ///
    /// # Errors
    /// The first [`WallError`] found.
    pub fn check(&self) -> Result<(), WallError> {
        // NaN fails every range test, so `contains` catches it too.
        if !(MIN_HEIGHT_M..=MAX_HEIGHT_M).contains(&self.height_m) {
            return Err(WallError::BadHeight(self.height_m));
        }
        if !(0.0..=MAX_OFFSET_M).contains(&self.offset_m) {
            return Err(WallError::BadOffset(self.offset_m));
        }
        if self.layers > MAX_LAYERS || (self.layers > 0 && self.kind != WallKind::Armco) {
            return Err(WallError::BadLayers(self.layers));
        }
        if self.points.len() > MAX_WALL_POINTS {
            return Err(WallError::TooManyPoints);
        }
        // A curve point's gap is held to the same range as the wall's own.
        if let Some(bad) = self
            .points
            .iter()
            .find(|p| !(0.0..=MAX_OFFSET_M).contains(&p.offset_m))
        {
            return Err(WallError::BadOffset(bad.offset_m));
        }
        for station in self.stations() {
            if !(0.0..=1.0).contains(&station.fraction) {
                return Err(WallError::BadFraction(station.fraction));
            }
        }
        Ok(())
    }

    /// The widest gap the wall keeps from the road edge: its own, or a curve point's.
    #[must_use]
    pub fn widest_offset_m(&self) -> f64 {
        self.points
            .iter()
            .map(|p| p.offset_m)
            .fold(self.offset_m, f64::max)
    }

    /// All of the wall's stations: its start, its end, then its curve points.
    pub fn stations(&self) -> impl Iterator<Item = &Station> {
        [&self.start, &self.end]
            .into_iter()
            .chain(self.points.iter().map(|p| &p.station))
    }

    /// The same wall seen driving the other way: start and end swap, each is
    /// measured from the other end of its element and the side flips, so the wall
    /// stays where it is on the ground.
    #[must_use]
    pub fn reversed(&self) -> Self {
        // A station's fraction counts from the element's other end after a reversal.
        let flip = |s: &Station| Station::new(&s.element, 1.0 - s.fraction);
        Self {
            side: self.side.opposite(),
            start: flip(&self.end),
            end: flip(&self.start),
            points: self
                .points
                .iter()
                .map(|p| WallPoint::new(flip(&p.station), p.offset_m))
                .collect(),
            ..self.clone()
        }
    }
}

#[cfg(test)]
mod tests;
