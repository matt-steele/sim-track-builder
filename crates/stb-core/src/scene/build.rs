//! Builds the whole `.kn5` for a track from its centreline.

use std::fmt;

use super::Surface;
use super::markers::{MAX_SLOTS, MarkerLayout, marker_extent, place_markers};
use crate::kn5::{Kn5, Material, MaterialProperty, Mesh, Node, Sampler, Texture};
use crate::mesh::{RibbonError, RibbonSpec, ribbon_meshes};
use crate::track::{Centreline, Frame};

/// Default grass band width either side of the road, metres.
pub const DEFAULT_GRASS_M: f64 = 30.0;
/// Default metres of road per texture repeat along the track.
pub const DEFAULT_UV_ALONG_M: f64 = 10.0;
/// Default metres per texture repeat across a grass band.
pub const DEFAULT_GRASS_TILE_M: f64 = 10.0;
/// Default number of grid slots.
pub const DEFAULT_GRID_SLOTS: usize = 12;
/// Default number of pit boxes.
pub const DEFAULT_PIT_BOXES: usize = 12;
/// Largest vertex count per ground mesh; stays under the kn5 limit.
const MESH_VERTEX_LIMIT: usize = 60_000;
/// Name of the material the marker cubes use.
const MARKER_MATERIAL: &str = "markers";
/// Material indices, matching the order the materials are written.
const ROAD_MATERIAL_INDEX: i32 = 0;
/// Index of the grass material.
const GRASS_MATERIAL_INDEX: i32 = 1;
/// Index of the marker material.
const MARKER_MATERIAL_INDEX: i32 = 2;
/// Most the heading may change, radians, over the stretch the grid and pits use (about 0.6 degrees).
const STRAIGHT_TOLERANCE_RAD: f64 = 0.01;
/// AC shader every material here uses.
const SHADER: &str = "ksPerPixel";

/// What to build.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneSpec {
    /// Track id, used for the root node name (`FBX: <id>.fbx`).
    pub name: String,
    /// Grass band width on each side of the road, metres.
    pub grass_width_m: f64,
    /// Metres of track per texture repeat along the road and grass.
    pub uv_along_tile_m: f64,
    /// Metres per texture repeat across a grass band.
    pub grass_tile_m: f64,
    /// Grid slots to place, 1 to 24.
    pub grid_slots: usize,
    /// Pit boxes to place, 1 to 24.
    pub pit_boxes: usize,
}

impl SceneSpec {
    /// A spec with the default sizes for a track called `name`.
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            grass_width_m: DEFAULT_GRASS_M,
            uv_along_tile_m: DEFAULT_UV_ALONG_M,
            grass_tile_m: DEFAULT_GRASS_TILE_M,
            grid_slots: DEFAULT_GRID_SLOTS,
            pit_boxes: DEFAULT_PIT_BOXES,
        }
    }
}

/// The textures the materials sample. Each is a whole DDS file.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneAssets {
    /// Road texture, named by its `name` field in the `.kn5`.
    pub road: Texture,
    /// Grass texture.
    pub grass: Texture,
}

/// Why a scene could not be built.
#[derive(Debug, Clone, PartialEq)]
pub enum SceneError {
    /// A ground mesh could not be built.
    Mesh(RibbonError),
    /// A slot count is 0 or above 24; holds which one.
    BadSlots(&'static str),
    /// A width or tile size is not a positive finite number; holds which one.
    BadSize(&'static str),
    /// The track name or a texture name is empty, has odd characters, or repeats; holds which.
    BadName(&'static str),
    /// The road bends within the stretch the grid and pit boxes need.
    NotStraight,
}

impl fmt::Display for SceneError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        match self {
            Self::Mesh(e) => write!(f, "{e}"),
            Self::BadSlots(what) => write!(f, "{what} must be between 1 and {MAX_SLOTS}"),
            Self::BadSize(what) => write!(f, "{what} must be a positive number"),
            Self::BadName(what) => write!(
                f,
                "{what} must be unique, non-empty letters, digits, - _ or ."
            ),
            Self::NotStraight => write!(f, "the grid and pit boxes need a straighter start line"),
        }
    }
}

impl std::error::Error for SceneError {}

/// A material using `texture` (or none) with AC's usual lighting values.
fn material(name: &str, texture: Option<&str>, specular: f32) -> Material {
    let props = [
        ("ksAmbient", 0.6),
        ("ksDiffuse", 0.6),
        ("ksSpecular", specular),
        ("ksSpecularEXP", 10.0),
        ("ksEmissive", 0.0),
        ("ksAlphaRef", 0.0),
    ];
    Material {
        name: name.to_owned(),
        shader: SHADER.to_owned(),
        blend_mode: 0,
        alpha_tested: false,
        depth_mode: 0,
        properties: props
            .iter()
            .map(|&(n, v)| MaterialProperty::scalar(n, v))
            .collect(),
        samplers: texture
            .map(|t| Sampler {
                name: "txDiffuse".into(),
                slot: 0,
                texture: t.to_owned(),
            })
            .into_iter()
            .collect(),
    }
}

/// Whether `name` is non-empty and made only of letters, digits, `-`, `_` and `.`.
fn is_plain_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
}

/// Checks the sizes, counts and names in a spec and its textures, and that
/// the road is straight where the grid and pit boxes go.
fn validate(line: &Centreline, spec: &SceneSpec, assets: &SceneAssets) -> Result<(), SceneError> {
    // Names become file and node names, and samplers find textures by name.
    for (what, name) in [
        ("track name", spec.name.as_str()),
        ("road texture name", assets.road.name.as_str()),
        ("grass texture name", assets.grass.name.as_str()),
    ] {
        if !is_plain_name(name) {
            return Err(SceneError::BadName(what));
        }
    }
    if assets.road.name == assets.grass.name {
        return Err(SceneError::BadName("texture names"));
    }
    for (what, n) in [
        ("grid slots", spec.grid_slots),
        ("pit boxes", spec.pit_boxes),
    ] {
        if !(1..=MAX_SLOTS).contains(&n) {
            return Err(SceneError::BadSlots(what));
        }
    }
    for (what, v) in [
        ("grass width", spec.grass_width_m),
        ("texture length along the track", spec.uv_along_tile_m),
        ("grass tile size", spec.grass_tile_m),
    ] {
        if !(v.is_finite() && v > 0.0) {
            return Err(SceneError::BadSize(what));
        }
    }
    // The grid and pits are placed by distance, so that stretch must be straight.
    let layout = MarkerLayout {
        grid_slots: spec.grid_slots,
        pit_boxes: spec.pit_boxes,
    };
    let (behind, ahead) = marker_extent(layout);
    if line.max_heading_change(-behind, ahead) > STRAIGHT_TOLERANCE_RAD {
        return Err(SceneError::NotStraight);
    }
    Ok(())
}

/// Builds the ribbons for one surface and names each mesh `<sector><KEY><n>`.
fn named_ribbons(
    line: &Centreline,
    surface: Surface,
    range: &dyn Fn(&Frame) -> (f64, f64),
    spec: &SceneSpec,
    (material, across_tile_m): (i32, f64),
    counter: &mut usize,
) -> Result<Vec<Node>, SceneError> {
    let ribbon = RibbonSpec {
        lateral_range: range,
        uv_along_tile_m: spec.uv_along_tile_m,
        uv_across_tile_m: across_tile_m,
        material,
        max_vertices: MESH_VERTEX_LIMIT,
    };
    let meshes: Vec<Mesh> = ribbon_meshes(line, &ribbon).map_err(SceneError::Mesh)?;
    // Number each chunk: sector counts within the surface, the object number across all.
    Ok(meshes
        .into_iter()
        .enumerate()
        .map(|(i, mesh)| {
            *counter += 1;
            Node::mesh(&surface.mesh_name(i + 1, *counter), mesh)
        })
        .collect())
}

/// Builds the `.kn5` for a track: road and grass meshes named for AC's surface
/// lookup, and the grid, pit, hotlap and timing dummies.
///
/// # Errors
/// [`SceneError`] for a bad spec or a mesh that cannot be built.
pub fn build_scene(
    line: &Centreline,
    spec: &SceneSpec,
    assets: SceneAssets,
) -> Result<Kn5, SceneError> {
    validate(line, spec, &assets)?;
    // Materials: road, grass, then the plain one for marker cubes.
    let materials = vec![
        material("road", Some(&assets.road.name), 0.1),
        material("grass", Some(&assets.grass.name), 0.0),
        material(MARKER_MATERIAL, None, 0.0),
    ];
    // Road between the edges; a grass band beyond each edge.
    let road = |f: &Frame| (-f.half_width_right, f.half_width_left);
    let left = |f: &Frame| (f.half_width_left, f.half_width_left + spec.grass_width_m);
    let right = |f: &Frame| {
        (
            -f.half_width_right - spec.grass_width_m,
            -f.half_width_right,
        )
    };
    let mut count = 0;
    let mut root = Node::dummy(&format!("FBX: {}.fbx", spec.name), crate::kn5::IDENTITY);
    // The road texture spans the road once across; grass repeats every `grass_tile_m`.
    let road_look = (ROAD_MATERIAL_INDEX, line.mean_width());
    let grass_look = (GRASS_MATERIAL_INDEX, spec.grass_tile_m);
    for (surface, range, look) in [
        (
            Surface::Road,
            &road as &dyn Fn(&Frame) -> (f64, f64),
            road_look,
        ),
        (Surface::Grass, &left, grass_look),
        (Surface::Grass, &right, grass_look),
    ] {
        root.children
            .extend(named_ribbons(line, surface, range, spec, look, &mut count)?);
    }
    // Markers go in the same list, after the ground.
    let layout = MarkerLayout {
        grid_slots: spec.grid_slots,
        pit_boxes: spec.pit_boxes,
    };
    root.children
        .extend(place_markers(line, layout, MARKER_MATERIAL_INDEX));
    Ok(Kn5 {
        textures: vec![assets.road, assets.grass],
        materials,
        root,
        ..Kn5::default()
    })
}

#[cfg(test)]
mod tests;
