//! Unit tests for the parent module.
use serde_json::json;

use super::*;
use crate::editor::{FileMeta, open_file};
use crate::pit::test_support::{ids, stadium_spec};

/// The stadium circuit as a document (closed).
fn document() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

#[test]
fn take_point_to_point_reads_booleans_and_keeps_anything_else() {
    // A boolean is taken, whichever it is.
    for on in [true, false] {
        let mut extras = Map::new();
        extras.insert(POINT_TO_POINT_FIELD.to_owned(), json!(on));
        assert_eq!(take_point_to_point(&mut extras), on);
        assert!(extras.is_empty());
    }
    // Missing is off; a value of another type is off and kept as read.
    assert!(!take_point_to_point(&mut Map::new()));
    let mut extras = Map::new();
    extras.insert(POINT_TO_POINT_FIELD.to_owned(), json!("yes"));
    assert!(!take_point_to_point(&mut extras));
    assert_eq!(extras[POINT_TO_POINT_FIELD], json!("yes"));
}

#[test]
fn set_point_to_point_opens_the_layout_and_closing_turns_it_off() {
    let mut doc = document();
    assert!(doc.track().closed && !doc.is_point_to_point());
    doc.set_point_to_point(true);
    assert!(doc.is_point_to_point());
    assert!(!doc.track().closed);
    // Turning it off leaves the layout open.
    doc.set_point_to_point(false);
    assert!(!doc.is_point_to_point() && !doc.track().closed);
    // Closing a point-to-point track makes it a lap again.
    doc.set_point_to_point(true);
    doc.set_closed(true);
    assert!(!doc.is_point_to_point() && doc.track().closed);
    // Opening does not make a track point-to-point.
    doc.set_closed(false);
    assert!(!doc.is_point_to_point());
}

#[test]
fn write_point_to_point_saves_only_when_on_and_it_opens_again() {
    let mut save = Map::new();
    document().write_point_to_point(&mut save);
    assert!(save.is_empty());
    let mut doc = document();
    doc.set_point_to_point(true);
    doc.write_point_to_point(&mut save);
    assert_eq!(save[POINT_TO_POINT_FIELD], json!(true));
    let back = open_file(&doc.to_file_text("t", "2026-12-16T00:00:00Z")).unwrap();
    assert!(back.is_point_to_point());
    assert!(!back.track().closed);
}

#[test]
fn set_point_to_point_is_one_undo_step_and_opens_the_layout() {
    let mut ed = Editor::default();
    ed.open(document(), 0).unwrap();
    assert!(ed.layout().closed);
    ed.set_point_to_point(true, 1_000).unwrap();
    assert!(ed.document().is_point_to_point());
    assert!(!ed.layout().closed);
    // Its ends stay apart on purpose, so auto-close has nothing to do.
    assert!(!ed.can_auto_close());
    assert!(ed.undo());
    assert!(!ed.document().is_point_to_point());
    assert!(ed.layout().closed);
}

#[test]
fn a_file_marked_both_closed_and_point_to_point_loads_as_a_circuit() {
    let mut doc = document();
    doc.set_point_to_point(true);
    let text = doc.to_file_text("t", "2026-12-16T00:00:00Z");
    assert!(text.contains("\"closed\":false"));
    let both = text.replace("\"closed\":false", "\"closed\":true");
    let back = open_file(&both).unwrap();
    assert!(back.track().closed && !back.is_point_to_point());
}

#[test]
fn finish_runout_m_is_for_point_to_point_tracks_and_stops_a_fast_car() {
    let mut ed = Editor::default();
    ed.open(document(), 0).unwrap();
    let params = AiParams::default();
    assert_eq!(ed.finish_runout_m(&params), None);
    ed.set_point_to_point(true, 0).unwrap();
    let runout = ed.finish_runout_m(&params).expect("point-to-point");
    assert!(
        runout >= MIN_FINISH_RUNOUT_M && runout < ed.layout().length_m,
        "{runout}"
    );
}
