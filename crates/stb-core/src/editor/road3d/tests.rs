//! Unit tests for the parent module.
use super::*;
use crate::editor::{Document, FileMeta};
use crate::layout::Station;
use crate::pit::test_support::{STRAIGHT_M, ids, stadium_spec};

/// An editor holding the stadium circuit with a 6 m point half way along e1.
fn hill() -> Editor {
    let mut editor = Editor::default();
    editor
        .open(
            Document::from_track(stadium_spec(), ids(), FileMeta::default()),
            0,
        )
        .unwrap();
    editor
        .add_elevation_point(Station::new("e1", 0.5), 6.0, 0)
        .unwrap();
    editor
}

#[test]
fn a_circuits_frames_skip_the_repeated_end_and_follow_the_heights() {
    // Frames every 2 m or so round the lap, all 6 m up (one point is a level road).
    let editor = hill();
    let frames = editor.road_frames().unwrap();
    let layout = editor.layout();
    let expected = (layout.length_m / PREVIEW_STEP_M).round() as usize;
    assert!(
        frames.len().abs_diff(expected) <= 1,
        "{} vs {expected}",
        frames.len()
    );
    assert!(frames.last().unwrap().distance < layout.length_m);
    assert!(frames.iter().all(|f| (f.position.y - 6.0).abs() < 1e-9));
}

#[test]
fn an_open_sections_frames_reach_its_end() {
    // The default document is open: its last frame is the layout's end.
    let editor = Editor::default();
    let frames = editor.road_frames().unwrap();
    assert_eq!(frames.last().unwrap().distance, editor.layout().length_m);
    assert!(frames.iter().all(|f| f.position.y == 0.0));
}

#[test]
fn the_frame_at_a_place_matches_the_point_there() {
    // At the point, the road is at its height and the plan position is the layout's.
    let editor = hill();
    let f = editor.road_frame_at(STRAIGHT_M / 2.0).unwrap();
    assert!((f.position.y - 6.0).abs() < 1e-9);
    let flat = editor.layout().track_at(STRAIGHT_M / 2.0).frame();
    assert!((f.position.x - flat.position.x).abs() < 1e-9);
}

#[test]
fn the_export_lap_starts_on_the_sample_at_the_start_line() {
    // With automatic placement the lap starts where the export puts the start line,
    // moved on to the next sample of the export's road, and runs the whole layout.
    let editor = hill();
    let lap = editor.export_lap().unwrap();
    let road = editor.layout().centreline().unwrap();
    assert!((lap.length_m - road.length()).abs() < 1e-9);
    let at = editor
        .export_start()
        .unwrap()
        .map(|s| s.distance_m)
        .unwrap();
    assert!(lap.start_m >= at - 1e-9);
    let step = road.frames()[1].distance;
    assert!(lap.start_m - at < step + 1e-9);
    assert!(road.frames().iter().any(|f| f.distance == lap.start_m));
}

#[test]
fn a_chosen_start_line_moves_the_export_lap() {
    // Moving the start line along its straight moves the lap's first sample with it.
    let mut editor = hill();
    let before = editor.export_lap().unwrap().start_m;
    editor.place_start(0, STRAIGHT_M * 0.8, 0).unwrap();
    let after = editor.export_lap().unwrap();
    let wanted = editor.start_line_distance().unwrap();
    let step = editor.layout().centreline().unwrap().frames()[1].distance;
    assert!((after.start_m - wanted).abs() <= step + 1e-9);
    assert!((after.start_m - before).abs() > 1.0);
}

#[test]
fn an_open_section_has_no_export_lap() {
    // The default document is an open section, which does not export.
    assert_eq!(Editor::default().export_lap(), None);
}

#[test]
fn a_circuit_with_no_room_for_a_start_line_has_no_export_lap() {
    // Every straight is 10 m: neither the automatic start nor the straightest stretch
    // holds one slot and one box, so there is no lap, as the export refuses too.
    let mut spec = stadium_spec();
    for element in &mut spec.elements {
        if let crate::layout::ElementSpec::Straight(s) = element {
            s.length_m = Some(10.0);
        }
    }
    let mut editor = Editor::default();
    editor
        .open(Document::from_track(spec, ids(), FileMeta::default()), 0)
        .unwrap();
    assert!(editor.export_start().unwrap().is_none());
    assert_eq!(editor.export_lap(), None);
    assert!(
        editor
            .build_export(&crate::export::ExportSpec::new("short"))
            .is_err()
    );
}
