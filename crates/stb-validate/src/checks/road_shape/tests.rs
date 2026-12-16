//! Unit tests for the parent module.
use stb_core::acdata::{AiParams, write_fast_lane};
use stb_core::surface::{ElevationAnchor, ElevationBaseline, Ends};
use stb_core::track::{Centreline, CentrelineSource, OvalSpec};

use super::*;
use crate::testing::{Fixture, ai_point, mentions};

/// The default oval's lap length, metres.
fn lap() -> f64 {
    OvalSpec::default().centreline().unwrap().length()
}

/// The default oval raised through `anchors`, exported.
fn hilly(anchors: &[ElevationAnchor]) -> Fixture {
    let surface = ElevationBaseline::new(anchors, Ends::Periodic { period: lap() }).unwrap();
    Fixture::lifted_oval("hilly", &surface)
}

#[test]
fn a_level_or_gentle_track_has_no_warnings() {
    // The flat oval, and a 5 m rise over half a lap, drive fine.
    assert!(Fixture::oval("flat").run(&RoadShape).is_empty());
    let gentle = hilly(&[
        ElevationAnchor::level(0.0, 0.0),
        ElevationAnchor::level(lap() / 2.0, 5.0),
    ]);
    assert!(
        gentle.run(&RoadShape).is_empty(),
        "{:?}",
        gentle.run(&RoadShape)
    );
    assert_eq!(RoadShape.id(), "road-shape");
    assert!(RoadShape.description().contains("crest"));
}

#[test]
fn a_steep_sharp_hill_warns_about_grade_and_crest() {
    // Up 30 m in 60 m and straight back down: 75% at its steepest, with a 20 m radius top.
    let steep = hilly(&[
        ElevationAnchor::level(0.0, 0.0),
        ElevationAnchor::level(60.0, 30.0),
        ElevationAnchor::level(120.0, 0.0),
    ]);
    let found = steep.run(&RoadShape);
    assert!(mentions(&found, "climbs or drops"), "{found:?}");
    assert!(mentions(&found, "vertical radius"), "{found:?}");
    assert!(!mentions(&found, "banking"), "{found:?}");
}

#[test]
fn a_banking_that_flips_quickly_warns_about_twist() {
    // From 3 m up on the left to level in 20 m: a quarter cross slope gone in a few car lengths.
    let twisty = hilly(&[
        ElevationAnchor {
            s: 0.0,
            left_m: 3.0,
            right_m: 0.0,
        },
        ElevationAnchor::level(20.0, 0.0),
        ElevationAnchor {
            s: 40.0,
            left_m: 0.0,
            right_m: 3.0,
        },
        ElevationAnchor::level(lap() / 2.0, 0.0),
    ]);
    let found = twisty.run(&RoadShape);
    assert!(mentions(&found, "banking changes"), "{found:?}");
}

#[test]
fn a_pit_lane_under_the_road_needs_clearance() {
    // A pit lane 3 m under the oval's first straight is too low; 6 m under is fine.
    let track = Fixture::oval("pit");
    let flat = OvalSpec::default().centreline().unwrap();
    let under = |depth: f64| {
        let frames: Vec<_> = flat.frames()[..40]
            .iter()
            .map(|f| {
                let mut f = *f;
                f.position.y -= depth;
                f
            })
            .collect();
        let loop_ = Centreline::new(frames, flat.length()).unwrap();
        write_fast_lane(&loop_, &AiParams::default()).unwrap()
    };
    track.write("ai/pit_lane.ai", under(3.0));
    let found = track.run(&RoadShape);
    assert!(mentions(&found, "pit lane passes 3.0 m"), "{found:?}");
    track.write("ai/pit_lane.ai", under(6.0));
    assert!(!mentions(&track.run(&RoadShape), "pit lane"));
}

#[test]
fn profiles_measure_round_the_loop() {
    // Four points on a 40 m square: runs wrap, and a run longer than the loop finds nothing.
    let line = [
        ai_point(0.0, 0.0, 0.0),
        ai_point(10.0, 0.0, 10.0),
        ai_point(10.0, 10.0, 20.0),
        ai_point(0.0, 10.0, 30.0),
    ];
    let p = Profile::new(&line, true);
    assert_eq!(p.length, 40.0);
    assert_eq!(p.run(3, 0), 10.0);
    assert_eq!(p.reach(3, 15.0, false), Some(1));
    assert_eq!(p.reach(0, 15.0, true), Some(2));
    assert_eq!(p.reach(0, 50.0, false), None);
    assert_eq!(p.y(0), 0.0);
}

#[test]
fn probes_need_room_and_a_road() {
    // No road meshes: no twist; a point hugging the edge or with no heading: no slope.
    let line: Vec<_> = (0..12)
        .map(|i| ai_point(f64::from(i) * 5.0, 0.0, i as f32 * 5.0))
        .collect();
    let p = Profile::new(&line, true);
    let empty = RoadSurface::default();
    assert_eq!(fastest_twist(&p, &empty), None);
    let mut tight = line.clone();
    tight[0].left = 0.1;
    assert_eq!(cross_slope(&Profile::new(&tight, true), &empty, 0), None);
    tight[1].forward = stb_core::math::Vec3::default();
    tight[1].left = 5.0;
    tight[1].right = 5.0;
    assert_eq!(cross_slope(&Profile::new(&tight, true), &empty, 1), None);
}

#[test]
fn warnings_name_the_place_and_the_limit() {
    // Each message carries the measured value, the place and the rule.
    assert!(warn_grade(120.0, 0.25).to_string().contains("25%"));
    assert!(
        warn_crest(40.0, 30.0)
            .to_string()
            .contains("30 m vertical radius")
    );
    assert!(
        warn_twist(10.0, 0.02)
            .to_string()
            .contains("2.0% per metre")
    );
    assert!(warn_clearance(5.0, 3.0).to_string().contains("4.5 m"));
}

#[test]
fn banking_probes_under_a_bridge_read_the_lower_road() {
    // A level road at 0 m with a bridge deck at 7 m over it: the line at 0 m sees no banking.
    use stb_core::kn5::{Kn5, Node, Vertex};
    let deck = |name: &str, y: f32| {
        let mut m = crate::testing::mesh(4);
        for (v, (x, z)) in
            m.vertices
                .iter_mut()
                .zip([(0.0, -5.0), (20.0, -5.0), (20.0, 5.0), (0.0, 5.0)])
        {
            *v = Vertex {
                position: [x, y, z],
                ..Vertex::default()
            };
        }
        m.indices = vec![0, 1, 2, 0, 2, 3];
        Node::mesh(name, m)
    };
    let mut kn5 = Kn5::default();
    kn5.root.children = vec![deck("1ROAD", 0.0), deck("2ROAD", 7.0)];
    let road = RoadSurface::road_from_kn5s([&kn5]);
    let line: Vec<_> = (0..4)
        .map(|i| ai_point(f64::from(i) * 3.0 + 1.0, 0.3, i as f32 * 3.0))
        .collect();
    assert_eq!(cross_slope(&Profile::new(&line, true), &road, 1), Some(0.0));
}

#[test]
fn open_profiles_stop_at_their_ends() {
    // The same four points as an open line (T-071): no closing step, no wrapping.
    let line = [
        ai_point(0.0, 0.0, 0.0),
        ai_point(10.0, 0.0, 10.0),
        ai_point(10.0, 10.0, 20.0),
        ai_point(0.0, 10.0, 30.0),
    ];
    let p = Profile::new(&line, false);
    assert_eq!(p.length, 30.0);
    assert_eq!(p.run(3, 0), -30.0);
    assert_eq!(p.reach(1, 15.0, false), Some(3));
    assert_eq!(p.reach(3, 15.0, false), None);
    assert_eq!(p.reach(0, 5.0, true), None);
    assert_eq!(p.step(2, 1, true), Some(1));
}

#[test]
fn the_hillclimb_has_a_drivable_road() {
    let fx = crate::testing::Fixture::hillclimb("hillclimb");
    assert!(fx.errors(&RoadShape).is_empty());
}
