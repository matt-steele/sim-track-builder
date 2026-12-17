//! Unit tests for the tunnel description.

use super::*;

#[test]
fn the_default_tunnel_is_not_built() {
    let t = Tunnel::default();
    assert!(!t.is_built());
    assert!(t.roof_thickness_m > 0.0);
}

#[test]
fn a_tunnel_with_walls_is_built() {
    let t = Tunnel {
        wall_thickness_m: 0.6,
        ..Tunnel::default()
    };
    assert!(t.is_built());
}

#[test]
fn an_empty_saved_tunnel_reads_as_the_default() {
    let t: Tunnel = serde_json::from_str("{}").unwrap();
    assert_eq!(t, Tunnel::default());
    let t: Tunnel = serde_json::from_str(r#"{"wallThicknessM": 0.8}"#).unwrap();
    assert_eq!(t.wall_thickness_m, 0.8);
    assert_eq!(t.side_gap_m, DEFAULT_SIDE_GAP_M);
}
