//! Assembling a track's `.kn5`: ground meshes, materials, and the dummies AC
//! reads for the grid, pits, hotlap start and timing gates.

mod area;
mod boundary;
mod build;
mod checkpoints;
mod custom;
mod edge_line;
mod error;
mod fit;
mod kerb;
mod layout;
mod markers;
mod material;
mod open_ends;
mod paint;
mod pit;
mod placed;
mod spawn;
mod straight;
mod structure;
mod surface;
mod timing;
mod trees;
mod validate;
mod wall;

pub use area::{
    AREA_CHUNK_M, AREA_TILE_M, GroundScene, MIN_GRASS_BAND_M, area_surface, preview_meshes,
};
pub use boundary::{
    BOUNDARY_HEIGHT_M, BOUNDARY_INSET_M, BOUNDARY_KIND, BOUNDARY_SIDES, BOUNDARY_WALL_STEP_M,
    PlanBox, boundary_walls, boundary_walls_in,
};
pub use build::{
    DEFAULT_GRID_SLOTS, DEFAULT_PIT_BOXES, GRID_MAX_BEND_DEG, KINK_MAX_DEG, LANE_ROAD_BOXES,
    MAX_ROAD_COLUMN_M, ROAD_STRIPS, SceneSpec, build_scene, road_strips,
};
pub use checkpoints::{CHECKPOINT_SHARES, time_attack_checkpoints};
pub use edge_line::{EDGE_LINE_WIDTH_M, edge_line_quads, edge_line_quads_along};
pub use error::SceneError;
pub use fit::{
    MIN_GRASS_M, fit_grass_width, fit_markers, fit_markers_at, start_on_straight,
    start_sample_distance, starting_at, straightest_start,
};
pub use kerb::{KERB_STRIPE_TILE_M, KERB_STRIPS, kerb_meshes, kerb_nodes, outer_edges};
pub use layout::{
    GRASS_NORMAL_TILE_M, LAND_FRAME_M, ROAD_ATLAS_M, ROAD_NORMAL_TILE_M, TextureLayout,
    grass_normal_mult, land_plan, road_normal_mult,
};
pub use markers::{
    MAX_SLOTS, MarkerLayout, grid_pits, is_marker, marker_extent, marker_mesh, place_markers,
    place_markers_with_pits,
};
pub use material::{
    AREA_GRAIN_TILE_M, AreaTextures, DetailTiles, FresnelLook, GRASS_FRESNEL, LayerNames,
    LayerTextures, MULTILAYER_SHADER, NM_DETAIL_SHADER, ROAD_FRESNEL, SceneAssets,
    surface_material,
};
pub use open_ends::{
    AB_FINISH, AB_PIT_AHEAD_M, AB_START, MIN_FINISH_RUNOUT_M, RoadEnds, START_MARGIN_M, ab_gates,
    ab_pit_path, open_ends,
};
pub use paint::{
    PAINT_MESH_PREFIX, PAINT_TEXTURE_SIDE, paint_image, paint_material, paint_meshes,
    paint_texture_name,
};
pub use pit::PitScene;
pub use spawn::{SPAWN_CLEARANCE_M, ground_probe, is_spawn_marker, stand_spawns};
pub use straight::{SMALLEST_MARKERS, StraightFit, fit_on_straight};
pub use surface::Surface;
pub use timing::{GATE_MARGIN_M, timing_gates};
pub use trees::{
    TREE_ATLAS_SIDE, TREE_MESH_PREFIX, TREE_SHADER, TREE_TEXTURE, tree_atlas_dds, tree_atlas_image,
    tree_material,
};
pub use wall::{
    DETAIL_KEY, WALL_KEY, WALL_TEXTURE_SIDE, WallBuild, is_cut_out, wall_image, wall_material,
    wall_texture_name,
};
