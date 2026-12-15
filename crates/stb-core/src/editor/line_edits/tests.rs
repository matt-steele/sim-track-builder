//! Unit tests for the document's racing line edits.

use super::*;
use serde_json::json;

#[test]
fn edits_moves_removals_and_added_points() {
    let mut doc = Document::default();
    assert!(!doc.line_edits().is_edited());
    doc.move_handle("c0-apex-0", 2.0, -1.0).unwrap();
    doc.remove_handle("c0-exit");
    assert_eq!(doc.line_edits().edits["c0-apex-0"].along_m, 2.0);
    assert!(doc.line_edits().edits["c0-exit"].removed);
    let a = doc.add_point(10.0, 1.0, Some(HandleKind::Apex)).unwrap();
    let b = doc.add_point(20.0, 0.0, None).unwrap();
    assert_eq!((a.as_str(), b.as_str()), ("u1", "u2"));
    doc.move_point("u2", 25.0, -0.5).unwrap();
    assert_eq!(
        (
            doc.line_edits().added[1].track_s,
            doc.line_edits().added[1].offset_m
        ),
        (25.0, -0.5)
    );
    // A removed id is never handed out again while a higher one exists.
    doc.remove_point("u1");
    assert_eq!(doc.add_point(1.0, 0.0, None).unwrap(), "u3");
    assert!(doc.line_edits().is_edited());
    doc.reset_line();
    assert_eq!(doc.line_edits(), &LineEdits::default());
}

#[test]
fn refuses_bad_numbers_and_unknown_points() {
    let mut doc = Document::default();
    assert!(doc.move_handle("c0-entry", f64::NAN, 0.0).is_err());
    assert!(doc.add_point(1.0, f64::INFINITY, None).is_err());
    assert!(doc.move_point("u9", 1.0, 0.0).is_err());
    assert!(doc.move_point("u9", f64::NAN, 0.0).is_err());
    assert!(!doc.line_edits().is_edited());
}

#[test]
fn reads_and_writes_the_web_app_fields() {
    let mut extras = Map::new();
    extras.insert(
        LINE_EDITS_FIELD.into(),
        json!({"c0-apex-0": {"alongM": 1, "offsetM": -2}}),
    );
    extras.insert(
        ADDED_POINTS_FIELD.into(),
        json!([{"id": "u4", "trackS": 5, "offsetM": 0.5}]),
    );
    extras.insert("background".into(), json!({"asset": "a1"}));
    let line = LineEdits::take_from(&mut extras);
    assert_eq!(line.edits["c0-apex-0"].offset_m, -2.0);
    assert_eq!(line.added[0].id, "u4");
    assert_eq!(line.next_point_id(), "u5");
    // Only the line fields were taken.
    assert_eq!(extras.len(), 1);
    let mut save = Map::new();
    line.write_into(&mut save);
    assert_eq!(
        save[LINE_EDITS_FIELD],
        json!({"c0-apex-0": {"alongM": 1.0, "offsetM": -2.0}})
    );
    // Empty edits write nothing.
    let mut empty = Map::new();
    LineEdits::default().write_into(&mut empty);
    assert!(empty.is_empty());
}

#[test]
fn leaves_a_field_that_does_not_read_where_it_was() {
    let mut extras = Map::new();
    extras.insert(LINE_EDITS_FIELD.into(), json!("not edits"));
    let line = LineEdits::take_from(&mut extras);
    assert!(!line.is_edited());
    assert_eq!(extras[LINE_EDITS_FIELD], json!("not edits"));
}
