//! Unit tests for the parent module.
use super::super::tests::{small, v};
use super::super::{LandError, LandSources, build_land, shaping};
use super::*;

/// A deck along X from x = -20 to 20 in 10 m pieces, its edges at plan y = ±5, at `height_m`.
fn deck(height_m: f64) -> Deck {
    (-2..=2)
        .map(|k| {
            let x = f64::from(k) * 10.0;
            [v(x, 5.0, height_m), v(x, -5.0, height_m)]
        })
        .collect()
}

/// A lower road along Y through x = 0, 10 m wide, at 0 m: its edges as seams and its
/// outline as a hole; and the 8 m deck over it.
fn crossing() -> LandSources {
    let left: Vec<GroundVertex> = (-10..=10)
        .map(|k| v(-5.0, f64::from(k) * 4.0, 0.0))
        .collect();
    let right: Vec<GroundVertex> = (-10..=10)
        .map(|k| v(5.0, f64::from(k) * 4.0, 0.0))
        .collect();
    let mut outline: Vec<PlanPoint> = left.iter().map(GroundVertex::plan).collect();
    outline.extend(right.iter().rev().map(GroundVertex::plan));
    LandSources {
        seams: vec![left, right],
        holes: vec![vec![outline]],
        decks: vec![deck(8.0)],
    }
}

#[test]
fn in_triangle_interpolates_inside_only() {
    let tri = [v(0.0, 0.0, 0.0), v(10.0, 0.0, 10.0), v(0.0, 10.0, 0.0)];
    assert_eq!(in_triangle(&tri, (5.0, 2.0)), Some(5.0));
    assert_eq!(in_triangle(&tri, (8.0, 8.0)), None);
    let flat = [v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0), v(2.0, 0.0, 0.0)];
    assert_eq!(in_triangle(&flat, (1.0, 0.0)), None);
}

#[test]
fn the_lowest_deck_over_a_point_counts() {
    let decks = [deck(8.0), deck(12.0)];
    assert_eq!(height_on(&decks[0], (3.0, -4.0)), Some(8.0));
    assert_eq!(height_on(&decks[0], (3.0, 6.0)), None);
    assert_eq!(deck_over(&decks, (0.0, 0.0)), Some(8.0));
    assert_eq!(deck_over(&decks, (30.0, 0.0)), None);
}

#[test]
fn the_land_stays_clear_under_a_deck_only() {
    // A deck 2 m over level ground: under it the land drops to the clearance.
    let sources = LandSources {
        decks: vec![deck(2.0)],
        ..LandSources::default()
    };
    let land = Landform::new(&[]);
    let shaped = shaping(&sources, &land, &small(), None);
    assert_eq!(shaped.height((0.0, 0.0)), 2.0 - OVERPASS_CLEARANCE_M);
    assert_eq!(shaped.height((0.0, 20.0)), land.height_at((0.0, 20.0)));
}

#[test]
fn ties_run_under_the_deck_edges_and_across_its_ends() {
    let sources = crossing();
    let land = Landform::new(&[]);
    let ties = shaping(&sources, &land, &small(), None).ties();
    // Each edge is broken by the lower road into two chains, then the two ends across.
    assert_eq!(ties.len(), 6);
    let (left_west, ends) = (&ties[0], &ties[4..]);
    assert_eq!(left_west.len(), 2);
    assert_eq!(left_west[0].height_m, 8.0);
    assert!(left_west[1].height_m <= 8.0 - OVERPASS_CLEARANCE_M);
    // Each end tie is cut into metre pieces across the 10 m deck.
    assert!(
        ends.iter()
            .all(|e| e.len() == 11 && e.iter().all(|p| p.height_m == 8.0))
    );
}

#[test]
fn an_end_tie_is_cut_into_short_pieces_between_the_edges() {
    let tie = end_tie(&[v(0.0, 2.5, 4.0), v(0.0, -2.5, 6.0)], 1.0);
    assert_eq!(tie.len(), 6);
    assert_eq!((tie[0].y, tie[5].y), (2.5, -2.5));
    assert!((tie[1].height_m - 4.4).abs() < 1e-12);
    assert!(tie.windows(2).all(|w| (w[0].y - w[1].y).abs() <= 1.0));
    // A deck end with no width still has both its ends.
    assert_eq!(end_tie(&[v(1.0, 1.0, 0.0), v(1.0, 1.0, 0.0)], 1.0).len(), 2);
    // On a coarser grid the pieces grow with the spacing.
    let coarse = 8.0 * END_TIE_SHARE;
    assert_eq!(
        end_tie(&[v(0.0, 4.0, 0.0), v(0.0, -4.0, 0.0)], coarse).len(),
        5
    );
}

#[test]
fn land_runs_under_a_deck_clear_of_it() {
    // The deck is no hole: the land has triangles under it, all well below it except
    // at the deck's two ends, where it meets the deck.
    let sources = crossing();
    let mesh = build_land(&sources, &Landform::new(&[]), &small()).unwrap();
    let under: Vec<&GroundVertex> = mesh
        .vertices
        .iter()
        .filter(|p| p.x.abs() < 19.0 && p.y.abs() <= 5.0 && p.x.abs() > 5.0)
        .collect();
    assert!(!under.is_empty());
    assert!(
        under
            .iter()
            .all(|p| p.height_m <= 8.0 - OVERPASS_CLEARANCE_M),
        "{under:?}"
    );
}

/// Natural ground about `height_m` high round the origin (one wide terrain point).
fn plateau(height_m: f64) -> [crate::ground::TerrainPoint; 1] {
    [crate::ground::TerrainPoint {
        id: "t1".to_owned(),
        x: 0.0,
        z: 0.0,
        height_m,
        radius_m: 2000.0,
    }]
}

#[test]
fn a_deck_at_grade_meets_the_land_at_its_edges() {
    // Natural ground at about 9 m, the deck at 8 m, the lower road at 0 m in a cutting:
    // the deck's edges meet the land away from the cutting, with no trench beside them.
    let long_deck: Deck = (-8..=8)
        .map(|k| {
            let x = f64::from(k) * 5.0;
            [v(x, 5.0, 8.0), v(x, -5.0, 8.0)]
        })
        .collect();
    let sources = LandSources {
        decks: vec![long_deck],
        ..crossing()
    };
    let hill = plateau(9.0);
    let land = Landform::new(&hill);
    let ties = shaping(&sources, &land, &small(), None).ties();
    for p in ties.iter().flatten() {
        assert!(
            p.height_m == 8.0 || p.height_m <= 8.0 - OVERPASS_CLEARANCE_M,
            "{p:?}"
        );
    }
    assert!(
        ties[0]
            .iter()
            .chain(&ties[2])
            .filter(|p| p.height_m == 8.0)
            .count()
            > 2
    );
    // Land just beside the deck, away from the cutting, is not dug down below it.
    let mesh = build_land(&sources, &land, &small()).unwrap();
    let beside: Vec<&GroundVertex> = mesh
        .vertices
        .iter()
        .filter(|p| (5.5..9.0).contains(&p.y.abs()) && (25.0..38.0).contains(&p.x.abs()))
        .collect();
    assert!(!beside.is_empty());
    assert!(beside.iter().all(|p| p.height_m >= 7.0), "{beside:?}");
}

#[test]
fn edge_height_meets_the_deck_unless_well_clear() {
    assert_eq!(edge_height(2.0, 8.0), 2.0);
    assert_eq!(edge_height(8.0 - OVERPASS_CLEARANCE_M, 8.0), 5.0);
    assert_eq!(edge_height(6.0, 8.0), 8.0);
    assert_eq!(edge_height(9.0, 8.0), 8.0);
}

#[test]
fn seams_of_one_point_are_no_seams() {
    // A chain that only repeats its vertex has no segment for the land to meet.
    let sources = LandSources {
        seams: vec![vec![v(1.0, 1.0, 0.0), v(1.0, 1.0, 0.0)]],
        ..LandSources::default()
    };
    assert_eq!(
        build_land(&sources, &Landform::new(&[]), &small()),
        Err(LandError::NoSeams)
    );
}
