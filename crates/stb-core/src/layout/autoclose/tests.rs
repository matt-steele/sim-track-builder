//! Unit tests for auto-close.

use super::*;
use crate::layout::spec::{ApexType, CornerSpec, StraightSpec, TurnDirection};
use crate::layout::{MAX_ELEMENTS, MAX_LAYOUT_LENGTH_M};

/// A straight of `length_m`, 12 m wide.
fn straight(length_m: f64) -> ElementSpec {
    ElementSpec::Straight(StraightSpec {
        width_m: 12.0,
        length_m: Some(length_m),
    })
}

/// A medium corner of `turn_deg` towards `direction`, 12 m wide.
fn corner(direction: TurnDirection, turn_deg: f64) -> ElementSpec {
    ElementSpec::Corner(CornerSpec {
        width_m: 12.0,
        direction,
        tightness: 0.5,
        turn_deg,
        radius_change: 0.0,
        width_change: 0.0,
        apex_type: ApexType::Single,
    })
}

/// An open layout of `elements`, asked to close.
fn spec(elements: Vec<ElementSpec>) -> TrackSpec {
    TrackSpec {
        elements,
        closed: true,
        ..TrackSpec::default()
    }
}

/// `spec` with `extra` appended, built.
fn closed_with(spec: &TrackSpec, extra: &[ElementSpec]) -> Layout {
    let mut s = spec.clone();
    s.elements.extend_from_slice(extra);
    build_layout(&s).unwrap()
}

#[test]
fn an_open_section_gets_closing_elements_that_close_it() {
    let s = spec(vec![
        straight(200.0),
        corner(TurnDirection::Right, 120.0),
        straight(80.0),
    ]);
    let layout = build_layout(&s).unwrap();
    assert!(!layout.closed);
    let extra = closing_elements(&s, &layout, 0.0).unwrap();
    assert!((1..=3).contains(&extra.len()));
    let closed = closed_with(&s, &extra);
    assert!(closed.closed && closed.end_gap_m() < 1e-9);
    // New elements start at the last element's exit width.
    assert!(extra.iter().all(|e| e.width_m().eq(&12.0)));
}

#[test]
fn ends_that_already_meet_need_nothing() {
    let square: Vec<ElementSpec> = (0..4)
        .flat_map(|_| [straight(100.0), corner(TurnDirection::Left, 90.0)])
        .collect();
    let mut s = spec(square);
    let layout = build_layout(&s).unwrap();
    assert!(layout.closed);
    assert_eq!(closing_elements(&s, &layout, 0.0), Some(Vec::new()));
    // Open but lined up: still nothing to add.
    s.closed = false;
    let open = build_layout(&s).unwrap();
    assert_eq!(closing_elements(&s, &open, 0.0), Some(Vec::new()));
}

#[test]
fn medium_corners_are_preferred() {
    let s = spec(vec![straight(300.0), corner(TurnDirection::Left, 60.0)]);
    let extra = closing_elements(&s, &build_layout(&s).unwrap(), 0.0).unwrap();
    for e in &extra {
        if let ElementSpec::Corner(c) = e {
            assert!(c.tightness.eq(&CLOSING_TIGHTNESS[0]));
        }
    }
}

#[test]
fn a_layout_that_cannot_grow_gets_none() {
    // At the element limit nothing more can be added.
    let full: Vec<ElementSpec> = (0..MAX_ELEMENTS).map(|_| straight(10.0)).collect();
    let s = spec(full);
    assert!(closing_elements(&s, &build_layout(&s).unwrap(), 0.0).is_none());
    // So does a layout already near the length limit whose ends are far apart.
    let long = spec(vec![straight(MAX_LAYOUT_LENGTH_M - 5.0), straight(4.0)]);
    assert!(closing_elements(&long, &build_layout(&long).unwrap(), 0.0).is_none());
}

#[test]
fn closes_checks_the_built_layout() {
    let s = spec(vec![straight(100.0), straight(100.0)]);
    assert!(!closes(&s, &[straight(10.0)]));
    let back = [
        corner(TurnDirection::Left, 180.0),
        straight(200.0),
        corner(TurnDirection::Left, 180.0),
    ];
    // Two medium U-turns with 200 m between meet the start exactly.
    assert!(closes(&s, &back));
}

#[test]
fn a_lead_straight_starts_the_closing_elements() {
    let s = spec(vec![
        straight(30.0),
        corner(TurnDirection::Right, 180.0),
        straight(40.0),
    ]);
    let layout = build_layout(&s).unwrap();
    let extra = closing_elements(&s, &layout, 60.0).unwrap();
    assert_eq!(extra[0], straight(60.0));
    assert!(closed_with(&s, &extra).closed);
    // Too short to be a straight: no lead.
    let plain = closing_elements(&s, &layout, 0.5).unwrap();
    assert_eq!(plain, closing_elements(&s, &layout, 0.0).unwrap());
}

#[test]
fn lead_straights_need_the_shortest_straight_length() {
    assert_eq!(lead_straight(12.0, 25.0), Some(straight(25.0)));
    assert!(lead_straight(12.0, 0.0).is_none());
}

#[test]
fn ahead_moves_along_the_heading() {
    let p = ahead(
        Pose {
            x: 1.0,
            y: 2.0,
            heading: std::f64::consts::FRAC_PI_2,
        },
        10.0,
    );
    assert!((p.x - 1.0).abs() < 1e-12 && (p.y - 12.0).abs() < 1e-12);
}

#[test]
fn without_slivers_drops_only_the_small_corners() {
    let kept = [
        straight(50.0),
        corner(TurnDirection::Left, MIN_CLOSING_CORNER_DEG),
        corner(TurnDirection::Right, 90.0),
    ];
    let mut all = vec![corner(TurnDirection::Left, MIN_CLOSING_CORNER_DEG - 1.0)];
    all.extend(kept.iter().cloned());
    assert_eq!(without_slivers(&all), kept.to_vec());
    assert!(without_slivers(&[]).is_empty());
}

#[test]
fn closing_never_adds_a_sliver_corner_when_it_can_close_without() {
    // Ends a few degrees off line: a naive solve adds a tiny corner for the difference.
    for tilt in [3.0, 6.0, 8.0] {
        let s = spec(vec![
            straight(200.0),
            corner(TurnDirection::Right, 180.0 - tilt),
            straight(200.0),
        ]);
        let layout = build_layout(&s).unwrap();
        let Some(extra) = closing_elements(&s, &layout, 0.0) else {
            continue;
        };
        assert!(
            extra.iter().all(
                |e| !matches!(e, ElementSpec::Corner(c) if c.turn_deg < MIN_CLOSING_CORNER_DEG)
            ),
            "tilt {tilt}: {extra:?}"
        );
    }
}
