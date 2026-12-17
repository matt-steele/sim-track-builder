//! Unit tests for the parent module.
use super::*;
use crate::ground::SurfaceKind;
use crate::ground::ground_mesh;
use crate::ground::test_support::rectangle;
use crate::math::Vec3;

/// A level frame at world (`x`, 0, `z`), `distance` metres along, heading east, 5 m
/// each side.
fn frame(x: f64, z: f64, distance: f64) -> Frame {
    // Heading east (+x), the left side is north, which is world -z.
    Frame::flat(
        Vec3::new(x, 0.0, z),
        Vec3::new(1.0, 0.0, 0.0),
        distance,
        5.0,
        5.0,
    )
}

/// A straight open road `length` metres long, 10 m wide, from the origin eastwards.
fn straight(length: f64) -> Centreline {
    let frames = (0..=length as usize)
        .step_by(10)
        .map(|x| frame(x as f64, 0.0, x as f64))
        .collect();
    // An open line's last frame sits at its length, so give the lap a metre more.
    Centreline::new(frames, length + 1.0).unwrap()
}

#[test]
fn an_open_road_is_one_ring_with_its_end_columns() {
    // 11 frames each side plus 3 inner columns at each end, closed in the seam.
    let mut sources = LandSources::default();
    sources.add_open_road(&straight(100.0), 4, &[]);
    assert_eq!(sources.holes.len(), 1);
    let ring = &sources.holes[0][0];
    assert_eq!(ring.len(), 11 + 3 + 11 + 3);
    let seam = &sources.seams[0];
    assert_eq!(seam.len(), ring.len() + 1);
    assert_eq!(seam.first(), seam.last());
    // Left edge first (plan north is -z, so the left edge is at plan y = 5).
    assert_eq!(ring[0], (0.0, 5.0));
    // The end's columns run from the left edge to the right one: 2.5, 0, -2.5.
    assert_eq!(&ring[11..14], &[(100.0, 2.5), (100.0, 0.0), (100.0, -2.5)]);
    // And back across the start from right to left.
    assert_eq!(&ring[25..], &[(0.0, -2.5), (0.0, 0.0), (0.0, 2.5)]);
    // A one-strip ribbon has no inner columns.
    let frames = straight(100.0);
    assert!(across(&frames.frames()[0], 1, true).is_empty());
}

#[test]
fn a_circuit_is_two_closed_seams_and_one_even_odd_hole() {
    // A square loop of four frames.
    let frames = vec![
        frame(0.0, 0.0, 0.0),
        frame(100.0, 0.0, 100.0),
        frame(100.0, -100.0, 200.0),
        frame(0.0, -100.0, 300.0),
    ];
    let mut sources = LandSources::default();
    sources.add_circuit(
        &Centreline::new(frames, 400.0).unwrap(),
        &KerbBands::default(),
    );
    assert_eq!(sources.seams.len(), 2);
    assert!(sources.seams.iter().all(|s| s.len() == 5 && s[0] == s[4]));
    assert_eq!(sources.holes.len(), 1);
    assert_eq!(sources.holes[0].len(), 2);
}

#[test]
fn outer_edge_steps_out_by_the_kerb_width_where_there_is_one() {
    // A 1.5 m kerb on each side from 50 m for 100 m of the straight: full width at 100 m.
    let line = straight(200.0);
    let span = |side| crate::kerb::KerbSpan {
        side,
        start_s: 50.0,
        length_m: 100.0,
        width_m: 1.5,
        height_m: 0.05,
        shape: crate::kerb::KerbProfile::Rounded.shape(),
    };
    let kerbs = KerbBands {
        spans: vec![span(Side::Left), span(Side::Right)],
        lap_m: line.length(),
        closed: false,
    };
    let frames = line.frames();
    let at = frames.iter().position(|f| f.distance >= 100.0).unwrap();
    let left = outer_edge(frames, &kerbs, true);
    let right = outer_edge(frames, &kerbs, false);
    // Plan north is -z, so the left side is at plan y = half width + kerb.
    assert!((left[at].y - (frames[at].half_width_left + 1.5)).abs() < 1e-9);
    assert!((right[at].y + (frames[at].half_width_right + 1.5)).abs() < 1e-9);
    // At the start, no kerb: the road edge.
    assert_eq!(left[0], outer_edge(frames, &KerbBands::default(), true)[0]);
}

#[test]
fn areas_add_their_outside_but_not_their_road_seam() {
    // A 20 by 10 rectangle whose bottom edge is its seam along the road.
    let outline = rectangle(
        "a",
        (0.0, 0.0, 20.0, 10.0),
        0,
        SurfaceKind::Gravel,
        &|_, _| 1.0,
    );
    let mesh = ground_mesh(std::slice::from_ref(&outline)).unwrap();
    let mut sources = LandSources::default();
    sources.add_areas(&mesh, &[outline]);
    // Up 10, across 20, down 10, one metre apart; nothing along y = 0.
    assert_eq!(sources.seams.len(), 40);
    assert!(sources.seams.iter().all(|s| s.len() == 2));
    assert!(sources.seams.iter().all(|s| s[0].y > 0.0 || s[1].y > 0.0));
    assert_eq!(sources.holes.len(), 1);
}

#[test]
fn outside_edges_are_those_one_triangle_uses() {
    // Two triangles sharing a diagonal: four outside edges, the diagonal left out.
    let mesh = GroundMesh {
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        ..GroundMesh::default()
    };
    let edges = outside_edges(&mesh);
    assert_eq!(edges, vec![[0, 1], [1, 2], [2, 3], [3, 0]]);
}

#[test]
fn a_circuit_over_itself_leaves_its_deck_to_the_land() {
    // East along z = 0 at 0 m, then back south along x = 0 at 8 m over it (T-129).
    let mut frames: Vec<Frame> = (-40..=40)
        .map(|i| frame(f64::from(i) * 2.0, 0.0, f64::from(i + 40) * 2.0))
        .collect();
    let start = 160.0 + 300.0;
    frames.extend((-40..=40).map(|i| {
        let along = start + f64::from(i + 40) * 2.0;
        Frame::flat(
            Vec3::new(0.0, 8.0, f64::from(i) * 2.0),
            Vec3::new(0.0, 0.0, -1.0),
            along,
            5.0,
            5.0,
        )
    }));
    let mut sources = LandSources::default();
    sources.add_circuit(
        &Centreline::new(frames, 1000.0).unwrap(),
        &KerbBands::default(),
    );
    // One deck, and the loop on the ground as one stretch: two seams, one hole.
    assert_eq!(sources.decks.len(), 1);
    assert_eq!((sources.seams.len(), sources.holes.len()), (2, 1));
    // The deck's ends are on the ground, so they are also the stretch's seam ends.
    let deck = &sources.decks[0];
    let seam_ends = [sources.seams[0][0], *sources.seams[0].last().unwrap()];
    assert!(seam_ends.contains(&deck[0][0]) && seam_ends.contains(&deck[deck.len() - 1][0]));
    assert!(
        deck.iter()
            .all(|[l, r]| l.height_m == 8.0 && r.height_m == 8.0)
    );
}

#[test]
fn an_open_road_with_kerbs_follows_their_outer_edge() {
    // A 1.5 m left kerb over the last 40 m of a 100 m open road (T-071).
    let road = Centreline::open(
        (0..=10)
            .map(|k| frame(f64::from(k) * 10.0, 0.0, f64::from(k) * 10.0))
            .collect(),
    )
    .unwrap();
    let kerbs = KerbBands {
        spans: vec![crate::kerb::KerbSpan {
            side: Side::Left,
            start_s: 60.0,
            length_m: 40.0,
            width_m: 1.5,
            height_m: 0.05,
            shape: crate::kerb::KerbProfile::Flat.shape(),
        }],
        lap_m: road.length(),
        closed: false,
    };
    let mut sources = LandSources::default();
    sources.add_open_kerbed(&road, &kerbs, 4, &[]);
    let ring = &sources.holes[0][0];
    // 11 frames each side and 3 columns at each end, as without kerbs.
    assert_eq!(ring.len(), 11 + 3 + 11 + 3);
    // At 80 m the left side is the kerb's outer edge; it tapers back to the road at the end.
    assert!((ring[8].1 - 6.5).abs() < 1e-9);
    assert_eq!(ring[10], (100.0, 5.0));
    assert_eq!(ring[11], (100.0, 2.5));
}

#[test]
fn areas_beside_a_road_do_not_repeat_its_seam() {
    // A 20 by 10 rectangle with a road along its top edge (y = 10) as the land holds it.
    let outline = rectangle(
        "a",
        (0.0, 0.0, 20.0, 10.0),
        0,
        SurfaceKind::Gravel,
        &|_, _| 1.0,
    );
    let mesh = ground_mesh(std::slice::from_ref(&outline)).unwrap();
    let top = |y: f64| GroundVertex {
        x: y,
        y: 10.0,
        height_m: 1.0,
    };
    let road = vec![top(-5.0), top(30.0)];
    let mut sources = LandSources::default();
    sources.add_areas_beside(&mesh, &[outline], &[road]);
    // Up 10, across 20 (not added), down 10: 20 seams, none along y = 10.
    assert_eq!(sources.seams.len(), 20);
    assert!(sources.seams.iter().all(|s| s.iter().any(|v| v.y < 10.0)));
}

#[test]
fn an_open_road_has_a_ring_and_seams_for_each_stretch_on_the_ground() {
    // Frames 0..=10 of a straight road, the middle three a bridge deck.
    let road = straight(100.0);
    let mut decks = vec![false; road.frames().len()];
    decks[4..=6].fill(true);
    let rings = open_road_rings(&road, 4, &decks);
    let seams = open_road_seams(&road, 4, &decks);
    // Two stretches (frames 0..=3 and 7..=10), each a ring and one seam that runs round
    // the road's own end but not across the deck's end.
    assert_eq!(rings.len(), 2);
    assert_eq!(seams.len(), 2);
    // The first stretch's ring is its left edge, its end columns (at the road's start,
    // the start columns only), and its right edge back.
    assert_eq!(rings[0].len(), 4 + 4 + 3);
    // With no deck the ring is the one the land's hole uses.
    let whole = open_road_rings(&road, 4, &[]);
    let mut sources = LandSources::default();
    sources.add_open_road(&road, 4, &[]);
    assert_eq!(whole.len(), 1);
    assert_eq!(
        whole[0].iter().map(GroundVertex::plan).collect::<Vec<_>>(),
        sources.holes[0][0]
    );
}
