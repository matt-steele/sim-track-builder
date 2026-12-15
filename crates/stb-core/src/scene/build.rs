//! Builds the whole `.kn5` for a track from its centreline.

use std::fmt;

use super::Surface;
use super::markers::{MAX_SLOTS, MarkerLayout, place_markers};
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
}

impl fmt::Display for SceneError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        match self {
            Self::Mesh(e) => write!(f, "{e}"),
            Self::BadSlots(what) => write!(f, "{what} must be between 1 and {MAX_SLOTS}"),
            Self::BadSize(what) => write!(f, "{what} must be a positive number"),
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

/// Checks the sizes and counts in a spec.
fn validate(spec: &SceneSpec) -> Result<(), SceneError> {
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
    Ok(())
}

/// Builds the ribbons for one surface and names each mesh `<sector><KEY><n>`.
fn named_ribbons(
    line: &Centreline,
    surface: Surface,
    range: &dyn Fn(&Frame) -> (f64, f64),
    spec: &SceneSpec,
    material: i32,
    counter: &mut usize,
) -> Result<Vec<Node>, SceneError> {
    let ribbon = RibbonSpec {
        lateral_range: range,
        uv_along_tile_m: spec.uv_along_tile_m,
        uv_across_tile_m: spec.grass_tile_m,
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
    validate(spec)?;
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
    for (surface, range, mat) in [
        (Surface::Road, &road as &dyn Fn(&Frame) -> (f64, f64), 0),
        (Surface::Grass, &left, 1),
        (Surface::Grass, &right, 1),
    ] {
        root.children
            .extend(named_ribbons(line, surface, range, spec, mat, &mut count)?);
    }
    // Markers go in the same list, after the ground.
    let layout = MarkerLayout {
        grid_slots: spec.grid_slots,
        pit_boxes: spec.pit_boxes,
    };
    root.children.extend(place_markers(line, layout, 2));
    Ok(Kn5 {
        textures: vec![assets.road, assets.grass],
        materials,
        root,
        ..Kn5::default()
    })
}

#[cfg(test)]
mod tests;
