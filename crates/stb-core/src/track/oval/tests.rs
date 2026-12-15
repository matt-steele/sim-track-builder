//! Unit tests for the parent module.
use super::*;

/// A small oval whose numbers are easy to check by hand.
fn small() -> OvalSpec {
    OvalSpec {
        straight_m: 100.0,
        radius_m: 50.0,
        width_m: 10.0,
        spacing_m: 2.0,
        turn: Turn::Left,
    }
}

fn close(a: Vec3, b: Vec3) -> bool {
    (a - b).length() < 1e-6
}

#[test]
fn default_is_valid() {
    // The defaults must always make a track.
    let line = OvalSpec::default().centreline().unwrap();
    assert!(line.len() > 100);
    assert!((line.length() - (1000.0 + 300.0 * PI)).abs() < 1e-9);
}

#[test]
fn lap_length_adds_straights_and_turns() {
    // Two straights plus a full circle's circumference.
    assert!((small().lap_length() - (200.0 + 100.0 * PI)).abs() < 1e-9);
}

#[test]
fn locate_hits_the_four_corners() {
    // End of straight 1, far side of the first turn, start of the return straight, and home.
    let o = small();
    let t = o.turn_side();
    assert!(close(o.locate(0.0).0, Vec3::default()));
    assert!(close(o.locate(100.0).0, Vec3::new(100.0, 0.0, 0.0)));
    let half_turn = 100.0 + PI * 50.0;
    let (p, f) = o.locate(half_turn);
    assert!(close(p, Vec3::new(100.0, 0.0, 0.0) + t * 100.0));
    assert!(close(f, Vec3::new(-1.0, 0.0, 0.0)));
    let (p, _) = o.locate(o.lap_length() - 1e-9);
    assert!(close(p, Vec3::default()));
    // Past the end (rounding) falls back to the start.
    assert!(close(o.locate(o.lap_length() + 1.0).0, Vec3::default()));
}

#[test]
fn samples_are_evenly_spaced_and_close_the_loop() {
    // Every neighbouring pair, including last-to-first, is within the spacing.
    let line = small().centreline().unwrap();
    for i in 0..line.len() {
        let gap = (line.wrapped(i + 1).position - line.wrapped(i).position).length();
        assert!(gap <= 2.0 + 1e-9, "gap {gap} at {i}");
    }
    assert_eq!(line.frames()[0].distance, 0.0);
}

#[test]
fn headings_are_unit_and_follow_the_path() {
    // The heading matches the direction to the next sample, closely on the arcs.
    let line = small().centreline().unwrap();
    for i in 0..line.len() {
        let f = line.wrapped(i);
        assert!((f.forward.length() - 1.0).abs() < 1e-9);
        let next = (line.wrapped(i + 1).position - f.position).normalized();
        assert!(f.forward.dot(next) > 0.998, "sample {i}");
    }
}

#[test]
fn turn_direction_flips_the_loop() {
    // A left oval bends towards the side vector, a right one away from it.
    let left = small().centreline().unwrap();
    let right = OvalSpec {
        turn: Turn::Right,
        ..small()
    }
    .centreline()
    .unwrap();
    let far = |l: &Centreline| {
        l.frames()
            .iter()
            .map(|f| f.position.z)
            .fold(0.0_f64, |a, z| if z.abs() > a.abs() { z } else { a })
    };
    assert!(far(&left) < 0.0 && far(&right) > 0.0);
    assert!((far(&left).abs() - 100.0).abs() < 1.0);
}

#[test]
fn rejects_bad_dimensions() {
    // Zero, negative, NaN and infinite values are named in the error.
    for (spec, name) in [
        (
            OvalSpec {
                straight_m: 0.0,
                ..small()
            },
            "straight length",
        ),
        (
            OvalSpec {
                radius_m: -1.0,
                ..small()
            },
            "radius",
        ),
        (
            OvalSpec {
                width_m: f64::NAN,
                ..small()
            },
            "width",
        ),
        (
            OvalSpec {
                spacing_m: f64::INFINITY,
                ..small()
            },
            "spacing",
        ),
    ] {
        assert_eq!(spec.sample_count(), Err(OvalError::NotPositive(name)));
    }
}

#[test]
fn rejects_roads_too_wide_and_too_many_samples() {
    // A road as wide as the turn's diameter, or a tiny spacing, is refused.
    assert_eq!(
        OvalSpec {
            width_m: 100.0,
            ..small()
        }
        .sample_count(),
        Err(OvalError::TooWide)
    );
    let dense = OvalSpec {
        spacing_m: 1e-6,
        ..small()
    };
    assert_eq!(dense.sample_count(), Err(OvalError::TooManySamples));
    let coarse = OvalSpec {
        spacing_m: 1000.0,
        ..small()
    };
    assert_eq!(coarse.sample_count(), Err(OvalError::SpacingTooCoarse));
}

#[test]
fn errors_describe_themselves() {
    // Each message names the problem.
    assert!(
        OvalError::NotPositive("radius")
            .to_string()
            .contains("radius")
    );
    assert!(OvalError::TooWide.to_string().contains("wider"));
    assert!(OvalError::TooManySamples.to_string().contains("more than"));
    assert!(
        OvalError::SpacingTooCoarse
            .to_string()
            .contains("fewer than")
    );
    let inner = OvalError::Centreline(CentrelineError::Empty);
    assert!(inner.to_string().contains("no samples"));
}

#[test]
fn the_start_line_is_mid_straight() {
    // Distance 0 is halfway along the first straight, heading +X; a quarter of the way
    // round the straight later, the position moves on by the same distance.
    let line = small().centreline().unwrap();
    let first = line.frames()[0];
    assert!(close(first.position, Vec3::new(50.0, 0.0, 0.0)));
    assert!(close(first.forward, Vec3::new(1.0, 0.0, 0.0)));
    assert!(close(
        line.sample_at(-30.0).position,
        Vec3::new(20.0, 0.0, 0.0)
    ));
}
