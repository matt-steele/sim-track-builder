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
