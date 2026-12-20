//! The `lighting.foliage` block: leaf-card overrides for the environment and per material.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Leaf-card shader overrides for the whole environment: lifts or recolours every tree with data.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Foliage {
    /// Linear RGB multiplied into every leaf card's colour (white leaves it as authored).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub albedo_tint: Option<[f64; 3]>,
    /// Light that shines through leaves when the sun is behind them, 0 to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translucency: Option<f64>,
    /// Brightness spread between trees, 0 to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tone_variation: Option<f64>,
    /// How far a tree's colour may lean toward yellow-green or blue-green, 0 to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hue_variation: Option<f64>,
    /// How much darker the lower crown is than the top, 0 to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lower_crown_shade: Option<f64>,
    /// Brightness multiplier on the leaf colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leaf_gain: Option<f64>,
    /// How far the leaf colour is pushed towards green, 0 to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leaf_greening: Option<f64>,
    /// Per-material overrides, by manifest material id: they replace the environment-wide values
    /// on that one material (grass blades want a different gain than trees).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub materials: BTreeMap<String, FoliageMaterial>,
}

/// The leaf-card settings one material may override.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoliageMaterial {
    /// Linear RGB multiplied into this material's colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub albedo_tint: Option<[f64; 3]>,
    /// Light that shines through this material's leaves, 0 to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translucency: Option<f64>,
    /// Brightness multiplier on this material's colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leaf_gain: Option<f64>,
    /// How far this material's colour is pushed towards green, 0 to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leaf_greening: Option<f64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn foliage_block_is_all_optional_and_strict() {
        let foliage: Foliage = serde_json::from_str(r#"{"albedo_tint":[2.0,2.5,1.5]}"#).unwrap();
        assert_eq!(foliage.albedo_tint, Some([2.0, 2.5, 1.5]));
        assert!(foliage.translucency.is_none());
        let leafy: Foliage =
            serde_json::from_str(r#"{"leaf_gain":1.5,"leaf_greening":0.5}"#).unwrap();
        assert_eq!(
            (leafy.leaf_gain, leafy.leaf_greening),
            (Some(1.5), Some(0.5))
        );
        assert!(serde_json::from_str::<Foliage>(r#"{"sparkle":1}"#).is_err());
    }

    #[test]
    fn a_material_override_is_keyed_by_id_and_strict() {
        let foliage: Foliage = serde_json::from_str(
            r#"{"leaf_gain":1.5,"materials":{"scatter_grass":{"leaf_gain":1.9,"leaf_greening":0.3}}}"#,
        )
        .unwrap();
        assert_eq!(foliage.materials["scatter_grass"].leaf_gain, Some(1.9));
        assert_eq!(foliage.leaf_gain, Some(1.5));
        let bad = r#"{"materials":{"g":{"wind_speed":1}}}"#;
        assert!(serde_json::from_str::<Foliage>(bad).is_err());
    }
}
