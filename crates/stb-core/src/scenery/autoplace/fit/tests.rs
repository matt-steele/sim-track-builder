//! Unit tests for the parent module.
use super::*;

/// A site that blocks the road strip (|y| < 5) and a wall `wall_m` out on the left.
pub(crate) struct StripSite {
    /// Reach of the wall on the left side, metres; 0 for none.
    pub wall_m: f64,
}

impl PlacementSite for StripSite {
    fn blocked(&self, p: Point, _s: f64, _verge: bool) -> bool {
        p.1.abs() < 5.0
    }

    fn barrier_m(&self, _s: f64, side: Side) -> f64 {
        if side == Side::Left { self.wall_m } else { 0.0 }
    }
}

/// A 6 by 2 box facing south (towards the road), to fit on the left of an east-west road.
fn shape() -> Rect {
    Rect {
        centre: (0.0, 0.0),
        front: (0.0, -1.0),
        width_m: 6.0,
        depth_m: 2.0,
    }
}

/// The ask for `shape()` at the road edge of an east-west road, 5 m north of the middle.
fn ask() -> Ask {
    Ask {
        frame: Frame {
            edge: (50.0, 5.0),
            normal: (0.0, 1.0),
            forward: (1.0, 0.0),
        },
        s: 50.0,
        side: Side::Left,
        shape: shape(),
        verge: false,
        edge_gap_m: 3.0,
    }
}

#[test]
fn a_rect_contains_samples_and_measures_itself() {
    let r = shape();
    assert!(r.contains((2.9, 0.9), 0.0));
    assert!(!r.contains((3.1, 0.0), 0.0));
    assert!(r.contains((3.1, 0.0), 0.5));
    let samples = r.samples(1.0);
    assert_eq!(samples.len(), 7 * 3);
    assert!((r.reach_m() - 10f64.sqrt()).abs() < 1e-9);
    // Facing south, its depth runs along north-south: 1 m each way.
    assert!((r.extent_along((0.0, 1.0)) - 1.0).abs() < 1e-9);
    assert!((r.extent_along((1.0, 0.0)) - 3.0).abs() < 1e-9);
    assert_eq!(r.at((4.0, 4.0)).centre, (4.0, 4.0));
}

#[test]
fn rects_touch_within_a_margin() {
    let a = shape();
    let near = a.at((7.0, 0.0));
    assert!(!a.touches(&near, 0.5, 0.5));
    assert!(a.touches(&near, 1.5, 0.5));
    assert!(a.touches(&a.at((1.0, 0.0)), 0.0, 0.5));
}

#[test]
fn an_item_stands_the_edge_gap_back_from_the_road() {
    let rules = PlacementRules::default();
    let fitted = fit_along(&ask(), &StripSite { wall_m: 0.0 }, &[], &rules).unwrap();
    // Edge at y = 5, gap 3, plus its own 1 m half depth.
    assert!((fitted.centre.1 - 9.0).abs() < 1e-9);
    assert!((fitted.centre.0 - 50.0).abs() < 1e-9);
    assert_eq!(fitted.front, (0.0, -1.0));
}

#[test]
fn an_item_stands_behind_the_farthest_wall() {
    let rules = PlacementRules::default();
    let fitted = fit_along(&ask(), &StripSite { wall_m: 10.0 }, &[], &rules).unwrap();
    // Wall reaches 10, plus 1 m clearance and 1 m half depth.
    assert!((fitted.centre.1 - 17.0).abs() < 1e-9);
}

#[test]
fn an_item_clears_placed_items_and_moves_further_out() {
    let rules = PlacementRules::default();
    let blocker = shape().at((50.0, 9.0));
    let fitted = fit_along(&ask(), &StripSite { wall_m: 0.0 }, &[blocker], &rules).unwrap();
    assert!(fitted.centre.1 >= 9.0 + 2.0 + rules.clearance_m - 1e-9);
}

#[test]
fn nothing_fits_when_the_ground_is_all_blocked() {
    struct Wall;
    impl PlacementSite for Wall {
        fn blocked(&self, _p: Point, _s: f64, _v: bool) -> bool {
            true
        }
        fn barrier_m(&self, _s: f64, _side: Side) -> f64 {
            0.0
        }
    }
    assert!(fit_along(&ask(), &Wall, &[], &PlacementRules::default()).is_none());
}

#[test]
fn fit_at_takes_a_spot_only_if_it_is_allowed() {
    let rules = PlacementRules::default();
    let site = StripSite { wall_m: 0.0 };
    let off_road = shape().at((10.0, 12.0));
    assert!(fit_at(&off_road, 10.0, &site, &[], &rules).is_some());
    let on_road = shape().at((10.0, 0.0));
    assert!(fit_at(&on_road, 10.0, &site, &[], &rules).is_none());
    let crowded = shape().at((10.0, 12.0));
    assert!(fit_at(&crowded, 10.0, &site, &[crowded.at((11.0, 12.0))], &rules).is_none());
}
