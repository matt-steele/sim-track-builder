//! Unit tests for the parent module.
use super::*;

/// A tie point at `x` on the edge, at `tie_m`, beside a deck at `deck_m`.
fn point(x: f64, tie_m: f64, deck_m: f64) -> TiePoint {
    (
        GroundVertex {
            x,
            y: 0.0,
            height_m: tie_m,
        },
        deck_m,
    )
}

/// The heights of a softened chain.
fn heights(chain: Vec<TiePoint>) -> Vec<f64> {
    soften(chain).iter().map(|v| v.height_m).collect()
}

#[test]
fn a_point_meets_the_deck_at_or_above_its_height() {
    assert!(meets_deck(&point(0.0, 8.0, 8.0)));
    assert!(!meets_deck(&point(0.0, 4.0, 8.0)));
}

#[test]
fn plan_gap_is_the_distance_in_plan() {
    let (a, b) = (point(0.0, 0.0, 0.0).0, point(3.0, 9.0, 0.0).0);
    assert!((plan_gap(&a, &b) - 3.0).abs() < 1e-12);
}

#[test]
fn a_drop_from_the_deck_to_the_ground_becomes_a_slope() {
    // 1 m pieces: the deck at 16.5, the ground 3.4 m below.
    let chain = (0..6)
        .map(|k| {
            let tie_m = if k < 2 { 16.5 } else { 13.1 };
            point(f64::from(k), tie_m, 16.5)
        })
        .collect();
    let out = heights(chain);
    assert_eq!(&out[..2], &[16.5, 16.5]);
    assert!(
        (out[2] - 14.0).abs() < 1e-9,
        "first piece well clear of the deck"
    );
    assert!((out[3] - 13.1).abs() < 1e-9, "then the ground");
}

#[test]
fn a_rise_to_the_deck_eases_up_the_same_way() {
    let chain = (0..5)
        .map(|k| point(f64::from(k), if k < 3 { 13.1 } else { 16.5 }, 16.5))
        .collect();
    let out = heights(chain);
    assert!((out[2] - 14.0).abs() < 1e-9);
    assert!((out[1] - 13.1).abs() < 1e-9);
    assert!((out[0] - 13.1).abs() < 1e-9);
}

#[test]
fn short_pieces_still_start_a_whole_level_down() {
    let chain = (0..4)
        .map(|k| point(f64::from(k) * 0.25, if k == 0 { 8.0 } else { 3.0 }, 8.0))
        .collect();
    let out = heights(chain);
    assert!((out[1] - (8.0 - TIE_FIRST_DROP_M)).abs() < 1e-9);
}

#[test]
fn a_chain_on_the_ground_or_under_one_deck_height_is_unchanged() {
    assert_eq!(
        heights(vec![point(0.0, 2.0, 8.0), point(1.0, 2.5, 8.0)]),
        [2.0, 2.5]
    );
    assert_eq!(
        heights(vec![point(0.0, 8.0, 8.0), point(1.0, 8.0, 8.0)]),
        [8.0, 8.0]
    );
    assert!(heights(Vec::new()).is_empty());
}
