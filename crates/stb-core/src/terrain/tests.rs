//! Unit tests for the parent module.
use super::*;

#[test]
fn every_error_has_a_message() {
    // Each case renders a distinct, non-empty line.
    let all = [
        TerrainError::BadSpacing,
        TerrainError::BadSize,
        TerrainError::BadOrigin,
        TerrainError::BadValue,
        TerrainError::BadTile,
        TerrainError::BadUvTile,
        TerrainError::NoSuchTile,
    ];
    let texts: Vec<String> = all.iter().map(ToString::to_string).collect();
    for (i, t) in texts.iter().enumerate() {
        assert!(!t.is_empty());
        assert!(texts[i + 1..].iter().all(|o| o != t), "duplicate: {t}");
    }
    assert!(TerrainError::BadSize.to_string().contains("4097"));
}

#[test]
fn smoothstep_eases_and_clamps() {
    // Ends, middle, symmetry, and clamping outside 0..1.
    assert_eq!(smoothstep(0.0), 0.0);
    assert_eq!(smoothstep(1.0), 1.0);
    assert_eq!(smoothstep(0.5), 0.5);
    assert!((smoothstep(0.25) + smoothstep(0.75) - 1.0).abs() < 1e-12);
    assert_eq!(smoothstep(-3.0), 0.0);
    assert_eq!(smoothstep(7.0), 1.0);
}
