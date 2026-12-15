//! Unit tests for the editing session.

use super::*;

#[test]
fn default_session_has_a_lap() {
    let s = Session::default();
    assert!(s.lap_length() > 1000.0);
    assert!(s.outline(Edge::Centre).len() >= 16);
}

#[test]
fn edges_are_a_road_width_apart() {
    let s = Session::default();
    let (l, r) = (s.outline(Edge::Left), s.outline(Edge::Right));
    assert_eq!(l.len(), r.len());
    // The default oval is 14 m wide, and the first frame heads along +X.
    let gap = (l[0][1] - r[0][1]).abs();
    assert!((gap - 14.0).abs() < 0.01, "{gap}");
}

#[test]
fn set_oval_changes_the_track_or_keeps_the_old_one() {
    let mut s = Session::default();
    let before = s.lap_length();
    s.set_oval(300.0, 100.0, 10.0, false).unwrap();
    assert!(s.lap_length() < before);
    // A bad radius is reported and leaves the track as it was.
    let kept = s.lap_length();
    assert!(s.set_oval(300.0, -1.0, 10.0, true).is_err());
    assert_eq!(s.lap_length(), kept);
}

#[test]
fn turn_direction_mirrors_the_track() {
    let mut s = Session::default();
    s.set_oval(300.0, 100.0, 10.0, true).unwrap();
    let left = s.outline(Edge::Centre);
    s.set_oval(300.0, 100.0, 10.0, false).unwrap();
    let right = s.outline(Edge::Centre);
    // Same length, different sides of the first straight.
    assert_eq!(left.len(), right.len());
    assert!(
        left.iter()
            .zip(&right)
            .any(|(a, b)| (a[1] - b[1]).abs() > 1.0)
    );
}

#[test]
fn edge_indexes_are_checked() {
    assert_eq!(Edge::from_index(0), Ok(Edge::Centre));
    assert_eq!(Edge::from_index(1), Ok(Edge::Left));
    assert_eq!(Edge::from_index(2), Ok(Edge::Right));
    assert!(Edge::from_index(3).is_err());
}

#[test]
fn exports_a_track_folder() {
    let dir = tempfile::tempdir().unwrap();
    let folder = Session::default().export(dir.path(), "godot_test").unwrap();
    assert!(Path::new(&folder).join("godot_test.kn5").is_file());
    assert!(Session::default().export(dir.path(), "bad id!").is_err());
    // An empty folder is refused rather than meaning the current directory.
    assert!(Session::default().export(Path::new(""), "x").is_err());
}

#[test]
fn settings_report_the_oval_and_its_ranges() {
    let mut session = Session::default();
    let [straight, radius, width] = session.settings();
    let oval = OvalSpec::default();
    assert_eq!(
        (straight.value, radius.value, width.value),
        (oval.straight_m, oval.radius_m, oval.width_m)
    );
    for s in session.settings() {
        assert!(s.min <= s.value && s.value <= s.max, "{s:?}");
        assert!(!s.label.is_empty());
    }
    session.set_oval(600.0, 200.0, 12.0, false).unwrap();
    assert_eq!(session.settings()[0].value, 600.0);
    assert!(!session.turns_left());
    session.set_oval(600.0, 200.0, 12.0, true).unwrap();
    assert!(session.turns_left());
}
