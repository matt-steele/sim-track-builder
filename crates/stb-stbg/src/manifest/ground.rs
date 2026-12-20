//! The manifest's optional `lighting.ground` block: ground-shader overrides for the whole
//! environment, which a biome pack or a scenario sets so the look changes with data, not code.

use serde::{Deserialize, Serialize};

/// Ground-shader overrides for the whole environment: the tint and horizon colour that make
/// sand read yellower or redder, how strongly rock strata and the macro tone show, the fine grain,
/// and the procedural relief, rock breakup and scrub speckle that give far hills their detail.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ground {
    /// Linear RGB multiplied into the ground texture.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tint: Option<[f64; 3]>,
    /// Linear RGB the far ground fades to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizon_colour: Option<[f64; 3]>,
    /// How much of the horizon colour shows at the far end, 0 to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizon_strength: Option<f64>,
    /// Linear RGB of the lighter rock strata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rock_colour_a: Option<[f64; 3]>,
    /// Linear RGB of the darker rock strata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rock_colour_b: Option<[f64; 3]>,
    /// Strength of the large-scale tone variation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub macro_strength: Option<f64>,
    /// How strongly rock strata tint slopes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strata_strength: Option<f64>,
    /// Strength of the fine ground grain (turf, gravel), 0 to 1; 0 leaves it off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grain_strength: Option<f64>,
    /// Linear RGB the grained ground's hue is pulled to, at its own brightness.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grain_hue: Option<[f64; 3]>,
    /// How far the hue is pulled, 0 to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grain_hue_mix: Option<f64>,
    /// Brightness of grained ground against the plain ground.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grain_value: Option<f64>,
    /// Finest grain cell, metres (the grain also shows at 4 and 16 times this).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grain_cell_m: Option<f64>,
    /// Contrast of the grain.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grain_contrast: Option<f64>,
    /// Patch mottling cell, metres (also shown at 4 times this).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patch_m: Option<f64>,
    /// Contrast of the patch mottling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patch_contrast: Option<f64>,
    /// Slope (1 - normal.y) where rock starts to show.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rock_slope_start: Option<f64>,
    /// Slope where rock is complete.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rock_slope_end: Option<f64>,
    /// How far noise moves the rock edge, in slope units (brings outcrops onto moderate slopes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rock_breakup: Option<f64>,
    /// Cell of the rock-edge noise, metres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rock_breakup_m: Option<f64>,
    /// 1 samples each ground tile twice at noise-picked offsets so no repeat shows; 0 off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub untile: Option<f64>,
    /// How far procedural relief (bumps and gullies) leans the normal; 0 off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relief_strength: Option<f64>,
    /// Finest relief cell, metres (three coarser octaves at 4x steps).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relief_cell_m: Option<f64>,
    /// Share of downhill gullies in the relief on slopes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relief_gully: Option<f64>,
    /// How much relief darkens hollows and lightens crests in the colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relief_shade: Option<f64>,
    /// How far strata ledges on rock lean the normal; 0 off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strata_relief: Option<f64>,
    /// Share of ground cells with a dark scrub dot at a distance; 0 off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speckle_density: Option<f64>,
    /// Scrub dot cell, metres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speckle_cell_m: Option<f64>,
    /// Linear RGB of the scrub dots.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speckle_colour: Option<[f64; 3]>,
    /// Distance where scrub dots start to fade in, metres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speckle_start_m: Option<f64>,
    /// Distance where scrub dots are fully in, metres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speckle_full_m: Option<f64>,
    /// Material classes (such as `terrain`) the runtime draws with the ground shader, so the tint,
    /// shore sand band and horizon fade reach them; the package gives only `tile_m` materials the shader.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shader_classes: Option<Vec<String>>,
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let arid: Ground = serde_json::from_str(
            r#"{"relief_strength":0.6,"strata_relief":1.0,"untile":1.0,"speckle_colour":[0.27,0.24,0.14],"rock_slope_end":0.62}"#,
        )
        .unwrap();
        assert_eq!(arid.relief_strength, Some(0.6));
        assert_eq!(arid.speckle_colour, Some([0.27, 0.24, 0.14]));
        assert_eq!(arid.rock_slope_end, Some(0.62));
    }
}
