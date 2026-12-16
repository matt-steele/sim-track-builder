//! Unit tests for the parent module.
use super::*;
use crate::pit::Side;
use crate::pit::test_support::{STRAIGHT_M, ids, stadium};
use crate::wall::WallSpan;

/// A default band on `side` of the first straight's middle half.
fn band(side: Side) -> TreeBand {
    TreeBand::new(
        "t1",
        side,
        Station::new("e1", 0.25),
        Station::new("e1", 0.75),
    )
}

/// The trees of `b` on the stadium with nothing else to keep clear of but `walls`.
fn scatter(b: &TreeBand, walls: &[BandWall]) -> Vec<Tree> {
    let layout = stadium();
    let keepout = Keepout::new(layout.length_m, layout.closed);
    let span = band_span(b, &ids(), &layout).unwrap();
    let input = ScatterInput {
        layout: &layout,
        keepout: &keepout,
        walls,
        edge_height: &|_| 1.5,
    };
    scatter_band(b, span, &input)
}

/// The gap beyond the right road edge of the first straight of a tree at `at`.
fn right_gap(at: PlanPoint) -> f64 {
    let layout = stadium();
    let (_, offset) = layout.position_of(at.0, at.1, None);
    -offset - layout.track_at(0.0).half_width
}

#[test]
fn band_span_measures_the_stretch_and_refuses_bad_bands() {
    let layout = stadium();
    let span = band_span(&band(Side::Right), &ids(), &layout).unwrap();
    assert!((span.length_m() - STRAIGHT_M / 2.0).abs() < 1e-9);
    // An unknown element is named, whichever end is on it.
    let mut b = band(Side::Right);
    b.end.element = "e9".into();
    assert_eq!(
        band_span(&b, &ids(), &layout),
        Err(TreeError::NoSuchElement("e9".into()))
    );
    // Bad values are refused before the layout is read.
    let mut b = band(Side::Right);
    b.depth_m = 0.0;
    assert!(matches!(
        band_span(&b, &ids(), &layout),
        Err(TreeError::OutOfRange(..))
    ));
    // Both ends at one place is a whole lap on a circuit.
    let mut b = band(Side::Right);
    b.end = b.start.clone();
    let lap = band_span(&b, &ids(), &layout).unwrap();
    assert!((lap.length_m() - layout.length_m).abs() < 1e-9);
}

#[test]
fn band_span_refuses_backwards_and_short_bands_on_an_open_road() {
    let mut spec = crate::pit::test_support::stadium_spec();
    spec.closed = false;
    let layout = crate::layout::build_layout(&spec).unwrap();
    let mut b = band(Side::Right);
    (b.start.fraction, b.end.fraction) = (0.75, 0.25);
    assert_eq!(band_span(&b, &ids(), &layout), Err(TreeError::Backwards));
    let mut b = band(Side::Right);
    b.end.fraction = 0.25 + 0.5 / STRAIGHT_M;
    assert!(matches!(
        band_span(&b, &ids(), &layout),
        Err(TreeError::TooShort(_))
    ));
}

#[test]
fn trees_fill_the_band_at_its_density_and_stay_in_it() {
    let b = band(Side::Right);
    let trees = scatter(&b, &[]);
    // 200 m by 30 m is 0.6 ha, at 150 a hectare about 90 trees.
    let wanted = 0.6 * b.density_per_ha;
    assert!(
        (trees.len() as f64 - wanted).abs() <= 1.0,
        "{}",
        trees.len()
    );
    for t in &trees {
        let gap = right_gap(t.at);
        assert!(
            gap >= b.from_road_m - 1e-6 && gap <= b.from_road_m + b.depth_m + 1e-6,
            "{gap}"
        );
        assert_eq!(t.base_m, 1.5);
        assert!(t.width_m > 0.0 && (0.0..TAU).contains(&t.yaw_rad));
    }
}

#[test]
fn no_two_trees_are_closer_than_the_spacing() {
    let mut b = band(Side::Right);
    // Ask for far more than fits, so the spacing decides.
    b.density_per_ha = MAX_DENSITY_PER_HA_FOR_TEST;
    let trees = scatter(&b, &[]);
    for (i, a) in trees.iter().enumerate() {
        for c in &trees[i + 1..] {
            let d = (a.at.0 - c.at.0).hypot(a.at.1 - c.at.1);
            assert!(d >= b.min_spacing_m, "{d}");
        }
    }
}

/// The densest band the tests ask for.
const MAX_DENSITY_PER_HA_FOR_TEST: f64 = crate::scenery::MAX_DENSITY_PER_HA;

#[test]
fn the_same_seed_gives_the_same_trees_and_another_differs() {
    let b = band(Side::Right);
    assert_eq!(scatter(&b, &[]), scatter(&b, &[]));
    let mut other = b.clone();
    other.seed = 2;
    assert_ne!(scatter(&other, &[]), scatter(&b, &[]));
    // Ids are unique within a band.
    let mut ids: Vec<u64> = scatter(&b, &[]).iter().map(|t| t.id).collect();
    let count = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), count);
}

#[test]
fn heights_follow_the_species_and_the_scale() {
    let mut b = band(Side::Right);
    b.height_scale = 2.0;
    for t in scatter(&b, &[]) {
        let (low, high) = t.species.height_range_m();
        assert!(t.height_m >= 2.0 * low - 1e-9 && t.height_m <= 2.0 * high + 1e-9);
        assert!((t.width_m - t.height_m * t.species.width_ratio()).abs() < 1e-9);
    }
}

#[test]
fn an_unprotected_band_close_to_the_road_keeps_the_clear_gap() {
    let mut b = band(Side::Right);
    (b.from_road_m, b.depth_m) = (0.0, 20.0);
    let trees = scatter(&b, &[]);
    assert!(!trees.is_empty());
    assert!(trees.iter().all(|t| right_gap(t.at) >= b.clear_m - 1e-6));
    // Lowering the band's gap lets trees come closer.
    b.clear_m = 3.0;
    assert!(scatter(&b, &[]).iter().any(|t| right_gap(t.at) < 12.0));
}

#[test]
fn a_wall_in_front_protects_trees_and_none_stand_on_its_road_side() {
    let mut b = band(Side::Right);
    (b.from_road_m, b.depth_m) = (0.0, 20.0);
    // A wall 3 m out, 0.6 m thick, along the whole straight.
    let wall = BandWall {
        span: WallSpan {
            from_s: 0.0,
            to_s: STRAIGHT_M,
        },
        far_m: 3.6,
    };
    let trees = scatter(&b, &[wall]);
    assert!(trees.iter().any(|t| right_gap(t.at) < b.clear_m));
    assert!(
        trees
            .iter()
            .all(|t| right_gap(t.at) >= 3.6 + WALL_CLEAR_M - 1e-6)
    );
}

#[test]
fn walls_cover_their_stretch_and_wrap_on_a_circuit() {
    let layout = stadium();
    let wall = BandWall {
        span: WallSpan {
            from_s: layout.length_m - 10.0,
            to_s: layout.length_m + 10.0,
        },
        far_m: 1.0,
    };
    assert!(wall.covers(5.0, &layout));
    assert!(wall.covers(layout.length_m - 5.0, &layout));
    assert!(!wall.covers(50.0, &layout));
}

#[test]
fn the_keepout_removes_trees() {
    let layout = stadium();
    let b = band(Side::Right);
    let span = band_span(&b, &ids(), &layout).unwrap();
    // Close the whole of the band's ground.
    let mut keepout = Keepout::new(layout.length_m, true);
    keepout.add_ring(vec![(-1e4, -1e4), (1e4, -1e4), (1e4, 1e4), (-1e4, 1e4)]);
    let input = ScatterInput {
        layout: &layout,
        keepout: &keepout,
        walls: &[],
        edge_height: &|_| 0.0,
    };
    assert!(scatter_band(&b, span, &input).is_empty());
}

#[test]
fn the_ribbon_stretches_outside_a_turn_and_shrinks_inside() {
    let layout = stadium();
    // Halfway round the first (left) hairpin.
    let s = STRAIGHT_M + 10.0;
    assert!((stretch(&layout, 10.0, 5.0, 1.0) - 1.0).abs() < 1e-9);
    assert!(stretch(&layout, s, 5.0, -1.0) > 1.0);
    assert!(stretch(&layout, s, 5.0, 1.0) < 1.0);
}

#[test]
fn a_band_round_a_turn_counts_its_real_area() {
    let layout = stadium();
    let b = TreeBand::new(
        "t1",
        Side::Right,
        Station::new("e2", 0.0),
        Station::new("e2", 1.0),
    );
    let span = band_span(&b, &ids(), &layout).unwrap();
    let (wanted, peak) = target_and_peak(&b, span, &layout);
    // Outside a turn the ribbon is longer than the centreline.
    let flat = span.length_m() * b.depth_m / SQUARE_M_PER_HA * b.density_per_ha;
    assert!(wanted as f64 > flat, "{wanted} {flat}");
    assert!(peak > 1.0);
}

#[test]
fn spacing_grid_finds_neighbours_across_cells() {
    let mut grid = SpacingGrid::new(5.0);
    assert!(grid.is_free((0.0, 0.0)));
    grid.add((0.0, 0.0));
    assert!(!grid.is_free((3.0, 3.0)));
    assert!(!grid.is_free((-4.9, 0.0)));
    assert!(grid.is_free((5.0, 0.1)));
    assert_eq!(grid.cell((-0.1, 0.1)), (-1, 0));
}
