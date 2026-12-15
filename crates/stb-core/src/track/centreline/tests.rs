//! Unit tests for the parent module.
use super::*;

/// A frame heading +X at the origin, 7 m either side.
fn frame() -> Frame {
    Frame::flat(Vec3::default(), Vec3::new(5.0, 0.0, 0.0), 2.0, 7.0, 7.0)
}

#[test]
fn flat_frame_has_unit_orthogonal_axes() {
    // Heading +X, the side vector is UP × X = -Z.
    let f = frame();
    assert_eq!(f.forward, Vec3::new(1.0, 0.0, 0.0));
    assert_eq!(f.side, Vec3::new(0.0, 0.0, -1.0));
    assert_eq!(f.forward.dot(f.side), 0.0);
}

#[test]
fn point_at_and_width() {
    // Positive lateral offsets go towards the side vector.
    let f = frame();
    assert_eq!(f.point_at(3.0), Vec3::new(0.0, 0.0, -3.0));
    assert_eq!(f.width(), 14.0);
}

#[test]
fn loop_accessors_wrap() {
    // Indexing past the end wraps to the first frame.
    let a = frame();
    let b = Frame::flat(
        Vec3::new(9.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        9.0,
        6.0,
        8.0,
    );
    let line = Centreline::new(vec![a, b], 18.0).unwrap();
    assert_eq!(
        (line.len(), line.is_empty(), line.length()),
        (2, false, 18.0)
    );
    assert_eq!(line.frames().len(), 2);
    assert_eq!(line.wrapped(2), &a);
    assert_eq!(line.wrapped(3), &b);
    assert_eq!(line.mean_width(), 14.0);
}

#[test]
fn refuses_empty_loops_and_bad_lengths() {
    // No frames, or a length that is not a positive number, is an error.
    assert_eq!(Centreline::new(vec![], 10.0), Err(CentrelineError::Empty));
    for length in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            Centreline::new(vec![frame()], length),
            Err(CentrelineError::BadLength)
        );
    }
    assert!(CentrelineError::Empty.to_string().contains("no samples"));
    assert!(CentrelineError::BadLength.to_string().contains("positive"));
}

#[test]
fn sample_at_interpolates_and_wraps() {
    // A square-ish 4-sample loop of length 40: halfway between samples is the midpoint.
    let at = |i: usize, x: f64, z: f64| {
        Frame::flat(
            Vec3::new(x, 0.0, z),
            Vec3::new(1.0, 0.0, 0.0),
            i as f64 * 10.0,
            5.0,
            5.0,
        )
    };
    let line = Centreline::new(
        vec![
            at(0, 0.0, 0.0),
            at(1, 10.0, 0.0),
            at(2, 20.0, 0.0),
            at(3, 30.0, 0.0),
        ],
        40.0,
    )
    .unwrap();
    assert_eq!(line.sample_at(5.0).position, Vec3::new(5.0, 0.0, 0.0));
    assert_eq!(line.sample_at(5.0).distance, 5.0);
    // Between the last sample and the first, the loop closes (here back through x = 40 -> 0 lerp).
    assert_eq!(line.sample_at(35.0).position, Vec3::new(15.0, 0.0, 0.0));
    // Negative distances wrap: -10 is 30 m into the lap.
    assert_eq!(line.sample_at(-10.0), line.sample_at(30.0));
    assert_eq!(line.sample_at(41.0).distance, 1.0);
    assert_eq!(line.sample_at(0.0).half_width_left, 5.0);
}
