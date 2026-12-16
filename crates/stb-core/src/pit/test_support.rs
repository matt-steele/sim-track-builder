//! A shared test track for the pit lane tests: a closed stadium of two 400 m
//! straights and two left-hand 180° corners, with ids `e1` to `e4`.

use crate::editor::{ElementKind, new_element};
use crate::layout::{
    CornerSpec, ElementSpec, Layout, StraightSpec, TrackSpec, TurnDirection, build_layout,
};

/// Length of each stadium straight, metres.
pub const STRAIGHT_M: f64 = 400.0;
/// Width of the stadium's road, metres.
pub const ROAD_WIDTH_M: f64 = 12.0;

/// A left-hand 180° corner.
fn hairpin() -> ElementSpec {
    let mut corner = new_element(ElementKind::Corner, ROAD_WIDTH_M);
    if let ElementSpec::Corner(CornerSpec {
        direction,
        turn_deg,
        ..
    }) = &mut corner
    {
        (*direction, *turn_deg) = (TurnDirection::Left, 180.0);
    }
    corner
}

/// The stadium's element ids.
pub fn ids() -> Vec<String> {
    (1..=4).map(|i| format!("e{i}")).collect()
}

/// The stadium's spec, closed into a circuit.
pub fn stadium_spec() -> TrackSpec {
    let straight = ElementSpec::Straight(StraightSpec {
        width_m: ROAD_WIDTH_M,
        length_m: Some(STRAIGHT_M),
    });
    TrackSpec {
        elements: vec![straight.clone(), hairpin(), straight, hairpin()],
        closed: true,
        ..TrackSpec::default()
    }
}

/// The stadium, built.
pub fn stadium() -> Layout {
    build_layout(&stadium_spec()).expect("the stadium builds")
}

/// Lowest clearance a crossing may have, metres, which needs the shortest ramps.
pub const LOW_CLEARANCE_M: f64 = 4.5;
/// Sideways push of the crossing lane's blend points, metres.
const SWING_M: f64 = 12.0;

/// A pit lane on the inside (left) of the stadium's first straight whose exit crosses
/// over it to join its right edge (T-086): a 60 m body near the straight's start, and
/// an exit blend swung out to the left before the crossing and to the right after it,
/// with room for ramps at the lowest clearance.
pub fn crossing_lane() -> crate::pit::PitLaneSpec {
    use crate::pit::{BlendPoint, PitLaneSpec, Side};
    let mut spec = PitLaneSpec::beside("e1", STRAIGHT_M, Side::Left);
    spec.elements[0].spec = ElementSpec::Straight(StraightSpec {
        width_m: ROAD_WIDTH_M - 2.0,
        length_m: Some(60.0),
    });
    spec.anchor.at.station.fraction = 0.1;
    spec.exit.at.side = Side::Right;
    spec.exit.clearance_m = LOW_CLEARANCE_M;
    let point = |id: &str, along: f64, offset_m: f64| BlendPoint {
        id: id.to_owned(),
        along,
        offset_m,
    };
    spec.exit.points = vec![point("n1", 0.25, SWING_M), point("n2", 0.75, -SWING_M)];
    spec
}
