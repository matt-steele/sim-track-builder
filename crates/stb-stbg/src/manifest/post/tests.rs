//! Tests for the post-processing look block.

use super::*;

#[test]
fn an_empty_block_is_the_default_look() {
    let post: PostLook = serde_json::from_str("{}").unwrap();
    assert_eq!(post, PostLook::default());
}

#[test]
fn the_atmosphere_keys_are_optional_and_the_sky_model_is_checked() {
    let post: PostLook = serde_json::from_str(
        r#"{"sky_model":"gradient","turbidity":2.5,"visibility_km":20,"sun_bloom":0.4}"#,
    )
    .unwrap();
    assert_eq!(post.sky_model, Some(SkyModel::Gradient));
    assert_eq!(post.turbidity, Some(2.5));
    assert!(post.sun_strength.is_none() && post.altitude_m.is_none());
    assert!(serde_json::from_str::<PostLook>(r#"{"sky_model":"foggy"}"#).is_err());
}

#[test]
fn a_partial_block_keeps_the_other_defaults() {
    let post: PostLook = serde_json::from_str(r#"{"tonemap":"agx","ssao_intensity":2.0}"#).unwrap();
    assert_eq!(post.tonemap, Tonemap::Agx);
    assert!((post.ssao_intensity - 2.0).abs() < f64::EPSILON);
    assert!((post.sun_energy - DEFAULT_SUN_ENERGY).abs() < f64::EPSILON);
}

#[test]
fn ground_block_is_all_optional_and_strict() {
    let ground: Ground = serde_json::from_str(r#"{"tint":[1.0,0.9,0.7]}"#).unwrap();
    assert_eq!(ground.tint, Some([1.0, 0.9, 0.7]));
    assert!(ground.horizon_colour.is_none());
    assert!(serde_json::from_str::<Ground>(r#"{"sparkle":1}"#).is_err());
    let gravel: Ground = serde_json::from_str(
        r#"{"grain_strength":1.0,"grain_hue":[0.56,0.52,0.47],"patch_m":1.5}"#,
    )
    .unwrap();
    assert_eq!(gravel.grain_hue, Some([0.56, 0.52, 0.47]));
    assert_eq!(gravel.patch_m, Some(1.5));
}

#[test]
fn water_needs_only_a_level() {
    let water: Water = serde_json::from_str(r#"{"level_m":1.5}"#).unwrap();
    assert!((water.level_m - 1.5).abs() < f64::EPSILON);
    assert!(water.size_m.is_none() && water.centre.is_none());
    assert!(serde_json::from_str::<Water>(r#"{"depth":2}"#).is_err());
}

#[test]
fn a_misspelt_key_is_refused() {
    assert!(serde_json::from_str::<PostLook>(r#"{"ssao":1}"#).is_err());
}
