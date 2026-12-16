//! Unit tests for tracing in the session.

use super::*;

/// Map points round a circle of radius 60 m, every 15 degrees.
fn circle() -> Vec<[f64; 2]> {
    (0..24)
        .map(|i| {
            let a = f64::from(i).to_radians() * 15.0;
            [60.0 * a.cos(), 60.0 * a.sin()]
        })
        .collect()
}

#[test]
fn to_plan_flips_the_map_s_y() {
    assert_eq!(to_plan([3.0, 4.0]), (3.0, -4.0));
}

#[test]
fn a_traced_circle_becomes_a_closed_layout_and_undo_brings_the_old_one_back() {
    let mut s = Session::default();
    let before = s.editor().document().clone();
    let notice = s.fit_trace(&circle(), true).expect("fits");
    assert!(notice.starts_with("Traced"), "{notice}");
    assert!(s.loop_state().closed);
    assert!(s.undo());
    assert_eq!(s.editor().document(), &before);
}

#[test]
fn too_few_points_are_refused_with_a_reason() {
    let mut s = Session::default();
    let error = s.fit_trace(&[[0.0, 0.0]], true).expect_err("refused");
    assert!(error.contains("at least"), "{error}");
}
