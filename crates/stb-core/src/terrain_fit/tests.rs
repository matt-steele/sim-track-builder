//! Unit tests for the parent module and its steps.
use super::report::steep_stretches;
use super::select::{index_of, select_markers};
use super::*;
use crate::surface::{Ends, MonotoneCubic};

/// A smooth hill: `n` samples of a half sine 20 m high.
fn hill(n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| 20.0 * (std::f64::consts::PI * i as f64 / (n - 1) as f64).sin())
        .collect()
}

/// An open profile over `heights`, 2 m apart.
fn open(heights: &[f64]) -> GroundProfile<'_> {
    GroundProfile {
        heights_m: heights,
        length_m: 2.0 * (heights.len() - 1) as f64,
        closed: false,
    }
}

#[test]
fn default_spec_is_valid() {
    assert!(FitSpec::default().check().is_ok());
}

#[test]
fn spec_check_names_the_bad_setting() {
    // Each setting out of range is refused with its own message.
    let base = FitSpec::default();
    let band = FitSpec {
        band_m: -1.0,
        ..base
    };
    let nan = FitSpec {
        band_m: f64::NAN,
        ..base
    };
    let grade = FitSpec {
        max_grade: 0.0,
        ..base
    };
    let steep = FitSpec {
        max_grade: 0.9,
        ..base
    };
    let gap = FitSpec {
        max_gap_m: 0.5,
        ..base
    };
    for spec in [band, nan, grade, steep, gap] {
        assert!(matches!(spec.check(), Err(FitError::BadSpec(_))));
    }
    assert!(band.check().unwrap_err().to_string().contains("band"));
}

#[test]
fn bad_samples_error_reads_plainly() {
    assert!(FitError::BadSamples.to_string().contains("ground"));
}

#[test]
fn spacing_divides_a_circuit_evenly_and_spans_a_section() {
    let heights = [0.0; 10];
    let closed = GroundProfile {
        heights_m: &heights,
        length_m: 100.0,
        closed: true,
    };
    assert_eq!(closed.spacing_m(), 10.0);
    let section = GroundProfile {
        closed: false,
        ..closed
    };
    assert!((section.spacing_m() - 100.0 / 9.0).abs() < 1e-12);
}

#[test]
fn profile_check_refuses_too_few_or_non_finite_samples() {
    let few = [0.0; 2];
    assert_eq!(open(&few).check(), Err(FitError::BadSamples));
    let nan = [0.0, 1.0, f64::NAN, 3.0];
    assert_eq!(open(&nan).check(), Err(FitError::BadSamples));
    let ok = [0.0; 5];
    assert!(open(&ok).check().is_ok());
    let no_length = GroundProfile {
        length_m: 0.0,
        ..open(&ok)
    };
    assert_eq!(no_length.check(), Err(FitError::BadSamples));
}

#[test]
fn limit_grade_cuts_a_spike_on_both_sides() {
    // A 10 m spike on level ground with a 10 % grade over 2 m steps: no step above 0.2 m.
    let mut h = vec![0.0; 21];
    h[10] = 10.0;
    limit_grade(&mut h, 2.0, 0.1, false);
    assert!(h.windows(2).all(|w| (w[1] - w[0]).abs() <= 0.2 + 1e-12));
    // The spike is cut down to what one step may climb.
    assert!((h[10] - 0.2).abs() < 1e-12);
}

#[test]
fn limit_grade_keeps_a_gentle_profile_and_a_short_one() {
    let mut gentle = vec![0.0, 0.1, 0.2, 0.3];
    limit_grade(&mut gentle, 2.0, 0.12, false);
    assert_eq!(gentle, vec![0.0, 0.1, 0.2, 0.3]);
    let mut one = vec![5.0];
    limit_grade(&mut one, 2.0, 0.12, true);
    assert_eq!(one, vec![5.0]);
}

#[test]
fn limit_grade_settles_the_seam_of_a_circuit() {
    // A step across the start line is limited too.
    let mut h = vec![0.0, 0.0, 0.0, 10.0, 10.0, 10.0];
    limit_grade(&mut h, 2.0, 0.25, true);
    let n = h.len();
    for i in 0..n {
        assert!((h[i] - h[(i + 1) % n]).abs() <= 0.5 + 1e-12);
    }
}

#[test]
fn index_of_rounds_and_clamps_on_a_section_and_wraps_on_a_circuit() {
    assert_eq!(index_of(5.0, 2.0, 10, false), 3);
    assert_eq!(index_of(-3.0, 2.0, 10, false), 0);
    assert_eq!(index_of(500.0, 2.0, 10, false), 9);
    // A circuit's lap is 20 m: 19.5 m is nearest the start line again, not the last sample.
    assert_eq!(index_of(19.5, 2.0, 10, true), 0);
    assert_eq!(index_of(5.0, 2.0, 10, true), 3);
}

#[test]
fn flat_ground_needs_only_the_end_markers() {
    let h = vec![3.0; 30];
    let markers = fit_profile(&open(&h), &[], &FitSpec::default()).unwrap();
    assert_eq!(markers.len(), 2);
    assert_eq!(markers[0].s, 0.0);
    assert!((markers[1].s - 58.0).abs() < 1e-9);
    assert!(markers.iter().all(|m| (m.height_m - 3.0).abs() < 1e-12));
}

#[test]
fn a_hill_gets_markers_and_the_road_stays_in_the_band() {
    let h = hill(101);
    let ground = open(&h);
    let spec = FitSpec {
        max_grade: 0.5,
        max_gap_m: 1000.0,
        ..FitSpec::default()
    };
    let markers = fit_profile(&ground, &[], &spec).unwrap();
    assert!(markers.len() > 3 && markers.len() < 40);
    // The curve through the markers is within the band of the (grade-limited) ground.
    let knots: Vec<(f64, f64)> = markers.iter().map(|m| (m.s, m.height_m)).collect();
    let curve = MonotoneCubic::new(&knots, Ends::Clamped).unwrap();
    for (i, g) in h.iter().enumerate() {
        assert!((curve.value(i as f64 * 2.0) - g).abs() <= spec.band_m + 1e-9);
    }
}

#[test]
fn a_wider_band_needs_fewer_markers() {
    let h = hill(101);
    let tight = FitSpec {
        band_m: 0.1,
        max_grade: 0.5,
        max_gap_m: 1000.0,
        ..FitSpec::default()
    };
    let loose = FitSpec {
        band_m: 3.0,
        ..tight
    };
    let many = fit_profile(&open(&h), &[], &tight).unwrap().len();
    let few = fit_profile(&open(&h), &[], &loose).unwrap().len();
    assert!(few < many);
}

#[test]
fn the_grade_limit_flattens_a_sheer_wall() {
    let mut h = vec![0.0; 20];
    h.extend(vec![30.0; 20]);
    let markers = fit_profile(&open(&h), &[], &FitSpec::default()).unwrap();
    for pair in markers.windows(2) {
        let grade = (pair[1].height_m - pair[0].height_m).abs() / (pair[1].s - pair[0].s);
        assert!(grade <= DEFAULT_MAX_GRADE + 1e-9);
    }
}

#[test]
fn the_widest_gap_adds_markers_on_flat_ground() {
    let h = vec![0.0; 201];
    let spec = FitSpec {
        max_gap_m: 50.0,
        ..FitSpec::default()
    };
    let markers = fit_profile(&open(&h), &[], &spec).unwrap();
    assert!(markers.windows(2).all(|p| p[1].s - p[0].s <= 50.0 + 1e-9));
    assert!(markers.len() >= 9);
}

#[test]
fn a_circuit_closes_and_fills_its_last_gap() {
    let h: Vec<f64> = (0..100)
        .map(|i| 5.0 * (std::f64::consts::TAU * f64::from(i) / 100.0).sin())
        .collect();
    let ground = GroundProfile {
        heights_m: &h,
        length_m: 200.0,
        closed: true,
    };
    let spec = FitSpec {
        max_gap_m: 40.0,
        ..FitSpec::default()
    };
    let markers = fit_profile(&ground, &[], &spec).unwrap();
    assert!(markers.iter().all(|m| m.s < 200.0));
    let last = markers.last().unwrap().s;
    assert!(200.0 - last <= 40.0 + 1e-9);
    assert!(markers.windows(2).all(|p| p[1].s - p[0].s <= 40.0 + 1e-9));
}

#[test]
fn a_pinned_marker_is_kept_exactly() {
    let h = vec![0.0; 51];
    let pin = FitMarker {
        s: 50.0,
        height_m: 2.0,
    };
    let markers = fit_profile(&open(&h), &[pin], &FitSpec::default()).unwrap();
    assert!(markers.iter().any(|m| m.s == 50.0 && m.height_m == 2.0));
}

#[test]
fn fit_profile_refuses_a_bad_spec_and_bad_samples() {
    let h = vec![0.0; 10];
    let bad = FitSpec {
        band_m: -1.0,
        ..FitSpec::default()
    };
    assert!(fit_profile(&open(&h), &[], &bad).is_err());
    let few = [0.0; 2];
    assert_eq!(
        fit_profile(&open(&few), &[], &FitSpec::default()),
        Err(FitError::BadSamples)
    );
}

#[test]
fn select_markers_never_crowds_two_markers() {
    // A zig-zag at every sample cannot put markers closer than the minimum gap.
    let h: Vec<f64> = (0..60)
        .map(|i| if i % 2 == 0 { 0.0 } else { 3.0 })
        .collect();
    let ground = open(&h);
    let spec = FitSpec {
        max_grade: 0.5,
        ..FitSpec::default()
    };
    let picked = select_markers(&h, &ground, &[], &spec);
    assert!(
        picked
            .windows(2)
            .all(|p| (p[1] - p[0]) as f64 * 2.0 >= MIN_MARKER_GAP_M)
    );
}

#[test]
fn steep_stretches_join_neighbouring_steps_and_find_the_worst_grade() {
    // 2 m samples: a 30 % climb over two steps, a gentle run, then a 50 % drop.
    let h = [0.0, 0.6, 1.2, 1.3, 1.4, 0.4, 0.4];
    let found = steep_stretches(&h, 2.0, false, 0.2);
    assert_eq!(found.len(), 2);
    assert_eq!((found[0].start_s, found[0].end_s), (0.0, 4.0));
    assert!((found[0].max_grade - 0.3).abs() < 1e-12);
    assert_eq!((found[1].start_s, found[1].end_s), (8.0, 10.0));
    assert!((found[1].max_grade - 0.5).abs() < 1e-12);
}

#[test]
fn a_gentle_road_has_no_steep_stretches_and_a_circuit_checks_its_seam() {
    assert!(steep_stretches(&[0.0, 0.1, 0.2, 0.3], 2.0, false, 0.2).is_empty());
    assert!(steep_stretches(&[0.0], 2.0, false, 0.2).is_empty());
    // Open, the step from the last sample back to the first is not driven; closed, it is.
    let h = [0.0, 0.0, 0.0, 2.0];
    assert_eq!(steep_stretches(&h, 2.0, false, 0.2).len(), 1);
    let closed = steep_stretches(&h, 2.0, true, 0.2);
    assert_eq!(closed.len(), 1);
    assert_eq!((closed[0].start_s, closed[0].end_s), (4.0, 8.0));
}
