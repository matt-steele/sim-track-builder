"""The terrain in the build: from the package's physics ground to a mesh with its paint.

The editor's ground is every physics mesh but the walls; its outer edge is where the
terrain starts (`stb_plus.terrain`). The editor's ground material and its UV frame
come from the first GRASS mesh drawn with a multilayer shader; that material is
restyled with the region's ground layers too, so the ground looks the same on both
sides of the seam. Vertex normals on the seam are the physics ground's own, so
lighting carries on across it too.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass, field, replace
from pathlib import Path
from typing import Any

import numpy as np

from stb_plus.build.axes import to_blender
from stb_plus.build.kn5_road import vertex_normals
from stb_plus.build.physics import PhysicsMesh, physics_meshes
from stb_plus.build.plan import BuildPlan, MeshData
from stb_plus.build.road_look import LICENCE_FOLDER
from stb_plus.core import TrackPackage
from stb_plus.ingest import TerrainArtefact, read_artefact
from stb_plus.terrain import (
    PAINT_PX,
    EditorGround,
    Piece,
    SceneTerrain,
    TerrainBuild,
    TerrainLook,
    TerrainOptions,
    TerrainPaint,
    TerrainSources,
    build_horizon,
    build_terrain,
    far_field,
    fit_frame,
    heightmap_field,
    paint_horizon,
    paint_terrain,
    scene_sources,
    terrain_look,
    terrain_shape,
)

TERRAIN_NAME = "terrain"
"""Object name of the terrain in the `.blend`."""
HORIZON_NAME = "horizon"
"""Object name of the horizon band in the `.blend`."""
GROUND_EXCLUDED = ("WALL",)
"""Physics surfaces that are not ground (they stand up from it)."""
EDITOR_GROUND_SURFACE = "GRASS"
"""Surface whose material is the editor's ground material."""
MULTILAYER_PREFIX = "ksMultilayer"
"""Shader family the terrain material copies."""
WELD_DECIMALS = 3
"""Positions rounded to millimetres to find the physics normal at a seam vertex."""
NORMAL_COLUMNS = slice(3, 6)
"""Columns of a kn5 vertex holding its normal."""


@dataclass(frozen=True)
class TerrainPart:
    """The terrain of a build: its mesh, how it is drawn, and its seam normals.

    Attributes:
        build: the mesh, in the kn5 frame.
        paint: UVs, mask, material and textures.
        seam_normals: (border_count, 3) the normal at each seam vertex: the physics
            ground's for the terrain, the terrain's own for the horizon.
        horizon: the band from the terrain's edge to the skyline, built the same way;
            None for the horizon itself.
        region: the region whose ground pack painted it (None: the default region's).
        paint_px: side of its masks, macros and relief, texels.
        relief_px: side of its baked relief (normal) map, texels: the preset's cap,
            never past `paint_px`.

    """

    build: TerrainBuild
    paint: TerrainPaint
    seam_normals: np.ndarray = field(repr=False)
    horizon: TerrainPart | None = None
    region: str | None = None
    paint_px: int = PAINT_PX
    relief_px: int = PAINT_PX


NO_PAINT: Any = None
"""Stands in for the paint of a part that `painted_part` is about to paint."""


def ground_meshes(meshes: list[PhysicsMesh]) -> list[PhysicsMesh]:
    """The physics meshes that make up the editor's ground (all but walls)."""
    return [m for m in meshes if m.node.mesh is not None and m.surface not in GROUND_EXCLUDED]


def ground_piece(mesh: PhysicsMesh) -> Piece:
    """A ground mesh as the terrain core reads it: kn5 positions and (m, 3) triangles."""
    assert mesh.node.mesh is not None  # why: ground_meshes keeps mesh nodes only
    return mesh.world_positions(), mesh.node.mesh.indices.reshape(-1, 3).astype(np.int64)


def editor_ground(package: TrackPackage, ground: list[PhysicsMesh]) -> EditorGround | None:
    """The editor's ground material and UV frame, or None when the ground has neither."""
    kn5s = {model.file: model.kn5 for model in package.models}
    for mesh in ground:
        assert mesh.node.mesh is not None  # why: ground_meshes keeps mesh nodes only
        material = kn5s[mesh.model].materials[mesh.node.mesh.material_id]
        if mesh.surface != EDITOR_GROUND_SURFACE or not material.shader.startswith(
            MULTILAYER_PREFIX
        ):
            continue
        frame = fit_frame(mesh.world_positions(), mesh.node.mesh.vertices[:, 6:8])
        if frame is not None:
            return EditorGround(material, frame, mesh.model)
    return None


def seam_normals(ground: list[PhysicsMesh], border: np.ndarray) -> np.ndarray:
    """The physics ground's normal at each border point: the mean over the meshes there.

    A border point no ground vertex matches (to the millimetre) gets straight up.
    """
    keys = [tuple(p) for p in np.round(border, WELD_DECIMALS)]
    sums = {key: np.zeros(3) for key in keys}
    for mesh in ground:
        assert mesh.node.mesh is not None  # why: ground_meshes keeps mesh nodes only
        normals = mesh.node.mesh.vertices[:, NORMAL_COLUMNS].astype(np.float64)
        normals = normals @ mesh.world[:3, :3]
        points = np.round(mesh.world_positions(), WELD_DECIMALS)
        for point, normal in zip(map(tuple, points), normals, strict=True):
            if point in sums:
                sums[point] += normal
    found = np.array([sums[key] for key in keys])
    length = np.linalg.norm(found, axis=1, keepdims=True)
    up = np.tile([0.0, 1.0, 0.0], (len(keys), 1))
    return np.asarray(np.where(length > 0.0, found / np.where(length > 0.0, length, 1.0), up))


def prepare_terrain(
    package: TrackPackage,
    sources: TerrainSources,
    options: TerrainOptions | None = None,
    region: str | None = None,
) -> TerrainPart:
    """The terrain round `package`'s physics ground, from `sources`, painted for `region`.

    `region` names the ground pack (`tier2_terrain_<region>`); None, or a region
    with no pack, takes the default region's. Raises BorderError when the ground has
    no closed outer boundary.
    """
    # Step 1: the ground, as the terrain core reads it.
    ground = ground_meshes(physics_meshes(package))
    pieces: list[Piece] = [ground_piece(m) for m in ground]
    # Step 2: the mesh, then the paint of it and of the editor's ground.
    terrain = build_terrain(pieces, sources, options)
    border = terrain.positions[: terrain.border_count]
    chosen = options or TerrainOptions()
    relief_px = min(chosen.relief_px, chosen.paint_px)
    normals = seam_normals(ground, border)
    part = TerrainPart(terrain, NO_PAINT, normals, paint_px=chosen.paint_px, relief_px=relief_px)
    return painted_part(package, part, sources, region)


def painted_part(
    package: TrackPackage, part: TerrainPart, sources: TerrainSources, region: str | None
) -> TerrainPart:
    """`part` (re)painted with `region`'s ground pack, the editor's ground and horizon too.

    The terrain's mesh and seam normals are kept; only how it is drawn changes, so a
    build can repaint once the region is settled (`with_terrain_scatter`).
    """
    ground = ground_meshes(physics_meshes(package))
    look = replace(terrain_look(region, editor_ground(package, ground)), verges=sources.verges)
    pieces = [ground_piece(m) for m in ground]
    paint = paint_terrain(part.build, look, pieces, part.paint_px)
    painted = replace(part, paint=replace(paint, relief_px=part.relief_px), region=region)
    return replace(painted, horizon=horizon_part(painted, sources, look))


def horizon_part(terrain: TerrainPart, sources: TerrainSources, look: TerrainLook) -> TerrainPart:
    """The horizon band round `terrain`, tinted as the ground draws, on the real heights."""
    horizon = build_horizon(terrain.build, far_field(sources.artefact))
    # why: the shared ring takes the terrain's normals, so light carries on across it.
    normals = vertex_normals(terrain.build.positions, terrain.build.triangles)
    return TerrainPart(horizon, paint_horizon(horizon, look), normals[-horizon.border_count :])


def terrain_objects(plan: BuildPlan) -> list[MeshData]:
    """The plan's terrain as a mesh to create, in Blender space; none without terrain."""
    if plan.terrain is None:
        return []
    parts = [(TERRAIN_NAME, plan.terrain)]
    if plan.terrain.horizon is not None:
        parts.append((HORIZON_NAME, plan.terrain.horizon))
    return [
        MeshData(
            name,
            to_blender(part.build.positions),
            part.build.triangles,
            part.paint.uvs,
            {"stb_role": name, "stb_material": part.paint.material.name},
        )
        for name, part in parts
    ]


def terrain_sources(
    document: Mapping[str, Any], folder: Path, artefact: Path | None = None
) -> TerrainSources:
    """The terrain's sources: the heightmap beside the document in `folder`, and the artefact.

    `artefact` is an ingest artefact folder (`stb-plus ingest`), or None for none.
    The document's relief, points and curves come too, as the next-best heights.
    Raises FieldError for a bad heightmap and ArtefactError for a bad artefact.
    """
    found = read_artefact(artefact) if artefact is not None else None
    shape = terrain_shape(document.get("terrain"))
    return TerrainSources(heightmap_field(document, folder), found, shape=shape)


def scene_terrain_sources(
    scene: SceneTerrain, artefact: TerrainArtefact | None = None
) -> TerrainSources:
    """The terrain's sources from the Blender scene's records, and the artefact.

    The scene's counterpart of `terrain_sources`: an untouched scene gives the same
    sources as its document. `artefact` is read before the scene is emptied (the
    build's read step), so a bad one stops the build with the open file untouched.
    Raises FieldError for a heightmap image that gives no usable grid.
    """
    return replace(scene_sources(scene), artefact=artefact)


def terrain_licences(part: TerrainPart | None) -> dict[str, bytes]:
    """Package-relative path and bytes of the terrain pack's licence; none without terrain."""
    if part is None:
        return {}
    pack = part.paint.pack
    return {f"{LICENCE_FOLDER}/{pack.name}.txt": pack.licence_text.encode("utf-8")}
