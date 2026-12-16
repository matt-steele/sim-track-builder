//! The export's layer textures with the site photo on the land (T-218).

use super::ExportSpec;
use super::textures::{land_macro, layer_textures_for};
use crate::kn5::Texture;
use crate::scene::{LayerTextures, land_plan};
use crate::track::Centreline;

/// The layer textures of an export of `side` pixels: the surface textures on the
/// track's ground, and when it has a site photo (T-218) the land's macro made from it
/// over the land's square round `line`.
pub(super) fn land_layers(
    line: &Centreline,
    spec: &ExportSpec,
    side: u32,
    road_macro: Texture,
) -> LayerTextures {
    let mut layers = layer_textures_for(side, road_macro, spec.ground_material);
    if let Some(photo) = &spec.land_photo {
        layers.land_macro = land_macro(photo, &land_plan(line.frames()), side);
    }
    layers
}

#[cfg(test)]
mod tests;
