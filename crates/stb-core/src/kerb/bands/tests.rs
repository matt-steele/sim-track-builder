//! Unit tests for the parent module.
use super::*;
use crate::kerb::{DEFAULT_HEIGHT_M, DEFAULT_WIDTH_M, KerbProfile};
use crate::layout::{Station, build_layout};
use crate::pit::test_support::{STRAIGHT_M, ids, stadium, stadium_spec};

/// A kerb on `side` from `start` to `end`.
fn kerb(id: &str, side: Side, start: Station, end: Station) -> Kerb {
    Kerb {
        id: id.to_owned(),
        side,
        start,
        end,
        width_m: DEFAULT_WIDTH_M,
        height_m: DEFAULT_HEIGHT_M,
        profile: KerbProfile::Rounded,
        look: crate::kerb::KerbLook::default(),
    }
}

/// Bands with one 40 m kerb on the left of the first straight, from 100 m to 140 m.
fn one_kerb() -> KerbBands {
    let k = kerb(
        "k1",
        Side::Left,
        Station::new("e1", 0.25),
        Station::new("e1", 0.35),
    );
    KerbBands::resolve(&[k], &ids(), &stadium()).expect("resolves")
}

#[test]
fn resolve_measures_each_kerb_on_the_lap() {
    let bands = one_kerb();
    assert!(!bands.is_empty());
    assert!(bands.closed);
    let span = &bands.spans[0];
    assert!((span.start_s - 0.25 * STRAIGHT_M).abs() < 1e-9);
    assert!((span.length_m - 0.1 * STRAIGHT_M).abs() < 1e-9);
    assert!(KerbBands::default().is_empty());
}

#[test]
fn width_tapers_at_the_ends_and_is_full_between() {
    let bands = one_kerb();
    // Outside the kerb, and on the other side: none.
    assert_eq!(bands.width_at(Side::Left, 90.0), 0.0);
    assert_eq!(bands.width_at(Side::Right, 120.0), 0.0);
    assert!(bands.cross_at(Side::Left, 150.0).is_none());
    // At the start: nothing; one metre in: half; past the taper: full.
    assert!(bands.width_at(Side::Left, 100.0).abs() < 1e-9);
    let one_in = bands.width_at(Side::Left, 101.0);
    assert!((one_in - DEFAULT_WIDTH_M / 2.0).abs() < 1e-9);
    assert!((bands.width_at(Side::Left, 120.0) - DEFAULT_WIDTH_M).abs() < 1e-9);
    assert!((bands.width_at(Side::Left, 139.0) - DEFAULT_WIDTH_M / 2.0).abs() < 1e-9);
    // The height tapers with the width: half height one metre in, full past the taper.
    let half_in = bands.cross_at(Side::Left, 101.0).unwrap();
    assert!((half_in.height_m - DEFAULT_HEIGHT_M / 2.0).abs() < 1e-12);
    let full = bands.cross_at(Side::Left, 120.0).unwrap();
    assert!((full.height_m - DEFAULT_HEIGHT_M).abs() < 1e-12);
}

#[test]
fn a_short_kerb_tapers_over_a_third_of_its_length() {
    // A 3 m kerb tapers over 1 m each end.
    let mut bands = one_kerb();
    bands.spans[0].length_m = 3.0;
    let w = bands.width_at(Side::Left, 100.5);
    assert!((w - DEFAULT_WIDTH_M / 2.0).abs() < 1e-9);
    assert!((bands.width_at(Side::Left, 101.5) - DEFAULT_WIDTH_M).abs() < 1e-9);
}

#[test]
fn width_is_the_kerb_s_own_however_narrow_the_road() {
    // Off the road, a kerb keeps its full width: no share of the road limits it.
    let mut bands = one_kerb();
    bands.spans[0].width_m = crate::kerb::MAX_WIDTH_M;
    let w = bands.width_at(Side::Left, 120.0);
    assert!((w - crate::kerb::MAX_WIDTH_M).abs() < 1e-12);
}

#[test]
fn the_widest_overlapping_kerb_wins_and_sets_the_rise() {
    let mut bands = one_kerb();
    let mut wide = bands.spans[0].clone();
    wide.width_m = 2.0;
    wide.shape = KerbProfile::Flat.shape();
    bands.spans.push(wide);
    let cross = bands.cross_at(Side::Left, 120.0).expect("a kerb");
    assert_eq!(cross.width_m, 2.0);
    assert_eq!(cross.shape, KerbProfile::Flat.shape());
    assert_eq!(cross.rise_at(0.5), 0.0);
    let rounded = KerbCross {
        shape: KerbProfile::Rounded.shape(),
        ..cross
    };
    assert!((rounded.rise_at(0.5) - DEFAULT_HEIGHT_M).abs() < 1e-12);
}

#[test]
fn a_kerb_through_the_start_line_wraps_and_moves_with_it() {
    // From near the end of the last hairpin to 10% into the first straight.
    let k = kerb(
        "k1",
        Side::Right,
        Station::new("e4", 0.95),
        Station::new("e1", 0.1),
    );
    let layout = stadium();
    let bands = KerbBands::resolve(&[k], &ids(), &layout).expect("resolves");
    let span = &bands.spans[0];
    assert!(span.length_m > 0.1 * STRAIGHT_M && span.length_m < 0.2 * STRAIGHT_M);
    // Full width just past the start line, and just before the lap ends.
    assert!(bands.width_at(Side::Right, 10.0) > 0.0);
    assert!(bands.width_at(Side::Right, layout.length_m - 3.0) > 0.0);
    // Measured from 20 m on, the kerb starts 20 m earlier.
    let moved = bands.starting_at(20.0);
    let expected = (span.start_s - 20.0).rem_euclid(layout.length_m);
    assert!((moved.spans[0].start_s - expected).abs() < 1e-9);
}

#[test]
fn resolve_refuses_unknown_elements_and_backwards_kerbs_on_open_layouts() {
    let lost = kerb(
        "k1",
        Side::Left,
        Station::new("x9", 0.1),
        Station::new("e1", 0.2),
    );
    assert_eq!(
        KerbBands::resolve(&[lost], &ids(), &stadium()),
        Err(KerbError::NotOnLayout("k1".to_owned()))
    );
    let mut spec = stadium_spec();
    spec.closed = false;
    let open = build_layout(&spec).expect("builds");
    let back = kerb(
        "k2",
        Side::Left,
        Station::new("e2", 0.5),
        Station::new("e1", 0.2),
    );
    let err = KerbBands::resolve(&[back], &ids(), &open).expect_err("backwards");
    assert_eq!(err, KerbError::Backwards("k2".to_owned()));
    assert!(!err.to_string().is_empty());
    assert!(!KerbError::NotOnLayout("k".into()).to_string().is_empty());
    // Open layouts do not wrap a moved start.
    let fwd = kerb(
        "k3",
        Side::Left,
        Station::new("e1", 0.2),
        Station::new("e1", 0.4),
    );
    let bands = KerbBands::resolve(&[fwd], &ids(), &open).expect("resolves");
    assert_eq!(bands.starting_at(30.0), bands);
    assert_eq!(bands.width_at(Side::Left, 10.0), 0.0);
}

#[test]
fn resolve_fitting_drops_only_the_kerbs_that_do_not_fit() {
    let good = kerb(
        "k1",
        Side::Left,
        Station::new("e1", 0.25),
        Station::new("e1", 0.35),
    );
    let lost = kerb(
        "k2",
        Side::Right,
        Station::new("x9", 0.1),
        Station::new("e1", 0.2),
    );
    let layout = stadium();
    let bands = KerbBands::resolve_fitting(&[good, lost], &ids(), &layout);
    assert_eq!(bands.spans.len(), 1);
    assert_eq!(bands.spans[0].side, Side::Left);
    assert!(bands.closed);
    assert!((bands.lap_m - layout.length_m).abs() < 1e-12);
}

#[test]
fn bends_are_the_ends_and_the_taper_ends_wrapped_into_the_lap() {
    // The 40 m kerb from 100 m: bends at 100, 102, 138 and 140 m, on the left only.
    let bands = one_kerb();
    assert_eq!(bands.spans[0].bends(), [100.0, 102.0, 138.0, 140.0]);
    let left = bands.bends(Side::Left);
    assert_eq!(left.len(), 4);
    assert!((left[1] - 102.0).abs() < 1e-9);
    assert!(bands.bends(Side::Right).is_empty());
    // A kerb through the start line has its later bends wrapped round.
    let mut through = one_kerb();
    through.spans[0].start_s = through.lap_m - 10.0;
    let wrapped = through.bends(Side::Left);
    assert!(wrapped.iter().all(|&s| (0.0..through.lap_m).contains(&s)));
    assert!((wrapped[3] - 30.0).abs() < 1e-9);
    // On an open road they are left as they are.
    through.closed = false;
    assert!(through.bends(Side::Left)[3] > through.lap_m);
}

#[test]
fn breaks_across_lists_each_profile_point_on_that_side() {
    let mut bands = one_kerb();
    // The rounded preset has its hump samples; the other side has none.
    assert_eq!(
        bands.breaks_across(Side::Left).len(),
        crate::kerb::HUMP_SAMPLES
    );
    assert!(bands.breaks_across(Side::Right).is_empty());
    bands.spans[0].shape = KerbProfile::Flat.shape();
    assert!(bands.breaks_across(Side::Left).is_empty());
}

#[test]
fn kerbs_with_their_own_colours_get_slots_after_the_default() {
    use crate::kerb::KerbColours;
    use crate::layout::Station;
    let yellow = KerbColours {
        colours: vec![[250, 220, 0], [10, 10, 10]],
        band_m: 0.5,
    };
    let mut kerbs = vec![
        kerb(
            "k1",
            Side::Left,
            Station::new("e1", 0.1),
            Station::new("e1", 0.2),
        ),
        kerb(
            "k2",
            Side::Left,
            Station::new("e1", 0.3),
            Station::new("e1", 0.4),
        ),
        kerb(
            "k3",
            Side::Right,
            Station::new("e1", 0.3),
            Station::new("e1", 0.4),
        ),
    ];
    kerbs[1].look.colours = Some(yellow.clone());
    kerbs[2].look.colours = Some(yellow.clone());
    let (ids, layout) = (ids(), stadium());
    let bands = KerbBands::resolve(&kerbs, &ids, &layout).unwrap();
    // Slot 0 is the default, slot 1 the yellow pattern both kerbs share.
    let slots: Vec<_> = bands.spans.iter().map(|s| s.shape.slot()).collect();
    assert_eq!(slots, vec![(0, 2), (1, 2), (1, 2)]);
    assert_eq!(bands.schemes(), vec![KerbColours::default(), yellow]);
    // The fitting resolve numbers them the same way.
    let fitting = KerbBands::resolve_fitting(&kerbs, &ids, &layout);
    assert_eq!(fitting.spans[1].shape.slot(), (1, 2));
}
