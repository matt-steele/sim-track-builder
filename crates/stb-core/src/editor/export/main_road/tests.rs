//! Unit tests for the main road a pit lane is laid on.

use super::*;
use crate::editor::export::tests::stadium_editor;
use crate::editor::{Edge, Editor};
use crate::layout::{Station, station_s};

/// The far straight's middle on `editor`: its station, plan point and heading.
fn far_straight(editor: &Editor) -> (f64, f64, f64, f64) {
    let s = station_s(
        &Station::new("e2", 0.5),
        editor.document().ids(),
        editor.layout(),
    )
    .unwrap();
    let pose = editor.layout().track_at(s).pose;
    (s, pose.x, pose.y, pose.heading)
}

#[test]
fn the_height_holds_off_road_points_to_the_road_edge() {
    // The far straight's left edge raised to 3 m, its right edge at 1 m.
    let mut editor = stadium_editor();
    let point = editor
        .add_elevation_point(Station::new("e2", 0.5), 1.0, 0)
        .unwrap();
    editor.set_elevation_linked(&point, false, 0).unwrap();
    editor
        .set_elevation_height(&point, Edge::Left, 3.0, 0)
        .unwrap();
    let surface = editor.elevation_baseline().unwrap();
    let road = MainRoad {
        layout: editor.layout(),
        surface: &surface,
    };
    let (s, x, y, heading) = far_straight(&editor);
    let half_width = editor.layout().track_at(s).half_width;
    let section = surface.section(s);
    let on_centre = road.height(x, y);
    assert!((on_centre - section.height_at(0.0, half_width, half_width)).abs() < 1e-6);
    // 30 m off either side reads the edge's own height.
    let (sin, cos) = heading.sin_cos();
    let left = road.height(x - 30.0 * sin, y + 30.0 * cos);
    let right = road.height(x + 30.0 * sin, y - 30.0 * cos);
    assert!((left - section.left_m).abs() < 1e-6, "{left}");
    assert!((right - section.right_m).abs() < 1e-6, "{right}");
}

#[test]
fn points_off_the_road_measure_from_its_edge() {
    let editor = stadium_editor();
    let surface = editor.elevation_baseline().unwrap();
    let road = MainRoad {
        layout: editor.layout(),
        surface: &surface,
    };
    let (s, x, y, heading) = far_straight(&editor);
    let half_width = editor.layout().track_at(s).half_width;
    let (sin, cos) = heading.sin_cos();
    let across = |m: f64| (x - m * sin, y + m * cos);
    let inside = across(half_width - 0.1);
    let outside = across(-(half_width + 0.1));
    assert_eq!(road.off_road_m(x, y), 0.0);
    assert_eq!(road.off_road_m(inside.0, inside.1), 0.0);
    assert!((road.off_road_m(outside.0, outside.1) - 0.1).abs() < 1e-6);
}
