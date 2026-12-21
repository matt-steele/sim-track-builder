//! Engine-free half of `TrackShaders` (T-057): the 3D preview's parts named as the
//! editor names them (`road`, `land`, `kerb`, and the drivable area kinds), mapped to the
//! export surface they stand for, and the procedural texture behind a `.kn5`
//! texture name. `shading_api.rs` only converts the results for Godot.

use stb_core::export::{DEFAULT_TEXTURE_SIDE, SurfaceTexture};
use stb_core::ground::SurfaceKind;
use stb_core::pit::Paint;
use stb_core::scene::{
    Surface, TREE_TEXTURE, area_surface, paint_image, paint_material, paint_texture_name,
    tree_atlas_image, tree_material, wall_image, wall_material, wall_texture_name,
};
use stb_core::shading::{TrackShading, photo_land_shading, shading_of, surface_shading};
use stb_core::site_photo::{LandClass, detail_side};
use stb_core::texture::Image;
use stb_core::texture::{GroundLook, GroundMaterial};
use stb_core::wall::WallLook;

/// The preview part name for the road (the pit lane draws with it).
pub const ROAD_PART: &str = "road";
/// The preview part name for the land round the track, which exports as grass.
pub const LAND_PART: &str = "land";
/// The preview part name for the kerbs (T-020).
pub const KERB_PART: &str = "kerb";
/// What every wall's preview part name starts with; the kind's lower-case name follows.
pub const WALL_PART_PREFIX: &str = "wall_";
/// The preview part name for the trees (T-043), drawn with the export's tree material.
pub const TREE_PART: &str = "trees";
/// Texture side the preview asks for, pixels: the export's default, so the preview
/// looks like an export made with default settings.
pub const PREVIEW_TEXTURE_SIDE: u32 = DEFAULT_TEXTURE_SIDE;

/// The export surface a preview part stands for: `road`, `land`, `kerb`, or a
/// drivable area kind's save name (`asphalt`, `gravel`, `grass`, `sand`).
#[must_use]
pub fn part_surface(part: &str) -> Option<Surface> {
    match part {
        ROAD_PART => Some(Surface::Road),
        LAND_PART => Some(Surface::Grass),
        KERB_PART => Some(Surface::Kerb),
        _ => SurfaceKind::from_name(part).map(area_surface),
    }
}

/// What every pit paint's preview part name starts with; the colour's lower-case name follows.
pub const PAINT_PART_PREFIX: &str = "paint_";

/// The preview part name of `paint` (T-136): `paint_yellow` or `paint_white`.
#[must_use]
pub fn paint_part(paint: Paint) -> String {
    format!("{PAINT_PART_PREFIX}{}", paint.name())
}

/// The paint colour a preview part name stands for, if it is a paint part.
#[must_use]
pub fn part_paint(part: &str) -> Option<Paint> {
    Paint::ALL.into_iter().find(|p| paint_part(*p) == part)
}

/// The preview part name of `look`'s walls (T-022): `wall_concrete`, `wall_tyrewall`,
/// `wall_armco`, `wall_catchfence` and the diffusion layers' `wall_standoff`,
/// `wall_crash`, `wall_crashad`.
#[must_use]
pub fn wall_part(look: WallLook) -> String {
    format!("{WALL_PART_PREFIX}{}", look.name().to_ascii_lowercase())
}

/// The wall look a preview part name stands for, if it is a wall part.
#[must_use]
pub fn part_wall(part: &str) -> Option<WallLook> {
    WallLook::ALL.into_iter().find(|k| wall_part(*k) == part)
}

/// How our shaders draw preview part `part`, if it names one. Walls use the export's
/// wall materials, which have no [`Surface`] (AC's built-in `WALL` key).
#[must_use]
pub fn part_shading(part: &str) -> Option<TrackShading> {
    if part == TREE_PART {
        return Some(shading_of(&tree_material()));
    }
    if let Some(look) = part_wall(part) {
        return Some(shading_of(&wall_material(look)));
    }
    if let Some(paint) = part_paint(part) {
        return Some(shading_of(&paint_material(paint)));
    }
    part_surface(part).map(|s| surface_shading(s).0)
}

/// The `.kn5` names of the textures that follow the track's ground material (T-216): the
/// ones the preview must make again when the material changes.
#[must_use]
pub fn ground_texture_names() -> Vec<&'static str> {
    SurfaceTexture::ALL
        .into_iter()
        .filter(|k| k.ground_for(GroundMaterial::Scrub.into()) != GroundLook::default())
        .map(SurfaceTexture::file_name)
        .collect()
}

/// The uniform to texture-name table of the land when the track has a site photo (T-241):
/// the plain land's, with a detail texture of its own in each of the mask's layers.
#[must_use]
pub fn photo_land_textures() -> Vec<(&'static str, String)> {
    photo_land_shading().textures
}

/// The procedural texture a `.kn5` texture name (`road.dds`) stands for, `side`
/// pixels square, or `None` for a name the export never writes. The tree card atlas
/// (T-043) is the exception: it has its own fixed size and is made once for both.
#[must_use]
pub fn texture_image(name: &str, side: u32) -> Option<Image> {
    texture_image_on(name, side, GroundLook::default())
}

/// [`texture_image`] with the land showing `ground` (T-216): only the grass textures
/// follow it.
#[must_use]
pub fn texture_image_on(name: &str, side: u32, ground: GroundLook) -> Option<Image> {
    if name == TREE_TEXTURE {
        return Some(tree_atlas_image().clone());
    }
    // Wall textures (`wall_armco.dds`) come from the wall kinds, the rest from the surfaces.
    if let Some(look) = WallLook::ALL
        .into_iter()
        .find(|l| wall_texture_name(*l) == name)
    {
        return Some(wall_image(look, side));
    }
    // Paint textures (`paint_white.dds`): yellow is solid, white is grainy.
    if let Some(paint) = Paint::ALL
        .into_iter()
        .find(|p| paint_texture_name(*p) == name)
    {
        return Some(paint_image(paint, side));
    }
    // The site photo's extra land details (`land_dirt.dds`, ...), at the export's side.
    if let Some(class) = LandClass::ALL
        .into_iter()
        .find(|c| *c != LandClass::Grass && c.detail_file() == name)
    {
        return Some(class.detail(detail_side(side)));
    }
    SurfaceTexture::ALL
        .into_iter()
        .find(|k| k.file_name() == name)
        .map(|k| k.image_for(side, ground))
}

#[cfg(test)]
mod tests;
