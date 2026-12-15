//! Unit tests for the widest-arc lead.

use super::*;
use std::f64::consts::{FRAC_PI_2, PI};

#[test]
fn is_zero_for_no_turn_or_no_usable_width() {
    assert_eq!(widest_arc_lead(0.0, 20.0, 3.0), 0.0);
    assert_eq!(widest_arc_lead(1.0, 20.0, 0.0), 0.0);
}

#[test]
fn grows_with_usable_width_and_stays_finite_on_a_hairpin() {
    assert!(widest_arc_lead(FRAC_PI_2, 25.0, 4.0) > widest_arc_lead(FRAC_PI_2, 25.0, 2.0));
    assert!(widest_arc_lead(PI, 10.0, 3.0).is_finite());
}

#[test]
fn a_corner_lead_uses_its_mean_radius() {
    let corner = CornerFeature {
        element: 0,
        start_s: 10.0,
        end_s: 10.0 + 25.0 * FRAC_PI_2,
        apex_s: vec![],
        side: 1.0,
        turn_deg: 90.0,
    };
    assert_eq!(
        corner_lead(&corner, FRAC_PI_2, 3.0),
        widest_arc_lead(FRAC_PI_2, 25.0, 3.0)
    );
    assert_eq!(corner_lead(&corner, 0.0, 3.0), 0.0);
}
