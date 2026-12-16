//! Unit tests for the parent module.
use super::*;
use crate::math::UP;
use crate::surface::CrossProfile;
use crate::track::{CentrelineSource, OvalSpec};

/// Fine sample spacing used by the tests, metres (the export's base spacing).
const FINE_M: f64 = 0.5;

/// An oval with 20 m turns (tight enough to need frames closer than 2 m) sampled every 0.5 m.
fn tight_oval() -> Centreline {
    OvalSpec {
        straight_m: 100.0,
        radius_m: 20.0,
        width_m: 14.0,
        spacing_m: FINE_M,
        ..OvalSpec::default()
    }
    .centreline()
    .unwrap()
}

/// A straight loop along +X of `count` frames every 0.5 m, each shaped by `shape`
/// (which receives the frame's distance). Its lap closes back to the start.
fn straight(count: usize, shape: impl Fn(f64, Frame) -> Frame) -> Centreline {
    let frames = (0..count)
        .map(|i| {
            let d = i as f64 * FINE_M;
            let flat = Frame::flat(
                Vec3::new(d, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                d,
                7.0,
                7.0,
            );
            shape(d, flat)
        })
        .collect();
    Centreline::new(frames, count as f64 * FINE_M).unwrap()
}

/// The gaps between consecutive frames of `line`, the last one closing the lap.
fn gaps(line: &Centreline) -> Vec<f64> {
    (0..line.len())
        .map(|i| line.lap_distance(i + 1) - line.frames()[i].distance)
        .collect()
}

/// The worst error of `thin` against every frame of `fine`: each fine frame is
/// compared with the straight span of `thin` around it.
fn worst_error(fine: &Centreline, thin: &Centreline) -> f64 {
    fine.frames()
        .iter()
        .map(|f| {
            let next = thin.frames().partition_point(|k| k.distance <= f.distance);
            let (a, b) = (thin.wrapped(next - 1), thin.wrapped(next));
            let (start, end) = (thin.frames()[next - 1].distance, thin.lap_distance(next));
            span_error(a, b, f, (f.distance - start) / (end - start), &road_edges)
        })
        .fold(0.0, f64::max)
}

#[test]
fn spec_needs_positive_finite_values() {
    // Defaults match the constants; bad values are refused.
    assert_eq!(ThinSpec::DEFAULT.tolerance_m(), DEFAULT_TOLERANCE_M);
    assert_eq!(ThinSpec::DEFAULT.max_step_m(), DEFAULT_MAX_STEP_M);
    let spec = ThinSpec::new(0.02, 3.0).unwrap();
    assert_eq!((spec.tolerance_m(), spec.max_step_m()), (0.02, 3.0));
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(ThinSpec::new(bad, 2.0), None);
        assert_eq!(ThinSpec::new(0.01, bad), None);
    }
}

#[test]
fn straights_open_up_and_tight_turns_stay_fine() {
    // The straights reach the widest gap; the 20 m turns need closer frames.
    let fine = tight_oval();
    let thin = fine.thinned(ThinSpec::DEFAULT);
    let gaps = gaps(&thin);
    let widest = gaps.iter().copied().fold(0.0, f64::max);
    let narrowest = gaps.iter().copied().fold(f64::INFINITY, f64::min);
    // The oval's samples are a shade under 0.5 m apart, so four of them fall just short of 2 m.
    assert!(
        widest > 1.9 && widest <= DEFAULT_MAX_STEP_M,
        "widest {widest}"
    );
    assert!(narrowest > FINE_M * 0.99, "narrowest {narrowest}");
    // Most of the two turns' 125 m is held at under 1.5 m.
    let fine_gaps = gaps.iter().filter(|g| **g < 1.5).count();
    assert!(fine_gaps > 60, "{fine_gaps} gaps under 1.5 m");
    assert!(
        thin.len() * 2 < fine.len(),
        "{} of {}",
        thin.len(),
        fine.len()
    );
}

#[test]
fn every_fine_frame_stays_within_the_tolerance() {
    // The thinned mesh passes within 1 cm of every point the fine one had.
    let fine = tight_oval();
    let thin = fine.thinned(ThinSpec::DEFAULT);
    assert!(worst_error(&fine, &thin) <= DEFAULT_TOLERANCE_M);
}

#[test]
fn keeps_the_start_the_lap_and_only_fine_frames() {
    // Frame 0 stays, the lap length is unchanged, and each kept frame is a fine one.
    let fine = tight_oval();
    let thin = fine.thinned(ThinSpec::DEFAULT);
    assert_eq!(thin.frames()[0], fine.frames()[0]);
    assert_eq!(thin.length(), fine.length());
    assert!(thin.frames().iter().all(|k| fine.frames().contains(k)));
}

#[test]
fn closing_seam_is_measured_like_any_other_stretch() {
    // The last kept frame is no further than the widest gap from the start, one lap on.
    let thin = tight_oval().thinned(ThinSpec::DEFAULT);
    let last = thin.frames()[thin.len() - 1].distance;
    assert!(thin.length() - last <= DEFAULT_MAX_STEP_M + 1e-9);
}

#[test]
fn a_change_in_width_keeps_frames_round_it() {
    // A 4 m widening over 2 m is not something a 2 m span can skip.
    let line = straight(80, |d, mut f| {
        f.half_width_left = 7.0 + ((d - 20.0) / 2.0).clamp(0.0, 1.0) * 4.0;
        f
    });
    let thin = line.thinned(ThinSpec::DEFAULT);
    let kept: Vec<f64> = thin.frames().iter().map(|f| f.distance).collect();
    assert!(kept.contains(&20.0) && kept.contains(&22.0), "{kept:?}");
    assert!(worst_error(&line, &thin) <= DEFAULT_TOLERANCE_M);
}

#[test]
fn a_crest_keeps_more_frames_than_a_level_straight() {
    // A sharp 1 m bump over 6 m cannot be bridged by 2 m spans.
    let level = straight(80, |_, f| f).thinned(ThinSpec::DEFAULT);
    let crest = straight(80, |d, mut f| {
        f.position = f.position + UP * (1.0 - ((d - 20.0) / 3.0).powi(2)).max(0.0);
        f
    });
    let thin = crest.thinned(ThinSpec::DEFAULT);
    assert!(
        thin.len() > level.len(),
        "{} vs {}",
        thin.len(),
        level.len()
    );
    assert!(worst_error(&crest, &thin) <= DEFAULT_TOLERANCE_M);
}

#[test]
fn a_change_in_profile_keeps_frames_round_it() {
    // Blending from flat to a crown over 3 m changes the road's shape across.
    let mut columns = [0.0; PROFILE_COLUMNS];
    columns[PROFILE_COLUMNS / 2] = 0.1;
    let crown = CrossProfile::from_columns(columns);
    let line = straight(80, |d, f| {
        let blend = ((d - 20.0) / 3.0).clamp(0.0, 1.0);
        f.with_profile(CrossProfile::FLAT.lerp(&crown, blend))
    });
    let thin = line.thinned(ThinSpec::DEFAULT);
    assert!(thin.len() > 20);
    assert!(worst_error(&line, &thin) <= DEFAULT_TOLERANCE_M);
}

#[test]
fn coarse_or_strict_settings_keep_more_frames() {
    // A tighter tolerance keeps more of the turns; frames already wider apart than the gap all stay.
    let fine = tight_oval();
    let strict = ThinSpec::new(1e-6, DEFAULT_MAX_STEP_M).unwrap();
    assert!(fine.thinned(strict).len() > fine.thinned(ThinSpec::DEFAULT).len());
    let narrow = ThinSpec::new(DEFAULT_TOLERANCE_M, FINE_M / 2.0).unwrap();
    assert_eq!(fine.thinned(narrow).len(), fine.len());
}

#[test]
fn a_one_frame_loop_is_left_alone() {
    // Nothing to skip: the single frame is the start.
    let line = straight(1, |_, f| f);
    assert_eq!(line.thinned(ThinSpec::DEFAULT), line);
}

#[test]
fn lap_distance_wraps_to_the_lap_length() {
    // Past the last frame is the first frame one lap on.
    let line = straight(4, |_, f| f);
    assert_eq!(line.lap_distance(3), 1.5);
    assert_eq!(line.lap_distance(4), 2.0);
}

#[test]
fn across_runs_from_right_edge_to_left() {
    // u = 0 is the right edge (negative lateral), u = 1 the left.
    let f = Frame::flat(Vec3::default(), Vec3::new(1.0, 0.0, 0.0), 0.0, 3.0, 5.0);
    assert_eq!(across(&f, 0.0, &road_edges), f.ground_point(-5.0));
    assert_eq!(across(&f, 1.0, &road_edges), f.ground_point(3.0));
    // Other edges are compared across instead when given.
    let wide = |_: &Frame| (-6.0, 4.0);
    assert_eq!(across(&f, 1.0, &wide), f.ground_point(4.0));
}

#[test]
fn thinned_with_keeps_frames_where_the_wider_edge_bends() {
    // A plain straight thins to 2 m steps; an edge that steps out between 10 m and
    // 11 m (as a kerb's taper does) keeps the frames at both bends.
    let line = straight(80, |_, f| f);
    let plain = line.thinned(ThinSpec::DEFAULT);
    let bend = |f: &Frame| {
        let out = (f.distance - 10.0).clamp(0.0, 1.0);
        (-f.half_width_right, f.half_width_left + out)
    };
    let kept = line.thinned_with(ThinSpec::DEFAULT, &bend);
    let at = |l: &Centreline, d: f64| l.frames().iter().any(|f| (f.distance - d).abs() < 1e-9);
    assert!(at(&kept, 10.0) && at(&kept, 11.0));
    assert!(!at(&plain, 11.0));
    // With the road's own edges it is exactly the plain thinning.
    let same = line.thinned_with(ThinSpec::DEFAULT, &road_edges);
    assert_eq!(same, plain);
}
