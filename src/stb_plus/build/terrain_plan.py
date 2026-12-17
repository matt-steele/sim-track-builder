"""The terrain in the build: from the package's physics ground to a mesh with its paint.

The editor's ground is every physics mesh but the walls; its outer edge is where the
terrain starts (`stb_plus.terrain`). The editor's ground material and its UV frame
come from the first GRASS mesh drawn with a multilayer shader, so the terrain can
continue it. Vertex normals on the seam are the physics ground's own, so lighting
carries on across it too.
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
from stb_plus.ingest import read_artefact
from stb_plus.terrain import (
    EditorGround,
    Piece,
    TerrainBuild,
    TerrainLook,
    TerrainOptions,
    TerrainPaint,
    TerrainSources,
    build_horizon,
    build_terrain,
    default_terrain_look,
    far_field,
    fit_frame,
    heightmap_field,
    mean_rgb,
    paint_horizon,
    paint_terrain,
)

TERRAIN_NAME = "terrain"
"""Object name of the terrain in the `.blend`."""
HORIZON_NAME = "horizon"
"""Object name of the horizon band in the `.blend`."""
WHITE = np.array([255.0, 255.0, 255.0])
"""Macro colour without an editor ground: white leaves the layers as they are."""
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

    """

    build: TerrainBuild
    paint: TerrainPaint
    seam_normals: np.ndarray = field(repr=False)
    horizon: TerrainPart | None = None


def ground_meshes(meshes: list[PhysicsMesh]) -> list[PhysicsMesh]:
    """The physics meshes that make up the editor's ground (all but walls)."""
    return [m for m in meshes if m.node.mesh is not None and m.surface not in GROUND_EXCLUDED]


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
            return EditorGround(material, frame)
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
    package: TrackPackage, sources: TerrainSources, options: TerrainOptions | None = None
) -> TerrainPart:
    """The terrain round `package`'s physics ground, from `sources`.

    Raises BorderError when the ground has no closed outer boundary.
    """
    # Step 1: the ground, as the terrain core reads it.
    ground = ground_meshes(physics_meshes(package))
    pieces: list[Piece] = [
        (m.world_positions(), m.node.mesh.indices.reshape(-1, 3).astype(np.int64))
        for m in ground
        if m.node.mesh is not None
    ]
    # Step 2: the mesh, then its paint over the editor's ground material.
    terrain = build_terrain(pieces, sources, options)
    look = default_terrain_look(editor_ground(package, ground))
    border = terrain.positions[: terrain.border_count]
    part = TerrainPart(terrain, paint_terrain(terrain, look), seam_normals(ground, border))
    return replace(part, horizon=horizon_part(package, part, sources, look))


def horizon_part(
    package: TrackPackage, terrain: TerrainPart, sources: TerrainSources, look: TerrainLook
) -> TerrainPart:
    """The horizon band round `terrain`, tinted as the terrain draws, on the real heights."""
    horizon = build_horizon(terrain.build, far_field(sources.artefact))
    editor_rgb, macro_rgb = editor_colours(package, look)
    paint = paint_horizon(horizon, look, editor_rgb, macro_rgb)
    # why: the shared ring takes the terrain's normals, so light carries on across it.
    normals = vertex_normals(terrain.build.positions, terrain.build.triangles)
    return TerrainPart(horizon, paint, normals[-horizon.border_count :])


def editor_colours(package: TrackPackage, look: TerrainLook) -> tuple[np.ndarray, np.ndarray]:
    """Mean colours of the editor's ground texture and macro colour, as the kn5 holds them.

    Without an editor ground (or its textures), the bare layer's colour under white.
    """
    bare = mean_rgb(look.pack.textures["bare"].data)
    if look.editor is None:
        return bare, WHITE
    samplers = look.editor.material.samplers
    found = {t.name: t.data for model in package.models for t in model.kn5.textures}
    ground, macro = (
        found.get(samplers.get("txDetailR", "")),
        found.get(samplers.get("txDiffuse", "")),
    )
    return (
        mean_rgb(ground) if ground is not None else bare,
        mean_rgb(macro) if macro is not None else WHITE,
    )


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
    Raises FieldError for a bad heightmap and ArtefactError for a bad artefact.
    """
    found = read_artefact(artefact) if artefact is not None else None
    return TerrainSources(heightmap_field(document, folder), found)


def terrain_licences(part: TerrainPart | None) -> dict[str, bytes]:
    """Package-relative path and bytes of the terrain pack's licence; none without terrain."""
    if part is None:
        return {}
    pack = part.paint.pack
    return {f"{LICENCE_FOLDER}/{pack.name}.txt": pack.licence_text.encode("utf-8")}
