//! The export's procedural textures (T-029, T-165): each kind's file name, image
//! and DDS format.

use crate::scene::{LayerNames, Surface};
use crate::site_photo::LandClass;
use crate::texture::{
    DdsFormat, FLAT_NORMAL, GroundMaterial, Image, LibraryTexture, drift, flat, grain, kerb,
    normal_map, runoff, with_alpha,
};

/// Macro colour that leaves the detail as it is (white, full highlight).
const NEUTRAL_MACRO: [u8; 4] = [u8::MAX; 4];
/// A mask that picks the first (red) detail layer only. Alpha is layer A's weight,
/// so it must be 0.
const FIRST_LAYER_MASK: [u8; 4] = [u8::MAX, 0, 0, 0];
/// The areas' maps: full specular (R) and gloss (G), no reflection (B).
const AREA_MAPS: [u8; 4] = [u8::MAX, u8::MAX, 0, u8::MAX];
/// Side of the plain fills that never carry detail (flat normal, maps), pixels:
/// one compression block.
const PLAIN_SIDE: u32 = 4;
/// Side of the land's no-photo macro colour, pixels: slow patches over the 4 km land
/// square, about 4 m a pixel (T-235). The budget counts the land's macro at
/// the larger of this and a photo's side.
const DRIFT_SIDE: u32 = 1024;
/// The areas' diffuse alpha: AC's `NMDetail` shows the detail by `1 - alpha`, so
/// this is half grain.
const AREA_DIFFUSE_ALPHA: u8 = 128;
/// Slope scale of the detail normal maps made from the detail textures' brightness.
const DETAIL_NORMAL_STRENGTH: f32 = 4.0;

/// One of the export's procedural textures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceTexture {
    /// The road's asphalt detail.
    Road,
    /// The grass detail, for the land, bands and grass areas.
    Grass,
    /// Lighter asphalt for runoff areas.
    Runoff,
    /// Gravel traps.
    Gravel,
    /// Sand.
    Sand,
    /// Kerbs' red and white stripes (T-020).
    Kerb,
    /// The road's macro colour (T-165).
    RoadMacro,
    /// The road's mask.
    RoadMask,
    /// The road's detail normal map, from the asphalt.
    RoadNormal,
    /// The land's macro colour.
    LandMacro,
    /// The land's mask.
    LandMask,
    /// The grass's detail normal map, from the grass.
    GrassNormal,
    /// The areas' fine grain detail.
    AreaGrain,
    /// The grain's normal map.
    AreaGrainNormal,
    /// A flat normal map for the areas' base normal.
    AreaNormal,
    /// The areas' maps.
    AreaMaps,
}

impl SurfaceTexture {
    /// Every kind, in cache slot order.
    pub const ALL: [Self; 16] = [
        Self::Road,
        Self::Grass,
        Self::Runoff,
        Self::Gravel,
        Self::Sand,
        Self::Kerb,
        Self::RoadMacro,
        Self::RoadMask,
        Self::RoadNormal,
        Self::LandMacro,
        Self::LandMask,
        Self::GrassNormal,
        Self::AreaGrain,
        Self::AreaGrainNormal,
        Self::AreaNormal,
        Self::AreaMaps,
    ];

    /// The texture `surface`'s meshes take their own colour from (the pit lane
    /// uses the road's).
    #[must_use]
    pub fn for_surface(surface: Surface) -> Self {
        match surface {
            Surface::Road | Surface::Pit => Self::Road,
            Surface::Grass | Surface::Tarmac => Self::Grass,
            Surface::Runoff => Self::Runoff,
            Surface::Gravel => Self::Gravel,
            Surface::Sand => Self::Sand,
            Surface::Kerb => Self::Kerb,
        }
    }

    /// The texture's file name inside the `.kn5`.
    #[must_use]
    pub fn file_name(self) -> &'static str {
        match self {
            Self::Road => "road.dds",
            Self::Grass => "grass.dds",
            Self::Runoff => "runoff.dds",
            Self::Gravel => "gravel.dds",
            Self::Sand => "sand.dds",
            Self::Kerb => "kerb.dds",
            Self::RoadMacro => "road_macro.dds",
            Self::RoadMask => "road_mask.dds",
            Self::RoadNormal => "road_nm.dds",
            Self::LandMacro => "land_macro.dds",
            Self::LandMask => "land_mask.dds",
            Self::GrassNormal => "grass_nm.dds",
            Self::AreaGrain => "area_grain.dds",
            Self::AreaGrainNormal => "area_grain_nm.dds",
            Self::AreaNormal => "area_flat_nm.dds",
            Self::AreaMaps => "area_maps.dds",
        }
    }

    /// How the texture is stored: BC3 where alpha carries meaning (the road's macro
    /// alpha scales its highlight, masks weight layer A by alpha, the areas' alpha
    /// sets their detail), BC1 for colour only, and the kerb uncompressed as before.
    #[must_use]
    pub fn format(self) -> DdsFormat {
        match self {
            Self::Kerb => DdsFormat::Bgra8,
            Self::Runoff
            | Self::Gravel
            | Self::Sand
            | Self::RoadMacro
            | Self::RoadMask
            | Self::LandMask => DdsFormat::Bc3,
            _ => DdsFormat::Bc1,
        }
    }

    /// The side the texture is made at for an export of `side` pixels: plain
    /// fills (the maps and the masks) are one block, the land's macro is [`DRIFT_SIDE`]; the
    /// other block-compressed kinds round up to whole blocks.
    #[must_use]
    pub fn side_for(self, side: u32) -> u32 {
        let block = DdsFormat::block_side();
        match self {
            // Plain fills: one block says as much as a megapixel (T-218 spends the saving
            // on the land's photo).
            Self::AreaNormal | Self::AreaMaps | Self::RoadMask | Self::LandMask => PLAIN_SIDE,
            Self::LandMacro => DRIFT_SIDE,
            _ if self.format().is_block_compressed() => side.max(1).next_multiple_of(block),
            _ => side,
        }
    }

    /// The ground material this kind is made with: `ground` for the kinds that show
    /// the land's material, the default lawn for every other kind (T-216).
    #[must_use]
    pub fn ground_for(self, ground: GroundMaterial) -> GroundMaterial {
        match self {
            Self::Grass | Self::GrassNormal => ground,
            _ => GroundMaterial::default(),
        }
    }

    /// The texture's image, `side` pixels square, on the default lawn ground.
    #[must_use]
    pub fn image(self, side: u32) -> Image {
        self.image_for(side, GroundMaterial::default())
    }

    /// The texture's image, `side` pixels square, with the land showing `ground`.
    #[must_use]
    pub fn image_for(self, side: u32, ground: GroundMaterial) -> Image {
        match self {
            Self::Road => LibraryTexture::Asphalt.square(side),
            Self::Grass => ground.detail(side),
            Self::Runoff => with_alpha(&runoff(side), AREA_DIFFUSE_ALPHA),
            Self::Gravel => with_alpha(&LibraryTexture::Gravel.square(side), AREA_DIFFUSE_ALPHA),
            Self::Sand => with_alpha(&LibraryTexture::Sand.square(side), AREA_DIFFUSE_ALPHA),
            Self::Kerb => kerb(side),
            Self::RoadMacro => flat(side, NEUTRAL_MACRO),
            Self::LandMacro => drift(side),
            Self::RoadMask | Self::LandMask => flat(side, FIRST_LAYER_MASK),
            Self::RoadNormal => normal_map(
                &LibraryTexture::Asphalt.square(side),
                DETAIL_NORMAL_STRENGTH,
            ),
            Self::GrassNormal => normal_map(&ground.detail(side), DETAIL_NORMAL_STRENGTH),
            Self::AreaGrain => grain(side),
            Self::AreaGrainNormal => normal_map(&grain(side), DETAIL_NORMAL_STRENGTH),
            Self::AreaNormal => flat(side, FLAT_NORMAL),
            Self::AreaMaps => flat(side, AREA_MAPS),
        }
    }

    /// The layer textures' names, as the export writes them.
    #[must_use]
    pub fn layer_names() -> LayerNames<'static> {
        LayerNames {
            road_macro: Self::RoadMacro.file_name(),
            road_mask: Self::RoadMask.file_name(),
            road_normal: Self::RoadNormal.file_name(),
            land_macro: Self::LandMacro.file_name(),
            land_mask: Self::LandMask.file_name(),
            grass_normal: Self::GrassNormal.file_name(),
            land_details: None,
            area_grain: Self::AreaGrain.file_name(),
            area_grain_normal: Self::AreaGrainNormal.file_name(),
            area_normal: Self::AreaNormal.file_name(),
            area_maps: Self::AreaMaps.file_name(),
        }
    }

    /// [`Self::layer_names`] for a land with a site photo (T-241): the land's three extra
    /// detail layers are named too, in the mask's channel order after the grass.
    #[must_use]
    pub fn photo_layer_names() -> LayerNames<'static> {
        LayerNames {
            land_details: Some([
                LandClass::DryDirt.detail_file(),
                LandClass::Scrub.detail_file(),
                LandClass::Gravel.detail_file(),
            ]),
            ..Self::layer_names()
        }
    }

    /// This kind's slot in the cache.
    pub(super) fn slot(self) -> usize {
        self as usize
    }
}

#[cfg(test)]
mod tests;
