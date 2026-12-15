//! The saved description of a drivable off-track area: its surface, the road edge it
//! is anchored to, where it leaves and rejoins that edge, and the control points of
//! its boundary curve. Field names are camelCase, matching the design's JSON
//! (`runoffAreas` in a `.stbtrack` save).

use serde::{Deserialize, Serialize};

use crate::layout::Station;
use crate::pit::Side;

/// Most areas one track may have, which bounds memory and export time.
pub const MAX_AREAS: usize = 64;
/// Most control points one area's boundary may have.
pub const MAX_POINTS: usize = 64;
/// Closest a control point may sit to its road edge, metres, so the boundary never
/// pinches the area shut against the road.
pub const MIN_OFFSET_M: f64 = 0.5;
/// Furthest a control point may sit from its road edge, metres.
pub const MAX_OFFSET_M: f64 = 500.0;
/// Largest height offset a control point may have from its default height, metres.
pub const MAX_HEIGHT_OFFSET_M: f64 = 100.0;

/// What an area is made of. Each kind becomes a surface key in the export.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SurfaceKind {
    /// Asphalt runoff: grips like the road, but laps that use it do not count.
    Asphalt,
    /// A gravel trap: low grip and high drag, to slow a car down.
    Gravel,
    /// Mown grass.
    Grass,
    /// Sand.
    Sand,
}

impl SurfaceKind {
    /// Every kind, in the order the editor lists them.
    pub const ALL: [Self; 4] = [Self::Asphalt, Self::Gravel, Self::Grass, Self::Sand];

    /// The name it saves as, which the editor also passes around (`gravel`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Asphalt => "asphalt",
            Self::Gravel => "gravel",
            Self::Grass => "grass",
            Self::Sand => "sand",
        }
    }

    /// The words the editor shows for it (`Gravel trap`).
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Asphalt => "Asphalt runoff",
            Self::Gravel => "Gravel trap",
            Self::Grass => "Grass",
            Self::Sand => "Sand",
        }
    }

    /// The kind saved as `name`, if any.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.name() == name)
    }
}

/// Which road an area is anchored to. Only the main track for now; the pit lane can
/// be added later without changing saves (design: `"road": "track"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RoadRef {
    /// The main track.
    Track,
}

/// One control point of an area's boundary curve.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoundaryPoint {
    /// The place on the road it is measured from.
    pub at: Station,
    /// How far out from the road edge, metres (always outward, away from the road).
    pub offset_m: f64,
    /// Height above or below its default height, metres. The default follows the
    /// road, so an untouched point moves with later elevation edits.
    pub height_offset_m: f64,
}

/// A drivable off-track area: a surface between a road edge and a boundary curve.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunoffArea {
    /// Unique id within the document (`a1`, `a2`, ...).
    pub id: String,
    /// Name shown in the editor.
    pub name: String,
    /// What it is made of.
    pub surface: SurfaceKind,
    /// Stacking order where areas overlap: the highest layer's surface wins.
    pub layer: u32,
    /// The road it is anchored to.
    pub road: RoadRef,
    /// Which edge of that road, looking in the driving direction.
    pub side: Side,
    /// Where the boundary leaves the road edge.
    pub start: Station,
    /// Where it comes back to the road edge, further along in the driving direction.
    pub end: Station,
    /// The boundary's control points, in order from `start` to `end`.
    pub points: Vec<BoundaryPoint>,
}

impl RunoffArea {
    /// Every station the area uses: its two anchors and each point's place.
    pub fn stations(&self) -> impl Iterator<Item = &Station> {
        // Anchors first, then the points in order.
        [&self.start, &self.end]
            .into_iter()
            .chain(self.points.iter().map(|p| &p.at))
    }

    /// The same area seen driving the other way: start and end swap, every place is
    /// measured from the other end of its element, the side flips and the points run
    /// in the opposite order, so the area stays where it is on the ground.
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
                .rev()
                .map(|p| BoundaryPoint {
                    at: flip(&p.at),
                    ..p.clone()
                })
                .collect(),
            ..self.clone()
        }
    }
}

#[cfg(test)]
mod tests;
