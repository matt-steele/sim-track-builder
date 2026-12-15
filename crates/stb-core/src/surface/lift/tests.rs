//! Unit tests for the parent module.
use super::*;
use crate::math::Vec3;
use crate::surface::{ElevationAnchor, ElevationBaseline, Ends, FlatSurface};
use crate::track::{CentrelineSource, OvalSpec};

/// Tolerance for results that go through the curve maths.
const EPS: f64 = 1e-9;

/// The default oval as a flat centreline.
fn oval() -> Centreline {
    OvalSpec::default().centreline().unwrap()
}

/// A baseline rising from 0 m at the start to 10 m halfway round and back.
fn hill(line: &Centreline) -> ElevationBaseline {
    let half = line.length() / 2.0;
    let anchors = [
        ElevationAnchor::level(0.0, 0.0),
        ElevationAnchor::level(half, 10.0),
    ];
    ElevationBaseline::new(
        &anchors,
        Ends::Periodic {
            period: line.length(),
        },
    )
    .unwrap()
}

#[test]
fn a_flat_surface_leaves_the_centreline_unchanged() {
    // Lifting onto the level road gives back the same frames.
    let line = oval();
    let lifted = lift(&line, &FlatSurface).unwrap();
    assert_eq!(lifted.len(), line.len());
    for (a, b) in line.frames().iter().zip(lifted.frames()) {
        assert!((a.position - b.position).length() < EPS);
        assert!((a.forward - b.forward).length() < EPS);
        assert_eq!(b.cross_slope, 0.0);
    }
    assert!((lifted.length_3d() - line.length()).abs() < EPS);
}

#[test]
fn heights_follow_the_baseline_and_headings_tilt_with_the_grade() {
    // Halfway round is the top of the hill; on the way up the heading points up.
    let line = oval();
    let lifted = lift(&line, &hill(&line)).unwrap();
    // Between samples the height is interpolated linearly, so allow a millimetre.
    let top = lifted.sample_at(line.length() / 2.0);
    assert!((top.position.y - 10.0).abs() < 1e-3);
    let climbing = lifted.sample_at(line.length() / 4.0);
    assert!(climbing.forward.y > 0.0);
    assert!((climbing.forward.length() - 1.0).abs() < EPS);
    // The side stays level, and the plan position is untouched.
    assert!(climbing.side.y.abs() < EPS);
    let flat = line.sample_at(line.length() / 4.0);
    assert!((climbing.position.x - flat.position.x).abs() < EPS);
    // Climbing makes the 3D lap longer than the plan lap.
    assert!(lifted.length_3d() > line.length());
}

#[test]
fn split_edges_bank_the_road_by_shearing() {
    // Left edge 1 m up, right edge level: the left edge point sits 1 m higher.
    let line = oval();
    let anchors = [ElevationAnchor {
        s: 0.0,
        left_m: 1.0,
        right_m: 0.0,
    }];
    let banked = ElevationBaseline::new(
        &anchors,
        Ends::Periodic {
            period: line.length(),
        },
    )
    .unwrap();
    let lifted = lift(&line, &banked).unwrap();
    let f = lifted.frames()[0];
    let left_edge = f.point_at(f.half_width_left);
    let right_edge = f.point_at(-f.half_width_right);
    assert!((left_edge.y - 1.0).abs() < EPS);
    assert!(right_edge.y.abs() < EPS);
    // The footprint is the map's: edge points keep their plan offsets.
    let plan = line.frames()[0].point_at(f.half_width_left);
    assert!((Vec3::new(left_edge.x, 0.0, left_edge.z) - plan).length() < EPS);
}

#[test]
fn lift_frame_levels_a_tilted_input_before_adding_the_grade() {
    // A frame that already climbs is re-tilted from its plan heading, not stacked.
    let tilted = Frame::flat(Vec3::default(), Vec3::new(1.0, 1.0, 0.0), 0.0, 5.0, 5.0);
    let lifted = lift_frame(&tilted, &FlatSurface);
    assert!((lifted.forward - Vec3::new(1.0, 0.0, 0.0)).length() < EPS);
}

#[test]
fn tilt_to_grade_follows_raised_points() {
    // Raise the oval's frames on a ramp by hand, then tilt: headings climb with it.
    let line = oval();
    let lap = line.length();
    let raised: Vec<Frame> = line
        .frames()
        .iter()
        .map(|f| {
            let mut f = *f;
            f.position.y = (f.distance / lap * std::f64::consts::TAU).sin() * 5.0;
            f
        })
        .collect();
    let tilted = tilt_to_grade(&Centreline::new(raised, lap).unwrap()).unwrap();
    let start = tilted.frames()[0];
    let expected = 5.0 * std::f64::consts::TAU / lap;
    assert!((start.forward.y / start.forward.dot(start.forward).sqrt() - expected).abs() < 1e-3);
    assert_eq!(start.position, tilted.frames()[0].position);
    // One frame alone has no neighbours to climb towards.
    let single = Centreline::new(vec![line.frames()[0]], lap).unwrap();
    assert_eq!(tilt_to_grade(&single).unwrap().frames()[0].forward.y, 0.0);
}

#[test]
fn lift_frames_raises_an_open_run() {
    // The same lift without a loop: each frame goes to the surface's height.
    let line = oval();
    let surface = hill(&line);
    let run = lift_frames(&line.frames()[..3], &surface);
    assert_eq!(run.len(), 3);
    assert_eq!(run[0].position.y, surface.section(0.0).left_m);
}

/// Camber right pinned at its left edge, everywhere on the lap of `line`.
fn cambered(line: &Centreline) -> crate::surface::ProfiledSurface {
    use crate::surface::{
        CrossProfile, Pivot, ProfileAnchor, ProfileBlend, ProfileCurve, ProfilePreset,
        ProfiledSurface,
    };
    let lap = Ends::Periodic {
        period: line.length(),
    };
    let shape = ProfileCurve::new(&ProfilePreset::CamberRight.points(), Pivot::LeftEdge)
        .unwrap()
        .columns();
    let blend = ProfileBlend::new(
        &[ProfileAnchor {
            s: 0.0,
            profile: shape,
        }],
        CrossProfile::FLAT,
        lap,
    )
    .unwrap();
    ProfiledSurface::new(ElevationBaseline::new(&[], lap).unwrap(), blend)
}

#[test]
fn profiles_ride_on_the_lifted_frames_and_move_an_edge_pinned_centre() {
    // Pinned at the left edge, the centre drops by 4% of the half-width and the right edge by 8%.
    let line = oval();
    let lifted = lift(&line, &cambered(&line)).unwrap();
    for f in lifted.frames().iter().step_by(25) {
        let half = f.half_width_left;
        assert!((f.position.y + 0.04 * half).abs() < EPS);
        assert!(f.point_at(half).y.abs() < EPS);
        assert!((f.point_at(-f.half_width_right).y + 0.08 * half).abs() < EPS);
        assert_eq!(f.cross_slope, 0.0);
    }
}

#[test]
fn surfaces_without_slices_are_flat_across() {
    // The trait's default profile is flat, and height is the baseline line alone.
    use crate::surface::RoadSurface;
    assert!(FlatSurface.profile(10.0).is_flat());
    assert_eq!(FlatSurface.height(10.0, 3.0, 5.0, 5.0), 0.0);
    let line = oval();
    let hilly = hill(&line);
    let half = line.length() / 2.0;
    assert!((hilly.height(half, 2.0, 5.0, 5.0) - 10.0).abs() < EPS);
}
