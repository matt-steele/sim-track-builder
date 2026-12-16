//! Builds every file of a track folder in memory.

use super::budget::{DEFAULT_TEXTURE_BUDGET_BYTES, fit_side};
use super::error::ExportError;
use super::paths::{
    FAST_LANE, KN5_EXTENSION, LIGHTING_INI, MAP_INI, MAP_PNG, MODELS_INI, OUTLINE_PNG, PIT_LANE,
    PREVIEW_PNG, SECTIONS_INI, SURFACES_INI, UI_JSON,
};
use super::render::{Bounds, MapView, draw_track};
use super::textures::{
    SurfaceTexture, land_macro, layer_textures_for, prepare_textures_for, road_macro,
    surface_texture_for,
};
use crate::acdata::{
    AiParams, LapSection, MapPlacement, Run, SpeedLimit, TrackInfo, lighting_ini, map_ini,
    models_ini, sections_ini, surfaces_ini, ui_track_json, write_pit_lane, write_racing_line,
};
use crate::details::DEFAULT_TAGS;
use crate::kn5::write_kn5;
use crate::scene::land_plan;
use crate::scene::{AreaTextures, SceneAssets, SceneSpec, Surface, build_scene};
use crate::site_photo::SitePhoto;
use crate::sky::{SkySettings, ac_sun, geotags};
use crate::texture::{GroundMaterial, Image, encode_png};
use crate::track::{Centreline, Frame};

/// Smallest procedural texture side, pixels.
pub const MIN_TEXTURE_SIDE: u32 = 4;
/// Largest procedural texture side, pixels.
pub const MAX_TEXTURE_SIDE: u32 = 4096;
/// Default procedural texture side, pixels.
pub const DEFAULT_TEXTURE_SIDE: u32 = 512;
/// Description of a track nobody has described yet.
const DEFAULT_DESCRIPTION: &str = "Track made with Sim Track Builder";
/// Country and city shown until the user sets them.
const DEFAULT_PLACE: &str = "Unknown";
/// Size of `ui/outline.png`, pixels (as Mugello).
pub const OUTLINE_SIZE: (u32, u32) = (365, 192);
/// Size of `ui/preview.png`, pixels.
pub const PREVIEW_SIZE: (u32, u32) = (355, 200);
/// Empty border round the track in the UI images, pixels.
const UI_MARGIN_PX: f64 = 12.0;
/// Empty border round the track in `map.png`, pixels.
pub const MAP_MARGIN_PX: f64 = 20.0;
/// Longest side of `map.png`, pixels.
pub const MAP_MAX_SIDE_PX: f64 = 2048.0;
/// Size of the car marker AC draws on the map, pixels.
const MAP_DRAWING_SIZE_PX: f64 = 10.0;
/// Fully transparent pixel.
const CLEAR: [u8; 4] = [0, 0, 0, 0];
/// White, for the outline and map.
const WHITE: [u8; 4] = [255, 255, 255, 255];
/// Dark grey backdrop of the preview.
const PREVIEW_BACKGROUND: [u8; 4] = [38, 42, 46, 255];
/// Light grey track of the preview.
const PREVIEW_TRACK: [u8; 4] = [190, 195, 200, 255];

/// The AI line through the pits (T-039).
#[derive(Debug, Clone, PartialEq)]
pub struct PitAi {
    /// The open path in world space, from where it leaves the racing line to where it
    /// rejoins it, with distances rising from 0.
    pub path: Vec<Frame>,
    /// The pit speed limit along it.
    pub limit: SpeedLimit,
}

/// Everything the exporter needs besides the centreline.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportSpec {
    /// Scene settings; `scene.name` is the track id (folder and `.kn5` name).
    pub scene: SceneSpec,
    /// AI line settings.
    pub ai: AiParams,
    /// Name shown in the track picker.
    pub display_name: String,
    /// One-line description.
    pub description: String,
    /// Country shown in the picker.
    pub country: String,
    /// City shown in the picker.
    pub city: String,
    /// Picker tags, such as `circuit`.
    pub tags: Vec<String>,
    /// Who made the track; left out of `ui_track.json` when empty.
    pub author: String,
    /// The track's own version text; left out of `ui_track.json` when empty.
    pub version: String,
    /// Side of the procedural textures, pixels.
    pub texture_side: u32,
    /// The most the textures may take, bytes: a side that would pass it is stepped down
    /// (see [`fit_side`]).
    pub texture_budget_bytes: u64,
    /// The pit lane's AI line, when the track has a pit lane (`scene.pit` holds its road).
    pub pit_ai: Option<PitAi>,
    /// The sky settings: the sun's path for `data/lighting.ini` and the place for geotags.
    pub sky: SkySettings,
    /// The named corners as parts of the lap, for `data/sections.ini`; none writes no file.
    pub sections: Vec<LapSection>,
    /// What the land and grass areas look like (T-216); the lawn by default.
    pub ground_material: GroundMaterial,
    /// The background photo to lay on the land when `ground_material` is the site photo
    /// (T-218); the land's colour map is made from it.
    pub land_photo: Option<SitePhoto>,
}

impl ExportSpec {
    /// Defaults for a track whose id is `id`; the display name starts as the id.
    #[must_use]
    pub fn new(id: &str) -> Self {
        Self {
            scene: SceneSpec::new(id),
            ai: AiParams::default(),
            display_name: id.to_owned(),
            description: DEFAULT_DESCRIPTION.to_owned(),
            country: DEFAULT_PLACE.to_owned(),
            city: DEFAULT_PLACE.to_owned(),
            tags: DEFAULT_TAGS.iter().map(|t| (*t).to_owned()).collect(),
            author: String::new(),
            version: String::new(),
            texture_side: DEFAULT_TEXTURE_SIDE,
            texture_budget_bytes: DEFAULT_TEXTURE_BUDGET_BYTES,
            pit_ai: None,
            sky: SkySettings::default(),
            sections: Vec::new(),
            ground_material: GroundMaterial::default(),
            land_photo: None,
        }
    }
}

/// One file of the folder: its path under the track folder and its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackFile {
    /// Forward-slash path relative to the track folder, such as `ai/fast_lane.ai`.
    pub path: String,
    /// File contents.
    pub bytes: Vec<u8>,
}

/// The whole track folder, in memory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackFiles {
    /// The track id, which names the `.kn5`.
    pub id: String,
    /// Every file.
    pub files: Vec<TrackFile>,
}

impl TrackFiles {
    /// The bytes of the file at `path`, if present.
    #[must_use]
    pub fn get(&self, path: &str) -> Option<&[u8]> {
        self.files
            .iter()
            .find(|f| f.path == path)
            .map(|f| f.bytes.as_slice())
    }
}

/// A file made from text.
fn text_file(path: &str, text: String) -> TrackFile {
    TrackFile {
        path: path.to_owned(),
        bytes: text.into_bytes(),
    }
}

/// A PNG file.
fn png_file(path: &str, image: &Image) -> Result<TrackFile, ExportError> {
    Ok(TrackFile {
        path: path.to_owned(),
        bytes: encode_png(image)?,
    })
}

/// `map.png` and the `map.ini` that places it.
fn map_files(line: &Centreline) -> Result<[TrackFile; 2], ExportError> {
    let view = MapView::at_scale(&Bounds::of(line), MAP_MARGIN_PX, MAP_MAX_SIDE_PX);
    let image = draw_track(line, &view, CLEAR, WHITE);
    let placement = MapPlacement {
        width: f64::from(view.width_px),
        height: f64::from(view.height_px),
        margin: MAP_MARGIN_PX,
        // AC maps a world point to pixel = (world + offset) / scale_factor, so the scale is
        // metres per pixel and the offsets are in metres.
        scale_factor: 1.0 / view.px_per_m,
        max_size: f64::from(view.width_px.max(view.height_px)),
        x_offset: view.origin_x / view.px_per_m,
        z_offset: view.origin_z / view.px_per_m,
        drawing_size: MAP_DRAWING_SIZE_PX,
    };
    Ok([
        png_file(MAP_PNG, &image)?,
        text_file(MAP_INI, map_ini(&placement)?),
    ])
}

/// The two UI images.
fn ui_images(line: &Centreline) -> Result<[TrackFile; 2], ExportError> {
    let bounds = Bounds::of(line);
    let draw = |(w, h): (u32, u32), background, colour| {
        let view = MapView::fit(&bounds, w, h, UI_MARGIN_PX);
        draw_track(line, &view, background, colour)
    };
    Ok([
        png_file(OUTLINE_PNG, &draw(OUTLINE_SIZE, CLEAR, WHITE))?,
        png_file(
            PREVIEW_PNG,
            &draw(PREVIEW_SIZE, PREVIEW_BACKGROUND, PREVIEW_TRACK),
        )?,
    ])
}

/// `ui/ui_track.json` for the track.
fn ui_json(line: &Centreline, spec: &ExportSpec) -> Result<TrackFile, ExportError> {
    // Positive area means clockwise on the map (Z down), as calibrated on Mugello. An
    // open road has no lap to go round (T-071).
    let run = if line.is_open() {
        Run::PointToPoint
    } else if line.signed_area_xz() > 0.0 {
        Run::Clockwise
    } else {
        Run::Anticlockwise
    };
    let info = TrackInfo {
        name: spec.display_name.clone(),
        description: spec.description.clone(),
        tags: spec.tags.clone(),
        country: spec.country.clone(),
        city: spec.city.clone(),
        length_m: line.length_3d(),
        width_m: line.mean_width(),
        pitboxes: spec.scene.box_count(),
        run,
        author: spec.author.clone(),
        version: spec.version.clone(),
        geotags: spec.sky.location.map(geotags),
    };
    Ok(text_file(UI_JSON, ui_track_json(&info)?))
}

/// Builds every file of the track folder for `line`, its AI line following the centreline.
///
/// # Errors
/// [`ExportError`] if any part of the track cannot be built.
pub fn build_track_files(line: &Centreline, spec: &ExportSpec) -> Result<TrackFiles, ExportError> {
    build_track_files_with_ai(line, line, spec)
}

/// Builds every file of the track folder for the road `line`, writing `ai/fast_lane.ai`
/// from `ai_line` (the racing line, see [`ai_centreline`](crate::line::ai_centreline)),
/// and `ai/pit_lane.ai` when `spec` has a pit lane.
///
/// # Errors
/// [`ExportError`] if any part of the track cannot be built.
pub fn build_track_files_with_ai(
    line: &Centreline,
    ai_line: &Centreline,
    spec: &ExportSpec,
) -> Result<TrackFiles, ExportError> {
    let road_macro = road_textures(line, ai_line, spec)?;
    build_track_files_with_macro(line, ai_line, spec, road_macro)
}

/// Makes the textures an export of the road `line` needs before its scene builds:
/// it warms the surface texture cache and paints the road's worn macro texture along
/// `ai_line` (T-175), which it returns. These need only the lap, the AI line, the pit
/// lane and the texture side, so the editor makes them on another thread while the
/// scenery builds (T-029).
///
/// # Errors
/// [`ExportError::BadSetting`] for a texture side out of range, or
/// [`ExportError::Ai`] if the AI settings cannot sample the line.
pub fn road_textures(
    line: &Centreline,
    ai_line: &Centreline,
    spec: &ExportSpec,
) -> Result<crate::kn5::Texture, ExportError> {
    // Step 1: refuse a side the encoder cannot make.
    let side = checked_side(spec)?;
    // Step 2: the surface textures depend only on their size, so repeat exports reuse them.
    prepare_textures_for(&SurfaceTexture::ALL, side, spec.ground_material);
    // Step 3: the worn macro belongs to this track, so it is painted every time.
    let pit = spec.scene.pit.as_ref().map_or(&[][..], |p| p.lane.frames());
    road_macro(line, ai_line, pit, &spec.ai, side)
}

/// The layer textures of an export of `side` pixels: the surface textures on the
/// track's ground, and when it has a site photo (T-218) the land's macro made from it
/// over the land's square round `line`.
fn land_layers(
    line: &Centreline,
    spec: &ExportSpec,
    side: u32,
    road_macro: crate::kn5::Texture,
) -> crate::scene::LayerTextures {
    let mut layers = layer_textures_for(side, road_macro, spec.ground_material);
    if let Some(photo) = &spec.land_photo {
        layers.land_macro = land_macro(photo, &land_plan(line.frames()), side);
    }
    layers
}

/// Builds every file of the track folder like [`build_track_files_with_ai`], with the
/// road macro texture `road_macro` already made by [`road_textures`] for this `line`,
/// `ai_line` and `spec`.
///
/// # Errors
/// [`ExportError`] if any part of the track cannot be built.
pub fn build_track_files_with_macro(
    line: &Centreline,
    ai_line: &Centreline,
    spec: &ExportSpec,
    road_macro: crate::kn5::Texture,
) -> Result<TrackFiles, ExportError> {
    let side = checked_side(spec)?;
    let id = &spec.scene.name;
    let ground = spec.ground_material;
    let assets = SceneAssets {
        road: surface_texture_for(SurfaceTexture::Road, side, ground),
        grass: surface_texture_for(SurfaceTexture::Grass, side, ground),
        areas: spec.scene.ground.as_ref().map(|_| AreaTextures {
            runoff: surface_texture_for(SurfaceTexture::Runoff, side, ground),
            gravel: surface_texture_for(SurfaceTexture::Gravel, side, ground),
            sand: surface_texture_for(SurfaceTexture::Sand, side, ground),
        }),
        kerb: (!spec.scene.kerbs.is_empty())
            .then(|| surface_texture_for(SurfaceTexture::Kerb, side, ground)),
        layers: land_layers(line, spec, side, road_macro),
    };
    let kn5_name = format!("{id}.{KN5_EXTENSION}");
    let mut files = vec![
        TrackFile {
            path: kn5_name.clone(),
            bytes: write_kn5(&build_scene(line, &spec.scene, assets)?)?,
        },
        text_file(MODELS_INI, models_ini(&[&kn5_name])),
        text_file(SURFACES_INI, surfaces_ini(&Surface::ALL)),
        TrackFile {
            path: FAST_LANE.to_owned(),
            bytes: write_racing_line(ai_line, &spec.ai)?,
        },
        ui_json(line, spec)?,
        text_file(LIGHTING_INI, lighting_ini(ac_sun(&spec.sky))),
    ];
    if let Some(pit) = &spec.pit_ai {
        files.push(TrackFile {
            path: PIT_LANE.to_owned(),
            bytes: write_pit_lane(&pit.path, &spec.ai, Some(pit.limit))?,
        });
    }
    // The named corners, when there are any, so they show on the timing screen.
    if !spec.sections.is_empty() {
        files.push(text_file(SECTIONS_INI, sections_ini(&spec.sections)));
    }
    files.extend(map_files(line)?);
    files.extend(ui_images(line)?);
    Ok(TrackFiles {
        id: id.clone(),
        files,
    })
}

/// `spec`'s texture side, checked to be one the encoder can make and stepped down to
/// fit its texture budget.
///
/// # Errors
/// [`ExportError::BadSetting`] for a side out of range.
fn checked_side(spec: &ExportSpec) -> Result<u32, ExportError> {
    let side = spec.texture_side;
    if (MIN_TEXTURE_SIDE..=MAX_TEXTURE_SIDE).contains(&side) {
        // The side the budget allows (T-201).
        Ok(fit_side(side, spec.texture_budget_bytes))
    } else {
        Err(ExportError::BadSetting("texture size"))
    }
}

#[cfg(test)]
mod tests;
