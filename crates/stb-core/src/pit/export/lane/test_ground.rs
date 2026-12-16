//! Grounds shared by the pit lane surface tests.

use crate::math::Vec3;
use crate::pit::PitGround;
use crate::track::Frame;

/// Ground rising 1 m for every 10 m north, across a lane that runs east.
pub fn north_slope(_x: f64, y: f64) -> f64 {
    y / 10.0
}

/// A main road crowned 0.3 m along the line `y = crest`, falling 3% to either side,
/// and road for `reach` metres either side of that line.
pub struct CrownedRoad {
    /// Where the crest runs, plan y.
    pub crest: f64,
    /// How far the road reaches either side of the crest, metres.
    pub reach: f64,
}

impl PitGround for CrownedRoad {
    /// The crown's height.
    fn height(&self, _x: f64, y: f64) -> f64 {
        0.3 - 0.03 * (y - self.crest).abs()
    }

    /// How far beyond `reach` of the crest.
    fn off_road_m(&self, _x: f64, y: f64) -> f64 {
        ((y - self.crest).abs() - self.reach).max(0.0)
    }
}

/// A level frame at plan `(x, y)` heading east, `left` and `right` metres wide.
pub fn east(x: f64, y: f64, left: f64, right: f64) -> Frame {
    Frame::flat(
        Vec3::new(x, 0.0, -y),
        Vec3::new(1.0, 0.0, 0.0),
        0.0,
        left,
        right,
    )
}
