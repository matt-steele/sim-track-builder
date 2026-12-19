"""The terrain in the polished kn5: one group of sector meshes, its material and textures.

The terrain's normals and tangents are computed once over the whole mesh, then the
seam vertices take the physics ground's normals, so light does not change across
the seam. The mesh is cut into angular sectors round the ground's centre, so the
renderer can skip the ones behind the camera; vertices on a sector edge are
repeated with identical values. The group, material and textures join the kn5 that
holds the editor's ground (or the first model), appended so every existing record
keeps its index. Shadows off, as the editor's ground.
"""

from __future__ import annotations

from dataclasses import replace

import numpy as np

from stb_plus.build.kn5_export import PolishedModel
from stb_plus.build.kn5_road import bounding_sphere, mesh_vertices
from stb_plus.build.terrain_plan import NORMAL_COLUMNS, TerrainPart
from stb_plus.core import MAX_MESH_VERTICES, NODE_DUMMY, NODE_MESH, Kn5, Mesh, Node
from stb_plus.terrain import EditorPaint

TERRAIN_GROUP = "polish_terrain"
"""Name of the dummy holding the terrain meshes. No leading digits: graphics only."""
HORIZON_GROUP = "polish_horizon"
"""Name of the dummy holding the horizon band's meshes."""
SECTOR_NAME_FORMAT = "{}_{:02d}"
"""Name of each sector mesh: its group's name and the sector's number."""
SECTORS = 8
"""Angular sectors the terrain is cut into round the ground's centre."""
TANGENT_COLUMNS = slice(8, 11)
"""Columns of a kn5 vertex holding its tangent."""

TERRAIN_CASTS_SHADOWS = True
"""Whether terrain meshes cast shadows. AC's shadow map only holds meshes flagged to cast,
so a hill that does not cast lets the sun shine through it onto whatever stands behind it
(trees on a ridge throw shadows across the ground in front of the hill at low sun)."""


def terrain_vertices(part: TerrainPart) -> np.ndarray:
    """Full kn5 vertices (n, 11) of the whole terrain, seam normals from the physics."""
    build = part.build
    vertices = mesh_vertices(build.positions, part.paint.uvs, build.triangles).astype(np.float64)
    seam = slice(0, build.border_count)
    vertices[seam, NORMAL_COLUMNS] = part.seam_normals
    # The tangent stays along u but is made perpendicular to the new normal.
    tangent, normal = vertices[seam, TANGENT_COLUMNS], vertices[seam, NORMAL_COLUMNS]
    tangent -= normal * np.sum(tangent * normal, axis=1, keepdims=True)
    length = np.linalg.norm(tangent, axis=1, keepdims=True)
    vertices[seam, TANGENT_COLUMNS] = tangent / np.where(length > 0.0, length, 1.0)
    return vertices.astype(np.float32)


def sector_of(part: TerrainPart) -> np.ndarray:
    """Sector index of each triangle, by its centre's angle round the ground's centre."""
    build = part.build
    centre = build.hull.mean(axis=0)
    middle = build.positions[build.triangles].mean(axis=1)
    angle = np.arctan2(-middle[:, 2] - centre[1], middle[:, 0] - centre[0])
    return np.asarray(((angle + np.pi) / (2.0 * np.pi) * SECTORS).astype(np.int64) % SECTORS)


def terrain_group(part: TerrainPart, material_id: int, name: str = TERRAIN_GROUP) -> Node:
    """A dummy `name` holding one mesh node per non-empty sector of the part.

    Raises ValueError when a sector would need more vertices than one kn5 mesh holds.
    """
    vertices = terrain_vertices(part)
    sectors = sector_of(part)
    children = []
    for index in range(SECTORS):
        triangles = part.build.triangles[sectors == index]
        if not len(triangles):
            continue
        used, local = np.unique(triangles, return_inverse=True)
        if len(used) > MAX_MESH_VERTICES:
            raise ValueError(f"terrain sector {index} has {len(used)} vertices")
        own = vertices[used]
        mesh = Mesh(
            cast_shadows=TERRAIN_CASTS_SHADOWS,
            visible=True,
            transparent=False,
            vertices=own,
            indices=local.reshape(-1).astype(np.uint16),
            material_id=material_id,
            layer=0,
            lod_in=0.0,
            lod_out=0.0,
            sphere=bounding_sphere(own[:, 0:3]),
            renderable=True,
        )
        children.append(Node(NODE_MESH, SECTOR_NAME_FORMAT.format(name, index), True, mesh=mesh))
    return Node(NODE_DUMMY, name, True, matrix=np.identity(4), children=tuple(children))


def terrain_kn5(kn5: Kn5, part: TerrainPart, name: str = TERRAIN_GROUP) -> Kn5:
    """`kn5` with the part's textures, material and group `name` appended.

    Raises ValueError when the kn5 already has a texture or material of the terrain's
    names, or lacks a texture its material samples.
    """
    paint = part.paint
    names = {t.name for t in paint.textures} | {paint.material.name}
    have = {t.name for t in kn5.textures}
    clash = names & (have | {m.name for m in kn5.materials})
    if clash:
        raise ValueError(f"the kn5 already has textures or materials named {sorted(clash)}")
    missing = set(paint.material.samplers.values()) - have - {t.name for t in paint.textures}
    if missing:
        raise ValueError(f"the kn5 lacks the terrain's textures {sorted(missing)}")
    group = terrain_group(part, len(kn5.materials), name)
    return replace(
        kn5,
        textures=(*kn5.textures, *paint.textures),
        materials=(*kn5.materials, paint.material),
        root=replace(kn5.root, children=(*kn5.root.children, group)),
    )


def restyled_editor_ground(kn5: Kn5, editor: EditorPaint) -> Kn5:
    """`kn5` with the editor's ground material replaced in place and its textures appended.

    The material keeps its index and name, so the physics meshes that draw with it
    are untouched (their records, hashed, name the material by index). Raises
    ValueError when the kn5 has no material of that name or already has the textures.
    """
    names = [m.name for m in kn5.materials]
    if editor.material.name not in names:
        raise ValueError(f"the kn5 has no material {editor.material.name!r} to restyle")
    clash = {t.name for t in editor.textures} & {t.name for t in kn5.textures}
    if clash:
        raise ValueError(f"the kn5 already has textures named {sorted(clash)}")
    materials = list(kn5.materials)
    materials[names.index(editor.material.name)] = editor.material
    return replace(kn5, materials=tuple(materials), textures=(*kn5.textures, *editor.textures))


def with_terrain(models: list[PolishedModel], part: TerrainPart | None) -> list[PolishedModel]:
    """`models` with the terrain and its horizon added, and the editor's ground restyled.

    They go to the model holding the editor's ground material (its textures are
    shared with the terrain's), else the first. Without terrain, `models` as they
    are. Raises ValueError when the editor's model is not among `models`.
    """
    if part is None or not models:
        return models
    editor = part.paint.editor
    files = [model.file for model in models]
    if editor is not None and editor.model not in files:
        raise ValueError(f"no model {editor.model!r} holds the editor's ground")
    index = files.index(editor.model) if editor is not None else 0
    kn5 = models[index].kn5
    if editor is not None:
        kn5 = restyled_editor_ground(kn5, editor)
    kn5 = terrain_kn5(kn5, part)
    if part.horizon is not None:
        kn5 = terrain_kn5(kn5, part.horizon, HORIZON_GROUP)
    out = list(models)
    out[index] = replace(models[index], kn5=kn5)
    return out
