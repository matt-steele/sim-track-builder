//! Unit tests for the parent module.
use serde_json::json;

use super::*;
use crate::editor::{ElementKind, FileMeta, open_file};
use crate::kerb::{KerbColours, MAX_HEIGHT_M, MAX_KERBS, Ribs};
use crate::pit::test_support::{ids, stadium_spec};

/// The stadium document with no kerbs.
fn document() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

/// A default kerb `id` on the left of the first straight.
fn kerb(id: &str) -> Kerb {
    Kerb {
        id: id.to_owned(),
        side: Side::Left,
        start: Station::new("e1", 0.2),
        end: Station::new("e2", 0.5),
        width_m: DEFAULT_WIDTH_M,
        height_m: DEFAULT_HEIGHT_M,
        profile: DEFAULT_PROFILE,
        look: crate::kerb::KerbLook::default(),
    }
}

#[test]
fn take_kerbs_reads_good_lists_and_leaves_bad_ones_as_extras() {
    let mut extras = Map::new();
    extras.insert(KERBS_FIELD.to_owned(), json!([kerb("k1")]));
    assert_eq!(take_kerbs(&mut extras, &ids()), vec![kerb("k1")]);
    assert!(!extras.contains_key(KERBS_FIELD));
    assert!(take_kerbs(&mut Map::new(), &ids()).is_empty());
    // Unreadable, repeated ids, or off this track: kept as read.
    let mut lost = kerb("k1");
    lost.end.element = "x9".to_owned();
    for bad in [
        json!("kerbs"),
        json!([kerb("k1"), kerb("k1")]),
        json!([lost]),
    ] {
        let mut extras = Map::new();
        extras.insert(KERBS_FIELD.to_owned(), bad.clone());
        assert!(take_kerbs(&mut extras, &ids()).is_empty());
        assert_eq!(extras[KERBS_FIELD], bad);
    }
}

#[test]
fn kerbs_save_and_open_with_the_file() {
    // Written only when there are kerbs, and read back by open_file.
    let mut doc = document();
    let mut save = Map::new();
    doc.write_kerbs(&mut save);
    assert!(save.is_empty());
    doc.set_kerbs(vec![kerb("k1")]).unwrap();
    doc.write_kerbs(&mut save);
    assert_eq!(save[KERBS_FIELD], json!([kerb("k1")]));
    let opened = open_file(&doc.to_file_text("kerbs", "2026-12-15")).expect("opens");
    assert_eq!(opened.kerbs(), [kerb("k1")]);
}

#[test]
fn set_kerbs_refuses_lists_that_do_not_fit() {
    let mut doc = document();
    let mut lost = kerb("k1");
    lost.start.element = "x9".to_owned();
    assert!(doc.set_kerbs(vec![lost]).is_err());
    let many: Vec<Kerb> = (0..=MAX_KERBS).map(|i| kerb(&format!("k{i}"))).collect();
    assert!(doc.set_kerbs(many).is_err());
    assert!(doc.kerbs().is_empty());
}

#[test]
fn removing_an_element_drops_its_kerbs_and_reversing_keeps_them_in_place() {
    let mut doc = document();
    let mut other = kerb("k2");
    other.start = Station::new("e3", 0.1);
    other.end = Station::new("e3", 0.9);
    doc.set_kerbs(vec![kerb("k1"), other.clone()]).unwrap();
    // k1 ends on e2; removing it drops k1 only.
    doc.remove(1).unwrap();
    assert_eq!(doc.kerbs(), [other.clone()]);
    doc.reverse_kerbs();
    assert_eq!(doc.kerbs(), [other.reversed()]);
    // A kerb on a different element survives a removal untouched.
    let mut doc = document();
    doc.set_kerbs(vec![other.clone()]).unwrap();
    doc.append(ElementKind::Straight).unwrap();
    doc.remove(4).unwrap();
    assert_eq!(doc.kerbs(), [other]);
}

#[test]
fn add_numbers_new_kerbs_with_the_defaults() {
    let mut doc = document();
    assert_eq!(doc.next_kerb_number(), 1);
    let at = (Station::new("e1", 0.1), Station::new("e1", 0.3));
    let id = doc
        .add_kerb(Side::Right, at.0.clone(), at.1.clone())
        .unwrap();
    assert_eq!(id, "k1");
    let k = &doc.kerbs()[0];
    assert_eq!(
        (k.side, k.width_m, k.profile),
        (Side::Right, DEFAULT_WIDTH_M, DEFAULT_PROFILE)
    );
    assert_eq!(
        doc.add_kerb(Side::Left, at.0.clone(), at.1.clone())
            .unwrap(),
        "k2"
    );
    // Off the track: refused.
    let off = Station::new("x9", 0.1);
    assert!(doc.add_kerb(Side::Left, off, at.1).is_err());
    assert_eq!(doc.kerbs().len(), 2);
}

#[test]
fn edits_change_one_kerb_and_refuse_bad_values() {
    let mut doc = document();
    doc.set_kerbs(vec![kerb("k1")]).unwrap();
    doc.set_kerb_width("k1", 2.0).unwrap();
    doc.set_kerb_height("k1", 0.1).unwrap();
    doc.set_kerb_profile("k1", KerbProfile::Ramp).unwrap();
    doc.set_kerb_side("k1", Side::Right).unwrap();
    doc.move_kerb_end("k1", KerbEnd::Start, Station::new("e1", 0.4))
        .unwrap();
    doc.move_kerb_end("k1", KerbEnd::End, Station::new("e2", 0.6))
        .unwrap();
    let k = doc.kerbs()[0].clone();
    assert_eq!((k.width_m, k.height_m), (2.0, 0.1));
    assert_eq!((k.profile, k.side), (KerbProfile::Ramp, Side::Right));
    assert_eq!((k.start.fraction, k.end.fraction), (0.4, 0.6));
    // Bad values and unknown ids change nothing.
    assert!(doc.set_kerb_height("k1", MAX_HEIGHT_M * 2.0).is_err());
    assert!(doc.set_kerb_width("k9", 1.0).is_err());
    assert!(
        doc.move_kerb_end("k1", KerbEnd::End, Station::new("x9", 0.1))
            .is_err()
    );
    assert_eq!(doc.kerbs()[0], k);
    // Remove.
    assert!(doc.remove_kerb("k9").is_err());
    doc.remove_kerb("k1").unwrap();
    assert!(doc.kerbs().is_empty());
}

#[test]
fn editing_the_profile_points_makes_it_custom_and_a_preset_replaces_them() {
    use crate::kerb::ProfilePoint;
    let mut doc = document();
    doc.set_kerbs(vec![kerb("k1")]).unwrap();
    let points = vec![ProfilePoint { t: 0.3, rise: 0.7 }];
    doc.set_kerb_points("k1", points.clone()).unwrap();
    let k = doc.kerbs()[0].clone();
    assert_eq!(
        (k.profile, k.look.profile_points),
        (KerbProfile::Custom, Some(points.clone()))
    );
    // Choosing a preset drops the edits; choosing custom keeps the current shape.
    doc.set_kerb_profile("k1", KerbProfile::Ramp).unwrap();
    assert_eq!(doc.kerbs()[0].look.profile_points, None);
    doc.set_kerb_profile("k1", KerbProfile::Custom).unwrap();
    assert_eq!(
        doc.kerbs()[0].look.profile_points,
        Some(KerbProfile::Ramp.points())
    );
    // Bad points and unknown ids change nothing.
    assert!(
        doc.set_kerb_points("k1", vec![ProfilePoint { t: 3.0, rise: 0.0 }])
            .is_err()
    );
    assert!(doc.set_kerb_points("k9", points).is_err());
}

#[test]
fn ribs_are_set_cleared_and_checked() {
    let mut doc = document();
    doc.set_kerbs(vec![kerb("k1")]).unwrap();
    doc.set_kerb_ribs("k1", Some(Ribs::default())).unwrap();
    assert_eq!(doc.kerbs()[0].look.ribs, Some(Ribs::default()));
    doc.set_kerb_ribs("k1", None).unwrap();
    assert_eq!(doc.kerbs()[0].look.ribs, None);
    let tall = Ribs {
        height_m: 1.0,
        ..Ribs::default()
    };
    assert!(doc.set_kerb_ribs("k1", Some(tall)).is_err());
    assert!(doc.set_kerb_ribs("k9", None).is_err());
}

#[test]
fn colours_are_set_cleared_and_checked() {
    let mut doc = document();
    doc.set_kerbs(vec![kerb("k1")]).unwrap();
    let yellow = KerbColours {
        colours: vec![[250, 220, 0], [10, 10, 10]],
        band_m: 0.5,
    };
    doc.set_kerb_colours("k1", Some(yellow.clone())).unwrap();
    assert_eq!(doc.kerbs()[0].look.colours, Some(yellow));
    doc.set_kerb_colours("k1", None).unwrap();
    assert_eq!(doc.kerbs()[0].look.colours, None);
    let bad = KerbColours {
        band_m: 99.0,
        ..KerbColours::default()
    };
    assert!(doc.set_kerb_colours("k1", Some(bad)).is_err());
    assert!(doc.set_kerb_colours("k9", None).is_err());
}
