//! Drivable off-track areas and the land in the scene (ground model, G 3/5 and L 2/4):
//! a solved ground mesh cut into chunks about 100 m square per surface, each under the vertex
//! limit, named for AC's surface lookup.
//!
//! Chunks share the positions of the vertices along their cuts, so the ground stays
//! watertight, and normals come from the whole mesh, so there is no shading line
//! between chunks.

use std::collections::{BTreeMap, HashMap};

use super::kerb::outer_edges;
use super::material::material_of;
use super::{SceneSpec, Surface};
use crate::ground::{Clearance, GroundMesh, SurfaceKind};
use crate::kn5::{Mesh, Node, Vertex};
use crate::layout::to_world;
use crate::math::{UP, Vec3};
use crate::mesh::PlanFrame;
use crate::mesh::ground_mesh as make_ground_mesh;
use crate::track::Frame;

/// Side of the square chunks the areas are cut into, metres (about a road sector).
pub const AREA_CHUNK_M: f64 = 100.0;
/// Metres per texture repeat on an area other than grass; grass is laid out under
/// the land's macro square instead (T-165).
pub const AREA_TILE_M: f64 = 10.0;

/// The areas, ready for the scene.
#[derive(Debug, Clone, PartialEq)]
pub struct GroundScene {
    /// The solved ground under every area, in the plan view.
    pub mesh: GroundMesh,
    /// How far the areas reach beyond each kerb's outer edge (the road edge where there
    /// is no kerb), measured from the export's start line, so the grass bands can give
    /// way to them.
    pub clearance: Clearance,
}

/// Narrowest a grass band gets where an area reaches past it, metres, so the band
/// stays a valid ribbon until land terrain replaces the bands (L 2/4).
pub const MIN_GRASS_BAND_M: f64 = 0.01;

impl SceneSpec {
    /// Metres the areas cover beyond the left (`left == true`) or right road edge at
    /// lap distance `s`, held so the grass band there keeps [`MIN_GRASS_BAND_M`].
    pub(super) fn grass_start(&self, left: bool, s: f64) -> f64 {
        let covered = self
            .ground
            .as_ref()
            .map_or(0.0, |g| g.clearance.at(left, s));
        covered.min(self.grass_width_m - MIN_GRASS_BAND_M).max(0.0)
    }

    /// The lateral range of the grass band on the left (`left == true`) or right of
    /// `frame`: from where the kerbs and the areas beside it end to the band's full
    /// width, both measured from the kerbs' outer edge.
    pub(super) fn grass_range(&self, left: bool, frame: &Frame) -> (f64, f64) {
        let start = self.grass_start(left, frame.distance);
        let (right_edge, left_edge) = outer_edges(&self.kerbs, frame);
        if left {
            (left_edge + start, left_edge + self.grass_width_m)
        } else {
            (right_edge - self.grass_width_m, right_edge - start)
        }
    }
}

/// The export surface for an area's kind.
#[must_use]
pub fn area_surface(kind: SurfaceKind) -> Surface {
    match kind {
        SurfaceKind::Asphalt => Surface::Runoff,
        SurfaceKind::Gravel => Surface::Gravel,
        SurfaceKind::Grass => Surface::Grass,
        SurfaceKind::Sand => Surface::Sand,
    }
}

/// The world position of each vertex of `mesh`.
fn positions(mesh: &GroundMesh) -> Vec<Vec3> {
    mesh.vertices
        .iter()
        .map(|v| to_world(v.x, v.y) + UP * v.height_m)
        .collect()
}

/// Each vertex's unit normal: the area-weighted sum of its triangles' normals.
fn normals(mesh: &GroundMesh, world: &[Vec3]) -> Vec<Vec3> {
    let mut sums = vec![Vec3::default(); world.len()];
    for tri in &mesh.triangles {
        // The cross product's length is twice the triangle's area, so big ones count more.
        let [a, b, c] = tri.map(|i| world[i]);
        let face = (b - a).cross(c - a);
        for &i in tri {
            sums[i] = sums[i] + face;
        }
    }
    sums.into_iter().map(Vec3::normalized).collect()
}

/// The kn5 vertex for a world position and normal.
fn vertex(position: Vec3, normal: Vec3) -> Vertex {
    // The tangent is east, made square to the normal.
    let east = Vec3::new(1.0, 0.0, 0.0);
    let tangent = (east - normal * east.dot(normal)).normalized();
    Vertex {
        position: position.to_f32(),
        normal: normal.to_f32(),
        uv: [
            (position.x / AREA_TILE_M) as f32,
            (position.z / AREA_TILE_M) as f32,
        ],
        tangent: tangent.to_f32(),
    }
}

/// The triangles of `mesh` grouped by surface, then by the chunk their centre lies in.
fn groups(mesh: &GroundMesh) -> BTreeMap<(Surface, i64, i64), Vec<usize>> {
    let mut out: BTreeMap<(Surface, i64, i64), Vec<usize>> = BTreeMap::new();
    for (t, tri) in mesh.triangles.iter().enumerate() {
        let (mut x, mut y) = (0.0, 0.0);
        for &i in tri {
            x += mesh.vertices[i].x / 3.0;
            y += mesh.vertices[i].y / 3.0;
        }
        let key = (
            area_surface(mesh.surfaces[t]),
            (x / AREA_CHUNK_M).floor() as i64,
            (y / AREA_CHUNK_M).floor() as i64,
        );
        out.entry(key).or_default().push(t);
    }
    out
}

/// Whether grass land and grass areas cast shadows. AC's shadow map only holds meshes
/// flagged to cast, so a hill that does not cast lets the sun shine through it onto
/// whatever stands behind it. Asphalt areas stay off: flat, they only risk shadow acne.
pub(crate) const LAND_CASTS_SHADOWS: bool = true;

/// Meshes for the triangles `list` of `mesh`, each holding at most `limit` vertices.
fn chunk_meshes(
    mesh: &GroundMesh,
    list: &[usize],
    (world, normal): (&[Vec3], &[Vec3]),
    limit: usize,
    material: i32,
) -> Vec<Mesh> {
    let mut out = Vec::new();
    let (mut vertices, mut indices, mut local) = (Vec::new(), Vec::new(), HashMap::new());
    for &t in list {
        // Start a new mesh when this triangle's new vertices would pass the limit.
        let fresh = mesh.triangles[t]
            .iter()
            .filter(|i| !local.contains_key(*i))
            .count();
        if vertices.len() + fresh > limit {
            out.push(make_ground_mesh(
                std::mem::take(&mut vertices),
                std::mem::take(&mut indices),
                material,
            ));
            local.clear();
        }
        for &i in &mesh.triangles[t] {
            let index = *local.entry(i).or_insert_with(|| {
                vertices.push(vertex(world[i], normal[i]));
                vertices.len() - 1
            });
            indices.push(index as u16);
        }
    }
    if !indices.is_empty() {
        out.push(make_ground_mesh(vertices, indices, material));
    }
    out
}

/// The mesh nodes for a solved ground mesh (the areas, or the land), numbered on from
/// `counter` (the ground meshes' running number) with sectors counted per surface in
/// `sectors`, which the areas and the land share. `material` gives each surface's
/// material index; `limit` is the vertex limit per mesh. Grass meshes take their UVs
/// from `plan`. The mesh's grass triangles are exported as `grass_as`.
pub(super) fn mesh_nodes(
    mesh: &GroundMesh,
    material: &dyn Fn(Surface) -> i32,
    plan: &PlanFrame,
    limit: usize,
    counter: &mut usize,
    sectors: &mut HashMap<Surface, usize>,
    grass_as: Surface,
) -> Vec<Node> {
    let world = positions(mesh);
    let normal = normals(mesh, &world);
    let mut nodes = Vec::new();
    for ((kind_surface, _, _), list) in groups(mesh) {
        // The land's grass may be paved (tarmac land), which only changes its name and grip.
        let surface = if kind_surface == Surface::Grass {
            grass_as
        } else {
            kind_surface
        };
        for mut chunk in chunk_meshes(mesh, &list, (&world, &normal), limit, material(surface)) {
            if kind_surface == Surface::Grass {
                plan.apply(&mut chunk);
                // Land and grass areas shade what lies behind them (hills block the sun).
                chunk.cast_shadows = LAND_CASTS_SHADOWS;
            }
            // Sectors count within each surface; the number runs across every ground mesh.
            let n = sectors.entry(surface).or_default();
            *n += 1;
            *counter += 1;
            nodes.push(Node::mesh(&surface.mesh_name(*n, *counter), chunk));
        }
    }
    nodes
}

/// The mesh nodes of `spec`'s areas, then its land, sharing one sector count per
/// surface and numbered on from `counter`; each mesh has at most `limit` vertices,
/// and grass is laid out under `plan`.
pub(super) fn area_and_land_nodes(
    spec: &SceneSpec,
    plan: &PlanFrame,
    limit: usize,
    counter: &mut usize,
) -> Vec<Node> {
    let mut sectors = HashMap::new();
    // The areas' grass stays grass; only the land follows the ground material.
    let meshes = [
        (spec.ground.as_ref().map(|g| &g.mesh), Surface::Grass),
        (spec.land.as_ref(), spec.land_surface),
    ];
    let mut nodes = Vec::new();
    for (mesh, grass_as) in meshes {
        if let Some(mesh) = mesh {
            nodes.extend(mesh_nodes(
                mesh,
                &material_of,
                plan,
                limit,
                counter,
                &mut sectors,
                grass_as,
            ));
        }
    }
    nodes
}

/// The solved ground as meshes for a live preview (ground model G 5/5): per surface
/// kind, in [`SurfaceKind::ALL`] order, each mesh under `limit` vertices, with the
/// export's positions and normals. Texture coordinates repeat every [`AREA_TILE_M`];
/// the caller lays grass out under the land's square (`PlanFrame::apply`), as the
/// export does, because that square follows the road rather than the areas.
/// Material indexes are 0; the preview colours each mesh by its kind.
#[must_use]
pub fn preview_meshes(mesh: &GroundMesh, limit: usize) -> Vec<(SurfaceKind, Mesh)> {
    let world = positions(mesh);
    let normal = normals(mesh, &world);
    let mut out = Vec::new();
    for kind in SurfaceKind::ALL {
        let list: Vec<usize> = (0..mesh.triangles.len())
            .filter(|&t| mesh.surfaces[t] == kind)
            .collect();
        for part in chunk_meshes(mesh, &list, (&world, &normal), limit, 0) {
            out.push((kind, part));
        }
    }
    out
}

#[cfg(test)]
mod tests;
