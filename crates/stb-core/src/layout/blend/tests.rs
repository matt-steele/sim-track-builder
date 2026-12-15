//! Unit tests for width blending.

use super::*;
use crate::layout::spec::{ElementSpec, Pose, StraightSpec};
use crate::layout::table::build_table;

/// Two straights of different widths placed end to end.
fn pair(first_len: f64) -> Vec<Placed> {
    let a = build_table(
        &ElementSpec::Straight(StraightSpec {
            width_m: 10.0,
            length_m: Some(first_len),
        }),
        Pose::default(),
    );
    let b = build_table(
        &ElementSpec::Straight(StraightSpec {
            width_m: 6.0,
            length_m: Some(30.0),
        }),
        a.end(),
    );
    let start_s = a.length_m;
    vec![
        Placed {
            table: a,
            start_s: 0.0,
        },
        Placed { table: b, start_s },
    ]
}

#[test]
fn a_width_step_fades_over_the_blend_distance() {
    let mut placed = pair(20.0);
    blend_width_joins(&mut placed);
    let b = &placed[1].table;
    // Starts at the previous width, ends at its own after the blend distance.
    assert!((b.half_width[0] - 5.0).abs() < 1e-9);
    assert!((b.half_width[b.steps] - 3.0).abs() < 1e-9);
    // The first element is untouched.
    assert!(
        placed[0]
            .table
            .half_width
            .iter()
            .all(|&w| (w - 5.0).abs() < 1e-12)
    );
}

#[test]
fn equal_widths_need_no_blend() {
    let a = build_table(
        &ElementSpec::Straight(StraightSpec {
            width_m: 8.0,
            length_m: Some(10.0),
        }),
        Pose::default(),
    );
    let b = a.clone();
    let mut placed = vec![
        Placed {
            table: a,
            start_s: 0.0,
        },
        Placed {
            table: b.clone(),
            start_s: 10.0,
        },
    ];
    blend_width_joins(&mut placed);
    assert_eq!(placed[1].table, b);
}
