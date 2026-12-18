//! `TrackShaders`: our track shaders' view of the 3D preview's parts, as seen from
//! `GDScript` (T-057). The mapping is `stb_core::shading` and the part names are in
//! [`crate::shading_view`]; this file only converts types, so the `GDScript` unit
//! tests in `godot/tests/` cover it.

use godot::prelude::*;
use stb_core::shading::TrackShading;
use stb_core::shading::table::EMISSIVE_UNIFORM;
use stb_core::texture::GroundLook;

use crate::shading_view::{
    KERB_PART, LAND_PART, PREVIEW_TEXTURE_SIDE, ROAD_PART, TREE_PART, ground_texture_names,
    part_shading, photo_land_textures, texture_image_on,
};

/// Describes how to draw each preview part with our track shaders. Stateless.
#[derive(GodotClass)]
#[class(base=RefCounted, init)]
pub struct TrackShaders;

#[godot_api]
impl TrackShaders {
    /// Texture side the preview uses, pixels.
    #[constant]
    const PREVIEW_TEXTURE_SIDE: i64 = PREVIEW_TEXTURE_SIDE as i64;

    /// The preview part name of the road.
    #[func]
    fn road_part() -> GString {
        ROAD_PART.into()
    }

    /// The preview part name of the land round the track.
    #[func]
    fn land_part() -> GString {
        LAND_PART.into()
    }

    /// The preview part name of the kerbs (T-020).
    #[func]
    fn kerb_part() -> GString {
        KERB_PART.into()
    }

    /// The preview part name of the trees (T-043).
    #[func]
    fn tree_part() -> GString {
        TREE_PART.into()
    }

    /// How to draw preview part `part` (`road`, `land`, `kerb` or an area kind): `shader`
    /// (resource path), `floats` (uniform to value), `emissive_uniform` and `emissive`
    /// (a `Color`), and `textures` (uniform to `.kn5` texture name). Empty for an unknown part.
    #[func]
    fn part_shading(part: GString) -> VarDictionary {
        part_shading(&part.to_string()).map_or_else(VarDictionary::new, |s| shading_dict(&s))
    }

    /// The `.kn5` names of the textures that follow the track's ground material.
    #[func]
    fn ground_texture_names() -> PackedStringArray {
        ground_texture_names()
            .into_iter()
            .map(GString::from)
            .collect()
    }

    /// The land's uniform to `.kn5` texture name table for a track with a site photo
    /// (T-241): the plain land's, with its own detail texture in each mask layer.
    #[func]
    fn photo_land_textures() -> VarDictionary {
        let mut d = VarDictionary::new();
        for (uniform, name) in photo_land_textures() {
            d.set(uniform, name.as_str());
        }
        d
    }

    /// The procedural texture behind `.kn5` texture `name` at `side` pixels, as
    /// `width`, `height` and `rgba` (8 bits a channel), or empty for an unknown name.
    #[func]
    fn texture_rgba(name: GString, side: i64) -> VarDictionary {
        Self::texture_rgba_on(name, side, GString::new())
    }

    /// [`Self::texture_rgba`] with the land showing ground look `ground` (a key from
    /// `TrackSession.ground_look`: a material id, then `#rrggbb` for a picked colour;
    /// an unknown id is the lawn).
    #[func]
    fn texture_rgba_on(name: GString, side: i64, ground: GString) -> VarDictionary {
        // A negative side falls back to the preview's size.
        let side = u32::try_from(side).unwrap_or(PREVIEW_TEXTURE_SIDE);
        let ground = GroundLook::from_key(&ground.to_string());
        let mut d = VarDictionary::new();
        if let Some(image) = texture_image_on(&name.to_string(), side, ground) {
            d.set("width", i64::from(image.width()));
            d.set("height", i64::from(image.height()));
            d.set("rgba", &PackedByteArray::from(image.rgba()));
        }
        d
    }
}

/// The dictionary `part_shading` returns.
fn shading_dict(shading: &TrackShading) -> VarDictionary {
    // Uniform values and texture bindings become dictionaries keyed by uniform name.
    let mut floats = VarDictionary::new();
    for &(name, value) in &shading.floats {
        floats.set(name, f64::from(value));
    }
    let mut textures = VarDictionary::new();
    for (uniform, texture) in &shading.textures {
        textures.set(*uniform, texture.as_str());
    }
    let [red, green, blue] = shading.emissive;
    let mut out = VarDictionary::new();
    out.set("shader", shading.variant.resource_path().as_str());
    out.set("floats", &floats);
    out.set("emissive_uniform", EMISSIVE_UNIFORM);
    out.set("emissive", Color::from_rgb(red, green, blue));
    out.set("textures", &textures);
    out
}
