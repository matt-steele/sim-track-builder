//! Unit tests for the parent module: where the seam sits at a profiled road edge and
//! beside a kerb.
use super::tests::{point, trap};
use super::*;
use crate::kerb::{KerbBands, KerbProfile, KerbSpan};
use crate::layout::{Station, station_s};
use crate::pit::Side;
use crate::pit::test_support::{ROAD_WIDTH_M, ids, stadium};
use crate::surface::FlatSurface;

/// A 1.5 m kerb on `side` from `start_s` for `length_m` on the stadium's lap.
fn kerb(side: Side, start_s: f64, length_m: f64) -> KerbBands {
    let layout = stadium();
    KerbBands {
        spans: vec![KerbSpan {
            side,
            start_s,
            length_m,
            width_m: 1.5,
            height_m: 0.05,
            shape: KerbProfile::Rounded.shape(),
        }],
        lap_m: layout.length_m,
        closed: layout.closed,
    }
}

#[test]
fn default_heights_start_from_a_profiled_edge() {
    // A 2% crown everywhere: the seam sits 12 cm down at the edge and the ground keeps falling outward.
    use crate::surface::{
        CrossProfile, ElevationBaseline, Ends, Pivot, ProfileAnchor, ProfileBlend, ProfileCurve,
        ProfilePreset, ProfiledSurface,
    };
    let layout = stadium();
    let lap = Ends::Periodic {
        period: layout.length_m,
    };
    let crown = ProfileCurve::new(&ProfilePreset::Crowned.points(), Pivot::Centre)
        .unwrap()
        .columns();
    let blend = ProfileBlend::new(
        &[ProfileAnchor {
            s: 0.0,
            profile: crown,
        }],
        CrossProfile::FLAT,
        lap,
    )
    .unwrap();
    let road = ProfiledSurface::new(ElevationBaseline::new(&[], lap).unwrap(), blend);
    let mut left = trap();
    left.side = Side::Left;
    left.points = vec![point("e1", 0.5, 12.0)];
    (left.start, left.end) = (Station::new("e1", 0.3), Station::new("e1", 0.7));
    let out = outline(&left, &ids(), &layout, &road, &KerbBands::default()).unwrap();
    let edge = -0.02 * ROAD_WIDTH_M / 2.0;
    assert!(
        (out.seam[0].height_m - edge).abs() < 1e-9,
        "{}",
        out.seam[0].height_m
    );
    let low = out
        .outer
        .iter()
        .map(|v| v.height_m)
        .fold(f64::MAX, f64::min);
    assert!(low < edge, "outer {low}");
}

#[test]
fn beside_a_kerb_the_seam_and_the_points_start_at_its_outer_edge() {
    // A 1.5 m kerb right along the outside (right) of the first hairpin.
    let layout = stadium();
    let start = station_s(&Station::new("e2", 0.0), &ids(), &layout).unwrap();
    let length = station_s(&Station::new("e3", 0.0), &ids(), &layout).unwrap() - start;
    let kerbs = kerb(Side::Right, start, length);
    let bare = outline(
        &trap(),
        &ids(),
        &layout,
        &FlatSurface,
        &KerbBands::default(),
    )
    .unwrap();
    let out = outline(&trap(), &ids(), &layout, &FlatSurface, &kerbs).unwrap();
    // Every seam vertex sits 1.5 m past the right edge.
    for v in &out.seam {
        let (_, offset) = layout.position_of(v.x, v.y, None);
        let past = -offset - ROAD_WIDTH_M / 2.0;
        assert!((past - 1.5).abs() < 0.02, "past {past}");
    }
    // The boundary starts and ends on the seam's ends, passes through the points laid
    // out past the kerb, and keeps the road edge's heights.
    let apart = |a: &GroundVertex, b: &GroundVertex| (a.x - b.x).hypot(a.y - b.y);
    assert!(apart(&out.outer[0], &out.seam[0]) < 1e-3);
    assert!(apart(out.outer.last().unwrap(), out.seam.last().unwrap()) < 1e-3);
    assert_eq!(out.outer[0].height_m, bare.outer[0].height_m);
    let furthest = |o: &AreaOutline| {
        o.outer
            .iter()
            .map(|v| -layout.position_of(v.x, v.y, None).1)
            .fold(f64::MIN, f64::max)
    };
    // Far from the road the kerb no longer moves the boundary.
    assert!((furthest(&out) - furthest(&bare)).abs() < 0.3);
    assert_eq!(out.seam[0].height_m, bare.seam[0].height_m);
}

#[test]
fn the_seam_has_a_vertex_at_every_kerb_bend_on_its_stretch() {
    // A kerb on the left of the first straight from 120 m for 40 m: bends at 120, 122,
    // 158 and 160 m, inside the seam from 100 m to 200 m. 122.1 m is too close to a
    // bend to keep, and the anchors always stay.
    let layout = stadium();
    let kerbs = kerb(Side::Left, 120.0, 40.0);
    let edge = Edge {
        layout: &layout,
        surface: &FlatSurface,
        kerbs: &kerbs,
        side: Side::Left,
    };
    let at = seam_distances(&edge, 100.0, 200.0);
    for bend in [120.0, 122.0, 158.0, 160.0] {
        assert!(at.iter().any(|&s| (s - bend).abs() < 1e-9), "{bend}");
    }
    assert!(
        at.windows(2)
            .all(|w| w[1] - w[0] >= BEND_CLEARANCE_M - 1e-9)
    );
    assert_eq!((at[0], *at.last().unwrap()), (100.0, 200.0));
    // On the other edge, the even spacing alone: 101 vertices a metre apart.
    let right = Edge {
        side: Side::Right,
        ..edge
    };
    assert_eq!(seam_distances(&right, 100.0, 200.0).len(), 101);
}
