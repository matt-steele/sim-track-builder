//! Unit tests for the parent module.
use super::*;
use crate::terrain::GridSpec;

/// A `cols` x `rows` grid at 1 m spacing, heights from `f(col, row)`.
fn ground(cols: usize, rows: usize, f: impl Fn(usize, usize) -> f64) -> Heightfield {
    let spec = GridSpec {
        origin_x: 0.0,
        origin_z: 0.0,
        spacing_m: 1.0,
        cols,
        rows,
    };
    let mut hf = Heightfield::flat(spec, 0.0).unwrap();
    for row in 0..rows {
        for col in 0..cols {
            hf.set_height(col, row, f(col, row));
        }
    }
    hf
}

#[test]
fn level_orders_heights_totally_even_for_nan() {
    assert!(Level(1.0) < Level(2.0));
    assert_eq!(Level(1.0).partial_cmp(&Level(1.0)), Some(Ordering::Equal));
    assert!(Level(f64::NAN) > Level(f64::INFINITY));
}

#[test]
fn neighbours_stop_at_the_grid_edge() {
    // A corner has 3 neighbours, an edge 5, the middle 8.
    assert_eq!(neighbours(0, 3, 3).count(), 3);
    assert_eq!(neighbours(1, 3, 3).count(), 5);
    assert_eq!(neighbours(4, 3, 3).count(), 8);
}

#[test]
fn every_node_is_reached_once_after_its_receiver() {
    let hf = ground(9, 7, |c, r| ((c * 7 + r * 3) % 5) as f64);
    let flooded = flood(&hf);
    assert_eq!(flooded.order.len(), 63);
    let mut place = vec![0; 63];
    for (at, &i) in flooded.order.iter().enumerate() {
        place[i] = at;
    }
    for i in 0..63 {
        if flooded.receiver[i] != OUTLET {
            assert!(place[flooded.receiver[i]] < place[i]);
        }
    }
}

#[test]
fn flooding_raises_a_pit_to_its_spill_height() {
    // A bowl: rim 5 m, floor 0 m.
    let hf = ground(7, 7, |c, r| {
        if (2..5).contains(&c) && (2..5).contains(&r) {
            0.0
        } else {
            5.0
        }
    });
    let flooded = flood(&hf);
    assert_eq!(flooded.level[3 * 7 + 3], 5.0);
}

#[test]
fn a_slope_drains_down_a_line_to_the_low_edge() {
    // Falls toward row 0 (the north edge): the middle column collects what is above it.
    let hf = ground(5, 6, |_, r| r as f64);
    let flow = flow_accumulation(&hf);
    assert_eq!(flow.get(2, 5), 1.0);
    assert_eq!(flow.get(2, 1), 5.0);
    assert!(flow.get(2, 0) >= 5.0);
}

#[test]
fn a_valley_gathers_the_water_of_both_sides() {
    // A V valley along Z, floor at column 3 falling toward row 0.
    let hf = ground(7, 8, |c, r| (c as f64 - 3.0).abs() * 2.0 + r as f64 * 0.1);
    let flow = flow_accumulation(&hf);
    // The floor at row 4 carries more than the hillside beside it.
    assert!(flow.get(3, 4) > 3.0 * flow.get(1, 4));
}

#[test]
fn steepest_prefers_the_straight_drop_over_a_flatter_diagonal() {
    let hf = ground(3, 3, |c, r| {
        if (c, r) == (1, 1) {
            2.0
        } else if (c, r) == (1, 0) {
            0.0
        } else {
            1.0
        }
    });
    let mut flooded = flood(&hf);
    steepest(&mut flooded, 3, 3, 1.0);
    assert_eq!(flooded.receiver[4], 1);
}

#[test]
fn total_water_leaving_the_grid_is_every_node() {
    // Every node's one unit of rain ends at an outlet on the edge.
    let hf = ground(11, 11, |c, r| {
        ((c as f64 - 5.0).powi(2) + (r as f64 - 5.0).powi(2)).sqrt()
    });
    let flow = flow_accumulation(&hf);
    let mut leaving = 0.0;
    let flooded = {
        let mut f = flood(&hf);
        steepest(&mut f, 11, 11, 1.0);
        f
    };
    for i in 0..121 {
        if flooded.receiver[i] == OUTLET {
            leaving += flow.values()[i];
        }
    }
    assert_eq!(leaving, 121.0);
}
