//! Unit tests for the parent module.
use super::*;
use crate::session::runoff::tests::beside;
use crate::session::tests::stadium;

/// Half the stadium's road width at its first straight.
fn half(s: &Session) -> f64 {
    s.editor().layout().track_at(150.0).half_width
}

#[test]
fn a_drawn_curve_makes_an_area_that_undo_removes() {
    let mut s = stadium();
    let out = half(&s) + 8.0;
    let curve: Vec<[f64; 2]> = [100.0, 130.0, 170.0, 200.0]
        .iter()
        .map(|&along| beside(&s, along, out))
        .collect();
    let id = s.add_runoff_curve_at("gravel", &curve).unwrap();
    assert_eq!(id, "a1");
    assert_eq!(s.editor().document().runoff_areas()[0].points.len(), 4);
    assert!(s.undo());
    assert!(s.editor().document().runoff_areas().is_empty());
}

#[test]
fn an_unknown_surface_or_a_short_curve_is_refused_with_a_reason() {
    let mut s = stadium();
    let at = beside(&s, 100.0, half(&s) + 8.0);
    assert!(
        s.add_runoff_curve_at("lava", &[at, at])
            .unwrap_err()
            .contains("lava")
    );
    assert!(
        s.add_runoff_curve_at("sand", &[at])
            .unwrap_err()
            .contains("two points")
    );
}
