//! Engine-free half of `TrackShaders` (T-057): the 3D preview's parts named as the
//! editor names them (`road`, `land`, `kerb`, and the drivable area kinds), mapped to the
//! export surface they stand for, and the procedural texture behind a `.kn5`
//! texture name. `shading_api.rs` only converts the results for Godot.

use stb_core::export::{DEFAULT_TEXTURE_SIDE, SurfaceTexture};
use stb_core::ground::SurfaceKind;
use stb_core::scene::{Surface, area_surface};
use stb_core::shading::{TrackShading, surface_shading};
use stb_core::texture::Image;

/// The preview part name for the road (the pit lane draws with it).
pub const ROAD_PART: &str = "road";
/// The preview part name for the land round the track, which exports as grass.
pub const LAND_PART: &str = "land";
/// The preview part name for the kerbs (T-020).
pub const KERB_PART: &str = "kerb";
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

/// How our shaders draw preview part `part`, if it names one.
#[must_use]
pub fn part_shading(part: &str) -> Option<TrackShading> {
    part_surface(part).map(|s| surface_shading(s).0)
}

/// The procedural texture a `.kn5` texture name (`road.dds`) stands for, `side`
/// pixels square, or `None` for a name the export never writes.
#[must_use]
pub fn texture_image(name: &str, side: u32) -> Option<Image> {
    SurfaceTexture::ALL
        .into_iter()
        .find(|k| k.file_name() == name)
        .map(|k| k.image(side))
}

#[cfg(test)]
mod tests;
