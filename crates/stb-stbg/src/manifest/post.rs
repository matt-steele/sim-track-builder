//! The optional `lighting.post` block: post-processing and light strength per environment.
//!
//! Every field has a default equal to the runtime's look before this block existed, so a
//! package without it, or with a partial one, renders as it always did. Which fields a
//! renderer honours depends on it (the Compatibility renderer ignores SSAO, SSR and
//! volumetric fog).

use serde::{Deserialize, Serialize};

/// Default sun light energy, as the runtime's fixed value before this block.
pub const DEFAULT_SUN_ENERGY: f64 = 0.9;
/// Default ambient light energy.
pub const DEFAULT_AMBIENT_ENERGY: f64 = 0.4;
/// Default tonemap white point.
pub const DEFAULT_TONEMAP_WHITE: f64 = 1.0;
/// Default adjustment multiplier (brightness, contrast, saturation: 1 changes nothing).
pub const DEFAULT_ADJUSTMENT: f64 = 1.0;
/// Default distance beyond which the sun casts no shadow, metres.
pub const DEFAULT_SHADOW_DISTANCE_M: f64 = 100.0;

/// Default side of the ground cells instance sets are split into, metres.
pub const DEFAULT_INSTANCE_CELL_M: f64 = 64.0;

/// Default volumetric fog reach, metres (Godot's own is 64).
pub const DEFAULT_FOG_RANGE_M: f64 = 80.0;
/// Default volumetric fog grid width in cells; depth uses the same (Godot's own is 64).
pub const DEFAULT_FOG_GRID: u32 = 48;

/// Quality of screen-space ambient occlusion; lower is cheaper.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)] // The names are the documentation; FORMAT.md lists them.
pub enum SsaoQuality {
    VeryLow,
    Low,
    Medium,
    High,
}

/// Which sky the runtime draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)] // The names are the documentation; FORMAT.md lists them.
pub enum SkyModel {
    Atmosphere,
    Gradient,
}

/// The tone mapper.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)] // The names are the documentation; FORMAT.md lists them.
pub enum Tonemap {
    Linear,
    Reinhard,
    Filmic,
    Aces,
    Agx,
}

/// Post-processing and light strength (STBG-FR-18).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct PostLook {
    /// The tone mapper.
    pub tonemap: Tonemap,
    /// Tonemap white point.
    pub tonemap_white: f64,
    /// Sun light energy.
    pub sun_energy: f64,
    /// Ambient (sky) light energy.
    pub ambient_energy: f64,
    /// Sun shadow distance in metres.
    pub shadow_distance_m: f64,
    /// Screen-space ambient occlusion intensity, 0 for off.
    pub ssao_intensity: f64,
    /// Screen-space ambient occlusion radius in metres.
    pub ssao_radius_m: f64,
    /// Procedural sky colour at the top, linear RGB (the runtime's own when absent).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sky_top_color: Option<[f64; 3]>,
    /// Procedural sky colour at the horizon, linear RGB.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sky_horizon_color: Option<[f64; 3]>,
    /// Colour below the horizon, linear RGB (what shows past the edge of the ground or water).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ground_horizon_color: Option<[f64; 3]>,
    /// Sun light colour, linear RGB.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sun_color: Option<[f64; 3]>,
    /// Cloud cover of the runtime sky shader, 0 clear to 1 overcast (the shader's own when absent).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sky_cloud_cover: Option<f64>,
    /// Angular diameter of the sun disc in the sky shader, degrees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sun_disc_deg: Option<f64>,
    /// Linear RGB of the flat ambient light mixed with the sky's (a warm bounce under a blue sky).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ambient_color: Option<[f64; 3]>,
    /// How much of the ambient light comes from the sky, 0 to 1 (1 is all sky, 0 all `ambient_color`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ambient_sky_contribution: Option<f64>,
    /// How much distance fog tints the sky, 0 to 1 (the runtime default when absent).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fog_sky_affect: Option<f64>,
    /// Which sky to draw: `atmosphere` (the default) or `gradient`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sky_model: Option<SkyModel>,
    /// Haze of the atmosphere sky.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turbidity: Option<f64>,
    /// Multiplier on the atmosphere sun's strength.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sun_strength: Option<f64>,
    /// Viewer altitude for the atmosphere, metres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub altitude_m: Option<f64>,
    /// Meteorological visibility of the haze, kilometres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visibility_km: Option<f64>,
    /// Occlusion quality.
    pub ssao_quality: SsaoQuality,
    /// Draw occlusion at half resolution, which is much cheaper.
    pub ssao_half_res: bool,
    /// Glow (bloom) intensity, 0 for off.
    pub glow_intensity: f64,
    /// Luminance above which pixels glow.
    pub glow_threshold: f64,
    /// Screen-space reflections on or off.
    pub ssr: bool,
    /// Volumetric fog density, 0 for off.
    pub volumetric_fog_density: f64,
    /// How far volumetric fog reaches, metres (shorter is cheaper).
    pub volumetric_fog_range_m: f64,
    /// Volumetric fog grid cells across and deep (smaller is cheaper).
    pub volumetric_fog_grid: u32,
    /// How far fog tints the distance with the sky colour, 0 to 1.
    pub fog_aerial_perspective: f64,
    /// Brightness multiplier.
    pub brightness: f64,
    /// Contrast multiplier.
    pub contrast: f64,
    /// Saturation multiplier.
    pub saturation: f64,
    /// Side of the ground cells trees and other instances are culled in, metres (0: one cell per set).
    pub instance_cell_m: f64,
    /// Distance beyond which instances stop drawing, metres (0: never).
    pub instance_cull_m: f64,
}

impl Default for PostLook {
    /// The look before this block existed: filmic, no extra passes.
    fn default() -> Self {
        Self {
            tonemap: Tonemap::Filmic,
            tonemap_white: DEFAULT_TONEMAP_WHITE,
            sun_energy: DEFAULT_SUN_ENERGY,
            ambient_energy: DEFAULT_AMBIENT_ENERGY,
            shadow_distance_m: DEFAULT_SHADOW_DISTANCE_M,
            ssao_intensity: 0.0,
            ssao_radius_m: 1.0,
            sky_top_color: None,
            sky_horizon_color: None,
            ground_horizon_color: None,
            sun_color: None,
            sky_cloud_cover: None,
            sun_disc_deg: None,
            ambient_color: None,
            ambient_sky_contribution: None,
            fog_sky_affect: None,
            sky_model: None,
            turbidity: None,
            sun_strength: None,
            altitude_m: None,
            visibility_km: None,
            ssao_quality: SsaoQuality::Low,
            ssao_half_res: true,
            glow_intensity: 0.0,
            glow_threshold: 1.0,
            ssr: false,
            volumetric_fog_density: 0.0,
            volumetric_fog_range_m: DEFAULT_FOG_RANGE_M,
            volumetric_fog_grid: DEFAULT_FOG_GRID,
            fog_aerial_perspective: 0.0,
            brightness: DEFAULT_ADJUSTMENT,
            contrast: DEFAULT_ADJUSTMENT,
            saturation: DEFAULT_ADJUSTMENT,
            instance_cell_m: DEFAULT_INSTANCE_CELL_M,
            instance_cull_m: 0.0,
        }
    }
}

/// Open water at a fixed height: a large wavy surface around the track.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Water {
    /// World height of the surface, metres.
    pub level_m: f64,
    /// Side of the square surface, metres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_m: Option<f64>,
    /// World X and Z of the surface's centre; the middle of the chunks when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub centre: Option<[f64; 2]>,
    /// Linear RGB of shallow water.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shallow_color: Option<[f64; 3]>,
    /// Linear RGB of deep water.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deep_color: Option<[f64; 3]>,
    /// Depth over which water turns from shallow to deep colour, metres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depth_fade_m: Option<f64>,
    /// Wave height, metres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wave_height_m: Option<f64>,
    /// Longest wavelength, metres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wave_length_m: Option<f64>,
    /// Wave travel speed multiplier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wave_speed: Option<f64>,
    /// Wave normal strength multiplier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub normal_strength: Option<f64>,
    /// Sun glitter multiplier (higher is sharper highlights).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sun_glitter: Option<f64>,
    /// Width of the shore foam, metres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foam_width_m: Option<f64>,
    /// Height of the sand band above the water on the ground shader, metres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shore_band_m: Option<f64>,
    /// Linear RGB of the dry sand beside the water.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shore_colour: Option<[f64; 3]>,
    /// Linear RGB of the wet ground at the water's edge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wet_colour: Option<[f64; 3]>,
}

/// Ground-shader overrides for the whole environment: the tint and horizon colour that make
/// sand read yellower or redder, and how strongly rock strata and the macro tone show.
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
    /// Material classes (such as `terrain`) the runtime draws with the ground shader, so the tint,
    /// shore sand band and horizon fade reach them; the package gives only `tile_m` materials the shader.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shader_classes: Option<Vec<String>>,
}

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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_block_is_the_default_look() {
        let post: PostLook = serde_json::from_str("{}").unwrap();
        assert_eq!(post, PostLook::default());
    }

    #[test]
    fn the_atmosphere_keys_are_optional_and_the_sky_model_is_checked() {
        let post: PostLook =
            serde_json::from_str(r#"{"sky_model":"gradient","turbidity":2.5,"visibility_km":20}"#)
                .unwrap();
        assert_eq!(post.sky_model, Some(SkyModel::Gradient));
        assert_eq!(post.turbidity, Some(2.5));
        assert!(post.sun_strength.is_none() && post.altitude_m.is_none());
        assert!(serde_json::from_str::<PostLook>(r#"{"sky_model":"foggy"}"#).is_err());
    }

    #[test]
    fn a_partial_block_keeps_the_other_defaults() {
        let post: PostLook =
            serde_json::from_str(r#"{"tonemap":"agx","ssao_intensity":2.0}"#).unwrap();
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
}
