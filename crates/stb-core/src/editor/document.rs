//! The document being edited: the layout, a stable id per element, what each
//! element remembers of its other kinds, and the file it came from. Every edit
//! checks its arguments before changing anything, so a failed edit changes nothing.

use std::collections::BTreeMap;

use serde_json::{Map, Value};

use super::document_ids::usable_ids;
pub use super::edit_error::EditError;
use super::element::{DEFAULT_WIDTH_M, ElementKind, kind_of, new_element};
use super::elevation::ElevationPoint;
use super::line_edits::LineEdits;
use super::photo::BackgroundPhoto;
use super::profile::{ProfileShape, ProfileSlice};
use crate::details::TrackDetails;
use crate::grid::GridDesign;
use crate::ground::{ImportedGround, LandBlend, Relief, RunoffArea, TerrainCurve, TerrainPoint};
use crate::kerb::Kerb;
use crate::layout::{
    ElementSpec, MAX_ELEMENTS, Pose, Station, TrackSpec, exit_width_m, start_before,
    start_for_rotation,
};
use crate::pit::PitLaneSpec;
use crate::scenery::custom::{CustomAsset, DecorImage};
use crate::scenery::{Structure, TreeBand};
use crate::sky::SkySettings;
use crate::terrain::SeamShape;
use crate::texture::GroundLook;
use crate::timing::SectorLine;
use crate::trim::EdgeTrim;
use crate::wall::{FreeWall, Wall};

/// Fewest elements a layout may have (TRK-1); the web app refuses files with fewer.
pub const MIN_ELEMENTS: usize = 2;
/// Prefix of generated element ids, as in the web app (`e1`, `e2`, ...).
pub(super) const ID_PREFIX: &str = "e";

/// What a file holds besides the layout, kept so saving does not lose it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FileMeta {
    /// The file's display name.
    pub name: String,
    /// Optional description.
    pub description: Option<String>,
    /// When the file was first created (ISO 8601), if known.
    pub created_at: Option<String>,
    /// Save fields this app does not edit (such as the background photo), kept as read.
    pub scenario_extras: Map<String, Value>,
    /// Embedded images the extras refer to, kept as read.
    pub assets: Option<Value>,
}

/// The layout being edited.
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    /// The layout itself.
    pub(super) track: TrackSpec,
    /// One unique id per element, in the same order.
    pub(super) ids: Vec<String>,
    /// Number used for the next generated id.
    pub(super) next_id: u64,
    /// Per element id, the last settings of each kind it has been (TRK-1).
    pub(super) kind_memory: BTreeMap<String, BTreeMap<ElementKind, ElementSpec>>,
    /// The file it came from.
    pub(super) meta: FileMeta,
    /// The racing line edits (LINE-3).
    pub(super) line: LineEdits,
    /// Id of the straight chosen as the start/finish, if any (T-073); see `editor::start`.
    pub(super) start: Option<String>,
    /// Where the user put the start line on that straight, metres from its start;
    /// `None` puts it where the most grid slots fit.
    pub(super) start_line_m: Option<f64>,
    /// The pit lane, if the track has one (T-039); see `editor::pit_lane`.
    pub(super) pit: Option<PitLaneSpec>,
    /// Elevation points (T-018); see `editor::elevation`.
    pub(super) elevation: Vec<ElevationPoint>,
    /// Profile slices; see `editor::profile`.
    pub(super) slices: Vec<ProfileSlice>,
    /// The cross-section used everywhere when there are no slices.
    pub(super) default_profile: ProfileShape,
    /// Drivable off-track areas (ground model); see `editor::runoff`.
    pub(super) runoff: Vec<RunoffArea>,
    /// Land terrain points (ground model); see `editor::terrain`.
    pub(super) terrain: Vec<TerrainPoint>,
    /// Terrain curves (ridges and valleys drawn on the ground); see `editor::terrain_curves`.
    pub(super) terrain_curves: Vec<TerrainCurve>,
    /// How the land falls away from the road (T-164); see `editor::land_blend`.
    pub(super) land_blend: LandBlend,
    /// The hold and falloff of the land beside the road once it was fitted to the terrain,
    /// or None for the plain falloff (T-228); see `editor::land_shape`.
    pub(super) land_shape: Option<SeamShape>,
    /// Generated rolling relief, or None (T-042); see `editor::terrain_relief`.
    pub(super) relief: Option<Relief>,
    /// Real ground imported from an elevation file, or None (T-058); see
    /// `editor::terrain_import`.
    pub(super) imported: Option<ImportedGround>,
    /// Kerbs (T-020); see `editor::kerbs`.
    pub(super) kerbs: Vec<Kerb>,
    /// The background photo traced over (T-015); see `editor::photo`.
    pub(super) photo: Option<BackgroundPhoto>,
    /// Walls, barriers and fences (T-022); see `editor::wall`.
    pub(super) walls: Vec<Wall>,
    /// Walls drawn by map points (T-278); see `editor::free_wall`.
    pub(super) free_walls: Vec<FreeWall>,
    /// Edge trim points on the road's two edges; see `editor::trim`.
    pub(super) edge_trims: Vec<EdgeTrim>,
    /// Tree bands (T-043); see `editor::trees`.
    pub(super) trees: Vec<TreeBand>,
    /// Simple placed structures (T-047); see `editor::structures`.
    pub(super) structures: Vec<Structure>,
    /// The meshes custom items draw (T-276); see `editor::custom_assets`.
    pub(super) assets: Vec<CustomAsset>,
    /// The pictures hoardings and banners show (T-277); see `editor::decor_images`.
    pub(super) images: Vec<DecorImage>,
    /// The grid and pit box design (T-023); see `editor::grid`.
    pub(super) grid: GridDesign,
    /// The track's picker details (B-09); see `editor::details`.
    pub(super) details: TrackDetails,
    /// Sector lines (T-024); `None` for automatic timing. See `editor::sectors`.
    pub(super) sectors: Option<Vec<SectorLine>>,
    /// A timing line apart from the start line (T-140); see `editor::timing_line`.
    pub(super) timing_line: Option<Station>,
    /// The sky and light settings (T-SKY); see `editor::sky`.
    pub(super) sky: SkySettings,
    /// The ground material of the land (T-216) and the colour picked for it, if any; see
    /// `editor::ground_material`.
    pub(super) ground: GroundLook,
    /// Whether the white edge line is painted along the road's edges (T-231); see
    /// `editor::edge_lines`.
    pub(super) edge_lines: bool,
    /// The bridge built where the road passes over itself (T-220); see
    /// `editor::road_bridge`.
    pub(super) road_bridge: crate::pit::Bridge,
    /// The tunnel built where the road passes under itself (T-192); see
    /// `editor::road_tunnel`.
    pub(super) road_tunnel: crate::pit::Tunnel,
    /// Corner names by element id (T-041); see `editor::corner_names`.
    pub(super) corner_names: BTreeMap<String, String>,
    /// The elements the last auto-close made, as they were made (B-03); see `editor::generated`.
    pub(super) generated: Vec<(String, ElementSpec)>,
    /// Whether the track runs from A to B rather than round a lap (T-071); see
    /// `editor::point_to_point`.
    pub(super) point_to_point: bool,
}

impl Default for Document {
    /// The web app's starting layout: a straight, a corner and another straight.
    fn default() -> Self {
        let kinds = [
            ElementKind::Straight,
            ElementKind::Corner,
            ElementKind::Straight,
        ];
        let elements = kinds.map(|k| new_element(k, DEFAULT_WIDTH_M)).to_vec();
        Self::from_track(
            TrackSpec {
                elements,
                ..TrackSpec::default()
            },
            Vec::new(),
            FileMeta::default(),
        )
    }
}

impl Document {
    /// A document for `track`. `ids` are used when there is one unique, non-empty id per element; otherwise new ids are made.
    #[must_use]
    pub fn from_track(track: TrackSpec, ids: Vec<String>, meta: FileMeta) -> Self {
        let ids = usable_ids(ids, track.elements.len());
        // The next id is past every numbered id already used.
        let next_id = ids
            .iter()
            .filter_map(|id| id.strip_prefix(ID_PREFIX)?.parse::<u64>().ok())
            .max()
            .unwrap_or(0)
            + 1;
        Self {
            track,
            ids,
            next_id,
            kind_memory: BTreeMap::new(),
            meta,
            line: LineEdits::default(),
            start: None,
            start_line_m: None,
            pit: None,
            elevation: Vec::new(),
            slices: Vec::new(),
            default_profile: ProfileShape::default(),
            runoff: Vec::new(),
            terrain: Vec::new(),
            terrain_curves: Vec::new(),
            land_blend: LandBlend::default(),
            land_shape: None,
            relief: None,
            imported: None,
            kerbs: Vec::new(),
            photo: None,
            walls: Vec::new(),
            free_walls: Vec::new(),
            edge_trims: Vec::new(),
            trees: Vec::new(),
            structures: Vec::new(),
            assets: Vec::new(),
            images: Vec::new(),
            grid: GridDesign::default(),
            details: TrackDetails::default(),
            sectors: None,
            timing_line: None,
            sky: SkySettings::default(),
            ground: GroundLook::default(),
            edge_lines: super::edge_lines::EDGE_LINES_DEFAULT,
            road_bridge: crate::pit::Bridge::default(),
            road_tunnel: crate::pit::Tunnel::default(),
            corner_names: BTreeMap::new(),
            generated: Vec::new(),
            point_to_point: false,
        }
    }

    /// The layout.
    #[must_use]
    pub fn track(&self) -> &TrackSpec {
        &self.track
    }

    /// The element ids, in driving order.
    #[must_use]
    pub fn ids(&self) -> &[String] {
        &self.ids
    }

    /// The file details.
    #[must_use]
    pub fn meta(&self) -> &FileMeta {
        &self.meta
    }

    /// The element at `index`.
    ///
    /// # Errors
    /// [`EditError::NoSuchElement`] past the end.
    pub fn element(&self, index: usize) -> Result<&ElementSpec, EditError> {
        self.track
            .elements
            .get(index)
            .ok_or(EditError::NoSuchElement(index))
    }

    /// A fresh unique id.
    fn take_id(&mut self) -> String {
        let id = format!("{ID_PREFIX}{}", self.next_id);
        self.next_id += 1;
        id
    }

    /// Places `element` at `index` with a fresh id; returns that index.
    pub(super) fn put(&mut self, index: usize, element: ElementSpec) -> Result<usize, EditError> {
        if self.track.elements.len() >= MAX_ELEMENTS {
            return Err(EditError::TooManyElements);
        }
        let id = self.take_id();
        self.track.elements.insert(index, element);
        self.ids.insert(index, id);
        Ok(index)
    }

    /// Adds an element of `kind` at the open end, starting at the last element's exit width (TRK-8). Returns its index.
    ///
    /// # Errors
    /// [`EditError::TooManyElements`] at the limit.
    pub fn append(&mut self, kind: ElementKind) -> Result<usize, EditError> {
        let width = self
            .track
            .elements
            .last()
            .map_or(DEFAULT_WIDTH_M, exit_width_m);
        self.put(self.track.elements.len(), new_element(kind, width))
    }

    /// Adds an element in front of the first, moving the start back so nothing else moves (PREF-6). Returns 0.
    ///
    /// # Errors
    /// [`EditError::TooManyElements`] at the limit.
    pub fn prepend(&mut self, kind: ElementKind) -> Result<usize, EditError> {
        let width = self
            .track
            .elements
            .first()
            .map_or(DEFAULT_WIDTH_M, ElementSpec::width_m);
        let element = new_element(kind, width);
        let start = start_before(&element, self.track.start.unwrap_or_default());
        let index = self.put(0, element)?;
        self.track.start = Some(start);
        Ok(index)
    }

    /// Inserts an element at the seam before `index` (1 to len - 1), at the exit width of the one before. Returns `index`.
    ///
    /// # Errors
    /// [`EditError::NoSuchElement`] when `index` is not a seam, or [`EditError::TooManyElements`].
    pub fn insert(&mut self, kind: ElementKind, index: usize) -> Result<usize, EditError> {
        if index == 0 || index >= self.track.elements.len() {
            return Err(EditError::NoSuchElement(index));
        }
        let width = exit_width_m(&self.track.elements[index - 1]);
        self.put(index, new_element(kind, width))
    }

    /// Removes the element at `index` and forgets its kind memory.
    ///
    /// # Errors
    /// [`EditError::NoSuchElement`], or [`EditError::TooFewElements`] at the minimum.
    pub fn remove(&mut self, index: usize) -> Result<(), EditError> {
        self.element(index)?;
        if self.track.elements.len() <= MIN_ELEMENTS {
            return Err(EditError::TooFewElements);
        }
        // A pit lane place on this element moves to a neighbour first.
        self.rehome_pit_points(index);
        // Everything anchored to it goes with it.
        self.drop_places_on(index);
        self.track.elements.remove(index);
        let id = self.ids.remove(index);
        self.kind_memory.remove(&id);
        Ok(())
    }

    /// Changes an element's kind in place, keeping its id and width. Its last settings
    /// as the new kind come back if it had any (TRK-1).
    ///
    /// # Errors
    /// [`EditError::NoSuchElement`].
    pub fn change_kind(&mut self, index: usize, kind: ElementKind) -> Result<(), EditError> {
        let current = self.element(index)?.clone();
        if kind_of(&current) == kind {
            return Ok(());
        }
        let width = current.width_m();
        let memory = self.kind_memory.entry(self.ids[index].clone()).or_default();
        memory.insert(kind_of(&current), current);
        let mut next = memory
            .get(&kind)
            .cloned()
            .unwrap_or_else(|| new_element(kind, width));
        super::patch::set_width(&mut next, width);
        self.track.elements[index] = next;
        Ok(())
    }

    /// Closes the layout into a circuit, or opens it (TRK-12). A circuit is not a
    /// point-to-point track, so closing also turns point-to-point off (T-071).
    pub fn set_closed(&mut self, closed: bool) {
        self.track.closed = closed;
        self.point_to_point &= !closed;
    }

    /// Turns the layout to `rotation_rad` about world point `pivot`, which stays put (TRK-18).
    pub fn rotate_to(&mut self, rotation_rad: f64, pivot: (f64, f64)) {
        let from = self.track.rotation_rad.unwrap_or(0.0);
        let start: Pose = self.track.start.unwrap_or_default();
        self.track.start = Some(start_for_rotation(start, from, rotation_rad, pivot));
        self.track.rotation_rad = Some(rotation_rad);
    }
}

#[cfg(test)]
mod tests;
