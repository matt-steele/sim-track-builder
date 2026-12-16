use super::*;
use crate::testing::{Fixture, ai_point, mentions};

/// A straight open line of `n` points 2 m apart along X.
fn straight(n: usize) -> Vec<AiPoint> {
    (0..n)
        .map(|i| ai_point(i as f64 * 2.0, 0.0, i as f32 * 2.0))
        .collect()
}

#[test]
fn the_exported_oval_passes() {
    // Closed, evenly spaced, and as long as ui_track.json says.
    assert_eq!(Fixture::oval("oval").run(&AiLines), Vec::<String>::new());
}

#[test]
fn a_corrupt_fast_lane_is_an_error() {
    // Wrong version number.
    let fx = Fixture::oval("oval");
    let mut bytes = fx.read(FAST_LANE);
    bytes[0] = 3;
    fx.write(FAST_LANE, bytes);
    assert!(mentions(
        &fx.errors(&AiLines),
        "error: ai/fast_lane.ai: not a version 7"
    ));
}

#[test]
fn the_lap_must_match_ui_track_json() {
    // Declaring double the length is caught.
    let fx = Fixture::oval("oval");
    let ui = String::from_utf8(fx.read(crate::track::UI_JSON)).unwrap();
    fx.write(crate::track::UI_JSON, ui.replace("\"1942\"", "\"3884\""));
    let found = fx.errors(&AiLines);
    assert!(
        mentions(&found, "measures 1942 m but ui_track.json says 3884 m"),
        "{found:?}"
    );
}

#[test]
fn shape_problems_are_found() {
    // Too few points, NaN, a backwards distance, a big gap, an odd start and no edges.
    let mut out = Vec::new();
    assert!(!shape(FAST_LANE, &straight(3), &mut out));
    assert!(mentions(
        &out.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "has 3 points"
    ));
    let mut line = straight(20);
    line[3].speed = f32::NAN;
    line[5].distance = 0.5;
    line[9].position.x += 100.0;
    line[0].distance = 7.0;
    for p in &mut line {
        p.left = 0.0;
        p.right = 0.0;
    }
    let mut out = Vec::new();
    assert!(!shape(FAST_LANE, &line, &mut out));
    let text: Vec<String> = out.iter().map(ToString::to_string).collect();
    assert!(mentions(&text, "point 3 has a NaN"));
    assert!(mentions(&text, "does not increase after point"));
    assert!(mentions(&text, "m gap between points"));
    assert!(mentions(
        &text,
        "warning: ai/fast_lane.ai: starts at distance 7 m"
    ));
    assert!(mentions(&text, "track edge distances are all zero"));
}

#[test]
fn pit_lanes_need_no_edges() {
    // Mugello's pit lane has zero edges; that is normal.
    let mut line = straight(20);
    for p in &mut line {
        p.left = 0.0;
        p.right = 0.0;
    }
    let mut out = Vec::new();
    assert!(shape(PIT_LANE, &line, &mut out));
    assert!(out.is_empty());
}

#[test]
fn an_open_fast_lane_is_an_error() {
    // A straight line does not come back to its start.
    let fx = Fixture::oval("oval");
    let mut out = Vec::new();
    closed_loop(&fx.track(), &straight(20), &mut out);
    assert!(out[0].message.starts_with("is not a closed loop"));
}

#[test]
fn pit_lane_ends_must_touch_the_fast_lane() {
    // One end on the line, the other 50 m away.
    let line = straight(50);
    let pit: Vec<AiPoint> = (0..20usize)
        .map(|i| ai_point(i as f64 * 2.0, i as f64 * 2.6, i as f32 * 3.0))
        .collect();
    let mut out = Vec::new();
    joins(&pit, &line, &mut out);
    assert_eq!(out.len(), 1);
    assert!(
        out[0].message.starts_with("end is 49 m from the fast lane"),
        "{}",
        out[0].message
    );
}

#[test]
fn pit_lane_files_are_checked() {
    // A corrupt pit lane is an error; a good one (here a copy of the loop) runs the join check.
    let fx = Fixture::oval("oval");
    fx.write(PIT_LANE, b"junk");
    assert!(mentions(&fx.errors(&AiLines), "error: ai/pit_lane.ai"));
    fx.write(PIT_LANE, fx.read(FAST_LANE));
    assert!(fx.run(&AiLines).is_empty());
}

#[test]
fn a_point_to_point_fast_lane_is_open_and_measured_to_its_end() {
    // The hillclimb's line has two ends far apart, and that is fine (T-071).
    let fx = Fixture::hillclimb("hillclimb");
    assert_eq!(fx.run(&AiLines), Vec::<String>::new());
    // Its length is still held to ui_track.json's.
    let ui = String::from_utf8(fx.read(crate::track::UI_JSON)).unwrap();
    fx.write(crate::track::UI_JSON, ui.replace("\"765\"", "\"2000\""));
    assert!(mentions(&fx.errors(&AiLines), "ui_track.json says 2000 m"));
}
