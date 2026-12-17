"""The run-off in the polished kn5: one group of visual copies, and the physics meshes they hide.

The copies (`stb_plus.runoff`) draw with library materials over a macro texture made
for the track. They join the kn5 that holds the polished road: their textures and
materials are appended after that kn5's own and their group goes at the end of its
root, so every existing record keeps its index. The RUNOFF, GRAVEL and SAND physics
meshes they draw for are hidden by their render flags in every model.
"""

from __future__ import annotations

from dataclasses import replace

import numpy as np

from stb_plus.build.kn5_export import PolishedModel, hide_meshes
from stb_plus.build.kn5_road import ROAD_GROUP, bounding_sphere
from stb_plus.build.physics import PhysicsMesh
from stb_plus.core import NODE_DUMMY, NODE_MESH, Kn5, Mesh, Node, Texture, triangles_of
from stb_plus.runoff import (
    AreaMesh,
    RunoffBuild,
    RunoffMesh,
    style_for,
    surface_material,
    surface_textures,
)

RUNOFF_GROUP = "polish_runoff"
"""Name of the dummy holding the run-off copies. No leading digits: graphics only."""
KERB_SURFACE = "KERB"
"""Physics surface key of the editor's kerbs."""
NORMAL_COLUMNS = slice(3, 6)
"""Columns of a kn5 vertex holding its normal."""
TANGENT_COLUMNS = slice(8, 11)
"""Columns of a kn5 vertex holding its tangent."""


def runoff_areas(meshes: list[PhysicsMesh]) -> list[AreaMesh]:
    """The physics meshes of run-off surfaces, as world-space vertices for the run-off build."""
    areas = []
    for mesh in meshes:
        if mesh.node.mesh is None or style_for(mesh.surface) is None:
            continue
        vertices = mesh.node.mesh.vertices.astype(np.float64)
        rotation = mesh.world[:3, :3]
        vertices[:, 0:3] = mesh.world_positions()
        vertices[:, NORMAL_COLUMNS] = vertices[:, NORMAL_COLUMNS] @ rotation
        vertices[:, TANGENT_COLUMNS] = vertices[:, TANGENT_COLUMNS] @ rotation
        areas.append(AreaMesh(mesh.node.name, mesh.surface, vertices, mesh.node.mesh.indices))
    return areas


def kerb_triangles(meshes: list[PhysicsMesh]) -> np.ndarray:
    """World triangles (n, 3, 3) of every KERB physics mesh: where painted bands start."""
    parts = [
        triangles_of(mesh.world_positions(), mesh.node.mesh.indices)
        for mesh in meshes
        if mesh.surface == KERB_SURFACE and mesh.node.mesh is not None
    ]
    return np.concatenate(parts) if parts else np.zeros((0, 3, 3))


def with_runoff(models: list[PolishedModel], runoff: RunoffBuild | None) -> list[PolishedModel]:
    """`models` with the run-off physics meshes hidden and their copies added.

    The copies join the model holding the polished road (the first model if none
    does). Raises ValueError when that kn5 already has a texture or material of the
    run-off's names.
    """
    if runoff is None or not runoff.surfaces:
        return models
    names = frozenset(runoff.hidden)
    out = [replace(m, kn5=replace(m.kn5, root=hide_meshes(m.kn5.root, names))) for m in models]
    index = next(
        (i for i, m in enumerate(out) if any(c.name == ROAD_GROUP for c in m.kn5.root.children)),
        0,
    )
    out[index] = replace(out[index], kn5=runoff_kn5(out[index].kn5, runoff))
    return out


def runoff_kn5(kn5: Kn5, runoff: RunoffBuild) -> Kn5:
    """`kn5` with the run-off's textures and materials appended and its group at the end."""
    # Step 1: one material per surface; textures once each (flat fills are shared).
    textures: dict[str, Texture] = {}
    for surface in runoff.surfaces:
        textures |= {t.name: t for t in surface_textures(surface)}
    materials = [surface_material(surface) for surface in runoff.surfaces]
    added = set(textures) | {m.name for m in materials}
    clash = added & ({t.name for t in kn5.textures} | {m.name for m in kn5.materials})
    if clash:
        raise ValueError(f"the kn5 already has textures or materials named {sorted(clash)}")
    # Step 2: append, so every existing record keeps its index; one node per copy.
    children = tuple(
        runoff_node(mesh, len(kn5.materials) + offset)
        for offset, surface in enumerate(runoff.surfaces)
        for mesh in surface.meshes
    )
    group = Node(NODE_DUMMY, RUNOFF_GROUP, True, matrix=np.identity(4), children=children)
    return replace(
        kn5,
        textures=(*kn5.textures, *textures.values()),
        materials=(*kn5.materials, *materials),
        root=replace(kn5.root, children=(*kn5.root.children, group)),
    )


def runoff_node(mesh: RunoffMesh, material_id: int) -> Node:
    """One copy as a kn5 mesh node: drawn, no shadows (it is ground), always in view."""
    vertices = np.asarray(mesh.vertices, dtype=np.float32)
    node_mesh = Mesh(
        cast_shadows=False,
        visible=True,
        transparent=False,
        vertices=vertices,
        indices=np.asarray(mesh.indices, dtype=np.uint16),
        material_id=material_id,
        layer=0,
        lod_in=0.0,
        lod_out=0.0,
        sphere=bounding_sphere(vertices[:, 0:3]),
        renderable=True,
    )
    return Node(NODE_MESH, mesh.name, True, mesh=node_mesh)
