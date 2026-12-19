//! Unit tests for the parent module.
use super::*;
use crate::pit::test_support::{ids, stadium};

/// A trim of `m` on `side` at a fraction of the first element.
fn trim(side: Side, at: f64, m: f64) -> EdgeTrim {
    EdgeTrim::new(side, Station::new("e1", at), m)
}

#[test]
fn good_trims_pass_and_none_is_fine() {
    let layout = stadium();
    assert!(check_trims(&[], &ids(), &layout).is_ok());
    let ok = [trim(Side::Left, 0.2, 1.0), trim(Side::Right, 0.2, -1.0)];
    assert!(check_trims(&ok, &ids(), &layout).is_ok());
}

#[test]
fn bad_values_are_named() {
    let layout = stadium();
    let check = |t| check_trims(&[t], &ids(), &layout);
    assert_eq!(
        check(trim(Side::Left, 0.2, 4.0)),
        Err(TrimError::BadTrim(4.0))
    );
    assert!(matches!(
        check(trim(Side::Left, 0.2, f64::NAN)),
        Err(TrimError::BadTrim(_))
    ));
    assert_eq!(
        check(trim(Side::Left, 1.5, 1.0)),
        Err(TrimError::BadFraction(1.5))
    );
    let off = EdgeTrim::new(Side::Left, Station::new("zz", 0.5), 1.0);
    assert!(matches!(check(off), Err(TrimError::NoSuchElement(_))));
}

#[test]
fn points_on_one_edge_keep_apart_but_two_edges_may_share_a_place() {
    let layout = stadium();
    let close = [trim(Side::Left, 0.2, 1.0), trim(Side::Left, 0.2001, 1.0)];
    assert_eq!(
        check_trims(&close, &ids(), &layout),
        Err(TrimError::TooClose)
    );
    let two_edges = [trim(Side::Left, 0.2, 1.0), trim(Side::Right, 0.2, 1.0)];
    assert!(check_trims(&two_edges, &ids(), &layout).is_ok());
    // Across the start line of a circuit: the start and the very end of the lap.
    let last = EdgeTrim::new(Side::Left, Station::new("e4", 0.9999), 1.0);
    let first = trim(Side::Left, 0.0, 1.0);
    let wrapped = [first, last];
    assert_eq!(
        check_trims(&wrapped, &ids(), &layout),
        Err(TrimError::TooClose)
    );
}

#[test]
fn too_many_points_are_refused() {
    let layout = stadium();
    let many: Vec<_> = (0..=MAX_EDGE_TRIMS)
        .map(|_| trim(Side::Left, 0.2, 1.0))
        .collect();
    assert_eq!(check_trims(&many, &ids(), &layout), Err(TrimError::TooMany));
}

#[test]
fn reversing_swaps_the_edge_and_flips_the_station() {
    let r = trim(Side::Left, 0.25, 1.5).reversed();
    assert_eq!(
        (r.side, r.station.fraction, r.trim_m),
        (Side::Right, 0.75, 1.5)
    );
}

#[test]
fn every_error_has_words() {
    for e in [
        TrimError::BadTrim(9.0),
        TrimError::BadFraction(2.0),
        TrimError::NoSuchElement("e9".into()),
        TrimError::TooClose,
        TrimError::TooMany,
    ] {
        assert!(!e.to_string().is_empty());
    }
}

#[test]
fn a_trim_round_trips_through_json() {
    let t = trim(Side::Right, 0.5, -1.0);
    let back: EdgeTrim = serde_json::from_value(serde_json::json!(t)).unwrap();
    assert_eq!(back, t);
}
