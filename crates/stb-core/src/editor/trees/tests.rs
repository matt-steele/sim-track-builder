//! Unit tests for the parent module.
use serde_json::json;

use super::*;
use crate::editor::{FileMeta, open_file};
use crate::pit::test_support::{ids, stadium, stadium_spec};
use crate::scenery::{DEFAULT_FROM_ROAD_M, MAX_DEPTH_M};

/// The stadium document with no tree bands.
fn document() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

/// A band `id` on the right of the first straight, `from` to `to` along it.
fn band(id: &str, from: f64, to: f64) -> TreeBand {
    TreeBand::new(
        id,
        Side::Right,
        Station::new("e1", from),
        Station::new("e1", to),
    )
}

/// Adds a band on the right of the first straight; returns its id.
fn add(doc: &mut Document, from: f64, to: f64) -> String {
    let ends = (Station::new("e1", from), Station::new("e1", to));
    doc.add_tree_band(Side::Right, ends, DEFAULT_FROM_ROAD_M, &stadium())
        .unwrap()
}

#[test]
fn take_tree_bands_reads_good_bands_and_leaves_bad_ones_as_extras() {
    let mut extras = Map::new();
    extras.insert(TREE_BANDS_FIELD.to_owned(), json!([band("t1", 0.1, 0.5)]));
    assert_eq!(
        take_tree_bands(&mut extras, &ids()),
        vec![band("t1", 0.1, 0.5)]
    );
    assert!(!extras.contains_key(TREE_BANDS_FIELD));
    assert!(take_tree_bands(&mut Map::new(), &ids()).is_empty());
    // Unreadable, a repeated id, a bad value or a missing element: kept as read.
    let mut deep = band("t1", 0.1, 0.5);
    deep.depth_m = MAX_DEPTH_M * 2.0;
    let mut lost = band("t1", 0.1, 0.5);
    lost.end.element = "e9".into();
    for bad in [
        json!("trees"),
        json!([band("t1", 0.1, 0.5), band("t1", 0.6, 0.9)]),
        json!([deep]),
        json!([lost]),
    ] {
        let mut extras = Map::new();
        extras.insert(TREE_BANDS_FIELD.to_owned(), bad.clone());
        assert!(take_tree_bands(&mut extras, &ids()).is_empty());
        assert_eq!(extras[TREE_BANDS_FIELD], bad);
    }
}

#[test]
fn bands_save_and_open_again() {
    let mut doc = document();
    assert!(!doc.to_file_text("x", "now").contains(TREE_BANDS_FIELD));
    add(&mut doc, 0.2, 0.6);
    let text = doc.to_file_text("x", "now");
    assert!(text.contains(TREE_BANDS_FIELD));
    let back = open_file(&text).unwrap();
    assert_eq!(back.tree_bands(), doc.tree_bands());
}

#[test]
fn adding_numbers_bands_and_refuses_what_does_not_fit() {
    let mut doc = document();
    assert_eq!(add(&mut doc, 0.1, 0.3), "t1");
    assert_eq!(add(&mut doc, 0.4, 0.6), "t2");
    doc.remove_tree_band("t1").unwrap();
    assert_eq!(add(&mut doc, 0.7, 0.9), "t3");
    assert_eq!(doc.tree_bands()[1].from_road_m, DEFAULT_FROM_ROAD_M);
    // A bad gap or an element the track does not have changes nothing.
    let ends = (Station::new("e1", 0.1), Station::new("e1", 0.3));
    assert!(
        doc.add_tree_band(Side::Left, ends, -1.0, &stadium())
            .is_err()
    );
    let lost = (Station::new("e9", 0.1), Station::new("e1", 0.3));
    assert!(
        doc.add_tree_band(Side::Left, lost, 15.0, &stadium())
            .is_err()
    );
    assert_eq!(doc.tree_bands().len(), 2);
}

#[test]
fn adding_stops_at_the_band_limit() {
    let mut doc = document();
    doc.trees = (0..MAX_TREE_BANDS)
        .map(|i| band(&format!("t{}", i + 1), 0.1, 0.5))
        .collect();
    let ends = (Station::new("e1", 0.1), Station::new("e1", 0.3));
    let refused = doc.add_tree_band(Side::Left, ends, 15.0, &stadium());
    assert!(refused.unwrap_err().to_string().contains("at most"));
}

#[test]
fn rules_and_weights_change_and_bad_values_are_refused() {
    let mut doc = document();
    let id = add(&mut doc, 0.1, 0.5);
    let layout = stadium();
    for rule in TreeRule::ALL {
        let value = rule.get(&doc.tree_bands()[0]) * 1.1;
        doc.set_tree_rule(&id, rule, value, &layout).unwrap();
        assert_eq!(rule.get(&doc.tree_bands()[0]), value, "{rule:?}");
        assert_eq!(TreeRule::from_name(rule.name()), Some(rule));
    }
    assert_eq!(TreeRule::from_name("colour"), None);
    assert!(
        doc.set_tree_rule(&id, TreeRule::Depth, -5.0, &layout)
            .is_err()
    );
    doc.set_tree_weight(&id, TreeSpecies::Shrub, 3.0, &layout)
        .unwrap();
    assert_eq!(doc.tree_bands()[0].mix.shrub, 3.0);
    assert!(
        doc.set_tree_weight(&id, TreeSpecies::Pine, -1.0, &layout)
            .is_err()
    );
    assert!(
        doc.set_tree_rule("t9", TreeRule::Depth, 5.0, &layout)
            .is_err()
    );
}

#[test]
fn a_band_that_no_longer_fits_still_takes_good_values() {
    let mut doc = document();
    let id = add(&mut doc, 0.1, 0.5);
    // A layout without the band's element: the band does not fit any more.
    let mut short = stadium_spec();
    short.elements.truncate(2);
    short.closed = false;
    let other = crate::layout::build_layout(&short).unwrap();
    let mut gone = doc.clone();
    gone.ids = vec!["e7".into(), "e8".into()];
    gone.set_tree_rule(&id, TreeRule::Depth, 40.0, &other)
        .unwrap();
    assert!(
        gone.set_tree_rule(&id, TreeRule::Depth, -1.0, &other)
            .is_err()
    );
}

#[test]
fn removing_an_element_drops_its_bands_and_reversing_keeps_them_in_place() {
    let mut doc = document();
    add(&mut doc, 0.1, 0.5);
    let mut reversed = doc.clone();
    reversed.reverse_tree_bands();
    assert_eq!(reversed.tree_bands()[0].side, Side::Left);
    doc.drop_tree_bands_on(1);
    assert_eq!(doc.tree_bands().len(), 1);
    doc.drop_tree_bands_on(0);
    assert!(doc.tree_bands().is_empty());
    assert!(doc.remove_tree_band("t1").is_err());
}

#[test]
fn tree_band_stations_reach_both_ends() {
    let mut doc = document();
    add(&mut doc, 0.1, 0.5);
    for s in doc.tree_band_stations() {
        s.fraction = 0.25;
    }
    let b = &doc.tree_bands()[0];
    assert_eq!((b.start.fraction, b.end.fraction), (0.25, 0.25));
}

#[test]
fn each_rules_range_is_what_a_band_accepts() {
    // A band takes each rule's ends and refuses a step beyond either.
    let mut doc = document();
    let id = add(&mut doc, 0.1, 0.5);
    let layout = stadium();
    for rule in TreeRule::ALL {
        let (low, high) = rule.range();
        assert!(low < high, "{rule:?}");
        let default = rule.get(&TreeBand::new(
            "t9",
            Side::Left,
            doc.tree_bands()[0].start.clone(),
            doc.tree_bands()[0].end.clone(),
        ));
        assert!((low..=high).contains(&default), "{rule:?} default");
        for good in [low, high] {
            doc.set_tree_rule(&id, rule, good, &layout).unwrap();
        }
        for bad in [low - 0.5, high + 0.5] {
            assert!(
                doc.set_tree_rule(&id, rule, bad, &layout).is_err(),
                "{rule:?} {bad}"
            );
        }
    }
}
