//! The textures of the multilayer recipe beyond each surface's own detail texture
//! (T-165): the road's and the land's macro colour, mask and detail normal map, and
//! the drivable areas' shared grain detail with its normal map, plus the neutral
//! normal and maps their `NMDetail` material needs.

use crate::kn5::Texture;

/// The layer textures a scene's multilayer and `NMDetail` materials sample.
#[derive(Debug, Clone, PartialEq)]
pub struct LayerTextures {
    /// The road's and pit lane's macro colour (alpha scales the highlight).
    pub road_macro: Texture,
    /// The road's mask: R picks the asphalt detail.
    pub road_mask: Texture,
    /// The road's detail normal map.
    pub road_normal: Texture,
    /// The land's and grass areas' macro colour.
    pub land_macro: Texture,
    /// The land's mask: R picks the grass detail.
    pub land_mask: Texture,
    /// The grass's detail normal map.
    pub grass_normal: Texture,
    /// With a site photo (T-241), the land's other three detail layers: dry dirt, scrub
    /// and gravel, which the mask picks by the photo's colour; `None` for a land of
    /// the grass detail alone.
    pub land_details: Option<[Texture; 3]>,
    /// The drivable areas' fine detail grain.
    pub area_grain: Texture,
    /// The grain's normal map.
    pub area_grain_normal: Texture,
    /// A flat normal map for the areas' base normal slot.
    pub area_normal: Texture,
    /// The areas' maps: full specular and gloss, no reflection.
    pub area_maps: Texture,
}

/// The names of [`LayerTextures`], which is all a material needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayerNames<'a> {
    /// Name of [`LayerTextures::road_macro`].
    pub road_macro: &'a str,
    /// Name of [`LayerTextures::road_mask`].
    pub road_mask: &'a str,
    /// Name of [`LayerTextures::road_normal`].
    pub road_normal: &'a str,
    /// Name of [`LayerTextures::land_macro`].
    pub land_macro: &'a str,
    /// Name of [`LayerTextures::land_mask`].
    pub land_mask: &'a str,
    /// Name of [`LayerTextures::grass_normal`].
    pub grass_normal: &'a str,
    /// Names of [`LayerTextures::land_details`].
    pub land_details: Option<[&'a str; 3]>,
    /// Name of [`LayerTextures::area_grain`].
    pub area_grain: &'a str,
    /// Name of [`LayerTextures::area_grain_normal`].
    pub area_grain_normal: &'a str,
    /// Name of [`LayerTextures::area_normal`].
    pub area_normal: &'a str,
    /// Name of [`LayerTextures::area_maps`].
    pub area_maps: &'a str,
}

impl LayerTextures {
    /// Every texture, in the order the `.kn5` lists them.
    #[must_use]
    pub fn all(&self) -> [&Texture; 10] {
        [
            &self.road_macro,
            &self.road_mask,
            &self.road_normal,
            &self.land_macro,
            &self.land_mask,
            &self.grass_normal,
            &self.area_grain,
            &self.area_grain_normal,
            &self.area_normal,
            &self.area_maps,
        ]
    }

    /// Every texture, owned, in the order of [`Self::all`].
    #[must_use]
    pub fn into_array(self) -> [Texture; 10] {
        [
            self.road_macro,
            self.road_mask,
            self.road_normal,
            self.land_macro,
            self.land_mask,
            self.grass_normal,
            self.area_grain,
            self.area_grain_normal,
            self.area_normal,
            self.area_maps,
        ]
    }

    /// The textures' names.
    #[must_use]
    pub fn names(&self) -> LayerNames<'_> {
        LayerNames {
            road_macro: &self.road_macro.name,
            road_mask: &self.road_mask.name,
            road_normal: &self.road_normal.name,
            land_macro: &self.land_macro.name,
            land_mask: &self.land_mask.name,
            grass_normal: &self.grass_normal.name,
            land_details: self
                .land_details
                .as_ref()
                .map(|details| details.each_ref().map(|t| t.name.as_str())),
            area_grain: &self.area_grain.name,
            area_grain_normal: &self.area_grain_normal.name,
            area_normal: &self.area_normal.name,
            area_maps: &self.area_maps.name,
        }
    }

    /// Placeholder layers with distinct names (`layer0.dds` to `layer9.dds`) and
    /// one byte each, for tests of scenes that do not look at them.
    #[cfg(test)]
    pub(crate) fn sample() -> Self {
        let t = |n: usize| Texture {
            kind: 1,
            name: format!("layer{n}.dds"),
            data: vec![0],
        };
        Self {
            road_macro: t(0),
            road_mask: t(1),
            road_normal: t(2),
            land_macro: t(3),
            land_mask: t(4),
            grass_normal: t(5),
            land_details: None,
            area_grain: t(6),
            area_grain_normal: t(7),
            area_normal: t(8),
            area_maps: t(9),
        }
    }
}

#[cfg(test)]
mod tests;
