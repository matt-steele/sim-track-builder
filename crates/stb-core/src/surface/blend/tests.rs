//! Unit tests for the parent module.
use super::super::{Pivot, ProfileCurve, ProfilePreset};
use super::*;
use crate::surface::ElevationAnchor;

/// Tolerance for exact-arithmetic results.
const EPS: f64 = 1e-12;
/// Lap length of the test circuit, metres.
const LAP: f64 = 1000.0;
/// The closed test lap.
const CLOSED: Ends = Ends::Periodic { period: LAP };

/// A preset's columns, pivoted on the centre.
fn shape(preset: ProfilePreset) -> CrossProfile {
    ProfileCurve::new(&preset.points(), Pivot::Centre)
        .unwrap()
        .columns()
}

/// Five slices round the lap: crowned, camber right, flat, camber left, crowned.
fn five() -> ProfileBlend {
    let anchors = [
        (600.0, ProfilePreset::CamberLeft),
        (0.0, ProfilePreset::Crowned),
        (200.0, ProfilePreset::CamberRight),
        (400.0, ProfilePreset::Flat),
        (800.0, ProfilePreset::Crowned),
    ]
    .map(|(s, p)| ProfileAnchor {
        s,
        profile: shape(p),
    });
    ProfileBlend::new(&anchors, CrossProfile::FLAT, CLOSED).unwrap()
}

#[test]
fn no_slices_use_the_default_shape() {
    // The card's default everywhere, and nothing to dirty.
    let crown = shape(ProfilePreset::Crowned);
    let blend = ProfileBlend::new(&[], crown, CLOSED).unwrap();
    assert_eq!(blend.at(123.0), crown);
    assert!(blend.positions().is_empty());
    assert_eq!(blend.dirty(0), LapRange::Empty);
}

#[test]
fn passes_through_every_slice_in_lap_order() {
    // Sorted, and each slice's own shape at its place.
    let blend = five();
    assert_eq!(blend.positions(), &[0.0, 200.0, 400.0, 600.0, 800.0]);
    let at = blend.at(200.0);
    for (a, b) in at
        .columns()
        .iter()
        .zip(shape(ProfilePreset::CamberRight).columns())
    {
        assert!((a - b).abs() < EPS);
    }
}

#[test]
fn blends_without_overshoot_and_wraps_the_lap() {
    // Between camber right (−4% right edge) and flat, the right edge stays between them.
    let blend = five();
    for s in (200..=400).step_by(10) {
        let right = blend.at(f64::from(s)).value(1.0);
        assert!((-0.04 - EPS..=EPS).contains(&right), "{s}: {right}");
    }
    // Across the start line both crowned slices meet: crowned all the way through.
    let wrapped = blend.at(900.0);
    assert!((wrapped.value(-1.0) + 0.02).abs() < EPS);
    assert_eq!(blend.at(1000.0 + 50.0), blend.at(50.0));
}

#[test]
fn open_sections_hold_the_end_shapes() {
    // Beyond the last slice its shape holds.
    let anchors = [
        ProfileAnchor {
            s: 10.0,
            profile: CrossProfile::FLAT,
        },
        ProfileAnchor {
            s: 90.0,
            profile: shape(ProfilePreset::CamberLeft),
        },
    ];
    let blend = ProfileBlend::new(&anchors, CrossProfile::FLAT, Ends::Clamped).unwrap();
    assert!((blend.at(500.0).value(-1.0) + 0.04).abs() < EPS);
    assert!(blend.at(-50.0).is_flat());
}

#[test]
fn refuses_two_slices_at_one_place() {
    // A column curve cannot have two values at one place.
    let anchors = [ProfileAnchor {
        s: 5.0,
        profile: CrossProfile::FLAT,
    }; 2];
    assert_eq!(
        ProfileBlend::new(&anchors, CrossProfile::FLAT, CLOSED),
        Err(CurveError::Duplicate)
    );
}

#[test]
fn moving_a_slice_changes_nothing_outside_its_dirty_range() {
    // Move slice 2 and compare the shape all round the lap.
    let before = five();
    let mut moved = [0.0, 200.0, 430.0, 600.0, 800.0].map(|s| ProfileAnchor {
        s,
        profile: CrossProfile::FLAT,
    });
    for (a, p) in moved.iter_mut().zip([
        ProfilePreset::Crowned,
        ProfilePreset::CamberRight,
        ProfilePreset::Flat,
        ProfilePreset::CamberLeft,
        ProfilePreset::Crowned,
    ]) {
        a.profile = shape(p);
    }
    let after = ProfileBlend::new(&moved, CrossProfile::FLAT, CLOSED).unwrap();
    let (was, now) = (before.dirty(2), after.dirty(2));
    for s in (0..1000).step_by(5) {
        let s = f64::from(s);
        if !was.contains(s) && !now.contains(s) {
            assert_eq!(before.at(s), after.at(s), "{s}");
        }
    }
}

#[test]
fn the_profiled_surface_stacks_the_profile_on_the_baseline() {
    // A 5 m baseline with crowned slices: the edges sit 2% of the half-width lower.
    let baseline = ElevationBaseline::new(&[ElevationAnchor::level(0.0, 5.0)], CLOSED).unwrap();
    let surface = ProfiledSurface::new(baseline.clone(), five());
    assert_eq!(surface.baseline(), &baseline);
    assert_eq!(surface.profile_blend(), &five());
    assert_eq!(surface.section(0.0), Section::level(5.0));
    assert_eq!(surface.section_slope(10.0), Section::default());
    assert!((surface.height(0.0, 0.0, 6.0, 6.0) - 5.0).abs() < EPS);
    assert!((surface.height(0.0, 6.0, 6.0, 6.0) - 4.88).abs() < EPS);
    // Each edit kind goes to its own part.
    assert_eq!(
        surface.dirty_range(SurfaceEdit::Elevation(0)),
        LapRange::Whole
    );
    assert_eq!(
        surface.dirty_range(SurfaceEdit::Profile(2)),
        LapRange::Span {
            from: 0.0,
            to: 800.0
        }
    );
}
