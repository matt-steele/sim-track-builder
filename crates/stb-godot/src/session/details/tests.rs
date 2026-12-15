//! Unit tests for the track details in the session.

use crate::session::tests::stadium;

#[test]
fn every_field_is_listed_empty_at_first() {
    let rows = stadium().track_detail_rows();
    assert_eq!(rows.len(), stb_core::details::DETAIL_FIELDS.len());
    assert_eq!(rows[0].name, "displayName");
    assert!(
        rows.iter()
            .all(|r| r.value.is_empty() && !r.label.is_empty())
    );
    assert!(rows.iter().any(|r| r.multiline));
}

#[test]
fn a_detail_is_set_shown_and_undone() {
    let mut s = stadium();
    s.set_track_detail("tags", "circuit, hilly").unwrap();
    let rows = s.track_detail_rows();
    let tags = rows.iter().find(|r| r.name == "tags").unwrap();
    assert_eq!(tags.value, "circuit, hilly");
    assert!(s.undo());
    assert!(s.track_detail_rows().iter().all(|r| r.value.is_empty()));
}

#[test]
fn a_bad_detail_is_refused_with_a_reason() {
    let mut s = stadium();
    assert!(
        s.set_track_detail("colour", "red")
            .unwrap_err()
            .contains("colour")
    );
    assert!(s.set_track_detail("author", &"a".repeat(999)).is_err());
}
