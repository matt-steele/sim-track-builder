use super::*;
use crate::pit::Side;
use crate::pit::build_pit;
use crate::pit::test_support::{STRAIGHT_M, ids, stadium};

/// The stadium's default pit lane and the merges' and body's places, from the build.
fn setup() -> (PitLaneSpec, Layout, (f64, f64), (Pose, Pose)) {
    let spec = PitLaneSpec::beside("e1", STRAIGHT_M, Side::Left);
    let track = stadium();
    let parts = crate::pit::ends::parts(&spec, &ids(), &track).unwrap();
    let body = &parts.body;
    let poses = (
        body.samples[0].pose,
        body.samples[body.samples.len() - 1].pose,
    );
    (spec, track, parts.merge_s, poses)
}

#[test]
fn directions_run_forward_for_an_entry_and_back_for_an_exit() {
    assert!(direction(PitEnd::Entry) > 0.0);
    assert!(direction(PitEnd::Exit) < 0.0);
}

#[test]
fn the_run_is_the_distance_along_the_track_to_the_body() {
    let (_, track, merge_s, poses) = setup();
    // The default body starts a quarter of the way along the straight; the merge is at 0.
    let entry = run_to_body_m(&track, PitEnd::Entry, merge_s.0, poses.0);
    assert!((entry - 0.25 * STRAIGHT_M).abs() < 1.0, "{entry}");
    let exit = run_to_body_m(&track, PitEnd::Exit, merge_s.1, poses.1);
    assert!((exit - 0.25 * STRAIGHT_M).abs() < 1.0, "{exit}");
}

#[test]
fn a_body_behind_the_merge_has_no_limit() {
    let (_, track, merge_s, poses) = setup();
    // Asked the wrong way round, the body lies behind the merge.
    assert_eq!(limit_m(&track, PitEnd::Exit, merge_s.0, poses.0), None);
}

#[test]
fn the_limit_leaves_a_minimum_blend() {
    let (_, track, merge_s, poses) = setup();
    let limit = limit_m(&track, PitEnd::Entry, merge_s.0, poses.0).unwrap();
    assert!(
        (limit - (0.25 * STRAIGHT_M - MIN_BLEND_RUN_M)).abs() < 1.0,
        "{limit}"
    );
}

#[test]
fn a_taper_within_the_run_is_left_alone() {
    let (spec, track, merge_s, poses) = setup();
    let (out, warnings) = clamped(&spec, &track, merge_s, poses);
    assert_eq!(out, spec);
    assert!(warnings.is_empty());
}

#[test]
fn a_taper_past_the_body_is_shortened_and_reported() {
    let (mut spec, track, merge_s, poses) = setup();
    (spec.entry.taper_m, spec.exit.taper_m) = (300.0, 500.0);
    let (out, warnings) = clamped(&spec, &track, merge_s, poses);
    assert_eq!(warnings.len(), 2);
    let limit = 0.25 * STRAIGHT_M - MIN_BLEND_RUN_M;
    assert!((out.entry.taper_m - limit).abs() < 1.0);
    assert!((out.exit.taper_m - limit).abs() < 1.0);
    match warnings[0] {
        PitWarning::TaperShortened {
            end,
            asked_m,
            used_m,
        } => {
            assert_eq!(end, PitEnd::Entry);
            assert!((asked_m - 300.0).abs() < 1e-9);
            assert!((used_m - out.entry.taper_m).abs() < 1e-9);
        }
        ref other => panic!("{other:?}"),
    }
}

#[test]
fn a_taper_longer_than_the_run_to_the_body_is_shortened_with_a_warning() {
    // The body starts 100 m along and the entry taper asks for 300 m: it would overshoot.
    let mut spec = PitLaneSpec::beside("e1", STRAIGHT_M, Side::Left);
    spec.entry.taper_m = 300.0;
    let shape = build_pit(&spec, &ids(), &stadium()).unwrap();
    assert!(shape.warnings.iter().any(|w| matches!(
        w,
        PitWarning::TaperShortened { end: PitEnd::Entry, asked_m, .. } if (asked_m - 300.0).abs() < 1e-9
    )));
    // The lane is no longer than with the longest taper that fits (the run less a blend).
    spec.entry.taper_m = 0.25 * STRAIGHT_M - MIN_BLEND_RUN_M;
    let fitted = build_pit(&spec, &ids(), &stadium()).unwrap();
    assert!((shape.length_m - fitted.length_m).abs() < 1.0);
}
