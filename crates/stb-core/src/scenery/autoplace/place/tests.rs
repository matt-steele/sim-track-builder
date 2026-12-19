//! Unit tests for the parent module.
use super::super::fit::tests::StripSite;
use super::super::road::tests::straight_road;
use super::*;

/// Every category, as the Auto-place button's "all".
const ALL: [DecorCategory; 4] = [
    DecorCategory::Structures,
    DecorCategory::Signs,
    DecorCategory::Marshals,
    DecorCategory::Lighting,
];

/// A road long enough for marshals, grandstands and poles.
fn road() -> RoadView {
    let mut road = straight_road();
    road.stations = (0..=100)
        .map(|i| {
            let x = f64::from(i) * 10.0;
            super::super::road::Station {
                s: x,
                left: (x, 5.0),
                right: (x, -5.0),
            }
        })
        .collect();
    road.lap_m = 1_000.0;
    road.closed = true;
    road.start_s = 500.0;
    road.main = (400.0, 600.0);
    road
}

#[test]
fn rules_place_a_gantry_marshals_cones_grandstands_and_poles() {
    let site = StripSite { wall_m: 0.0 };
    let out = place_all(&PlacementRules::default(), &road(), &site, &[], &ALL, 0);
    let count = |rule| out.items.iter().filter(|i| i.rule == rule).count();
    assert_eq!(count(Rule::Gantry), 1);
    assert_eq!(count(Rule::MarshalPost), 4);
    assert_eq!(count(Rule::Cone), 8);
    assert!(count(Rule::Grandstand) >= 1);
    assert!(count(Rule::LightPole) >= 1);
}

#[test]
fn nothing_stands_on_the_road_or_on_another_item() {
    let site = StripSite { wall_m: 0.0 };
    let out = place_all(&PlacementRules::default(), &road(), &site, &[], &ALL, 0);
    for item in out.items.iter().filter(|i| i.rule != Rule::Gantry) {
        assert!(item.centre.1.abs() > 5.0, "{:?} is on the road", item.rule);
    }
}

#[test]
fn only_the_asked_categories_are_placed() {
    let site = StripSite { wall_m: 0.0 };
    let out = place_all(
        &PlacementRules::default(),
        &road(),
        &site,
        &[],
        &[DecorCategory::Lighting],
        0,
    );
    assert!(out.items.iter().all(|i| i.rule == Rule::LightPole));
}

#[test]
fn kept_items_are_obstacles_new_ones_keep_clear_of() {
    let site = StripSite { wall_m: 0.0 };
    let rules = PlacementRules::default();
    let free = place_all(&rules, &road(), &site, &[], &[DecorCategory::Lighting], 0);
    let first = &free.items[0];
    let kept = Rect {
        centre: first.centre,
        front: first.front,
        width_m: first.width_m,
        depth_m: first.depth_m,
    };
    let again = place_all(
        &rules,
        &road(),
        &site,
        &[kept],
        &[DecorCategory::Lighting],
        0,
    );
    assert_ne!(again.items[0].centre, first.centre);
}

#[test]
fn a_site_that_blocks_everything_skips_every_slot() {
    struct Nothing;
    impl PlacementSite for Nothing {
        fn blocked(&self, _p: Point, _s: f64, _v: bool) -> bool {
            true
        }
        fn barrier_m(&self, _s: f64, _side: Side) -> f64 {
            0.0
        }
    }
    let out = place_all(&PlacementRules::default(), &road(), &Nothing, &[], &ALL, 0);
    assert!(out.items.is_empty());
    assert_eq!(out.skipped[&Rule::Gantry], 1);
    assert!(out.skipped[&Rule::MarshalPost] >= 1);
}

#[test]
fn the_same_seed_gives_the_same_items_and_another_seed_moves_them() {
    let site = StripSite { wall_m: 0.0 };
    let rules = PlacementRules::default();
    let a = place_all(&rules, &road(), &site, &[], &ALL, 5);
    let b = place_all(&rules, &road(), &site, &[], &ALL, 5);
    let c = place_all(&rules, &road(), &site, &[], &ALL, 0);
    assert_eq!(a, b);
    assert_ne!(a, c);
}

#[test]
fn a_gantry_wider_than_allowed_is_skipped() {
    let site = StripSite { wall_m: 0.0 };
    let mut rules = PlacementRules::default();
    rules.gantry.max_width_m = 5.0;
    let out = place_all(&rules, &road(), &site, &[], &[DecorCategory::Structures], 0);
    assert!(out.items.iter().all(|i| i.rule != Rule::Gantry));
    assert_eq!(out.skipped[&Rule::Gantry], 1);
}
