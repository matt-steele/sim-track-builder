"""The edges in the polished kn5: one group of kerb and barrier meshes, and the physics they hide.

Edge meshes draw with the editor's own kerb and wall materials, found by name in the
kn5 that holds them, so nothing is appended to the material or texture lists. Their
group goes at the end of that kn5's root, after the road, so every existing record
keeps its place. The KERB and WALL physics meshes they cover are hidden by their
render flags in every model, as the road's are.
"""

from __future__ import annotations

from dataclasses import replace

import numpy as np

from stb_plus.build.edge_mesh import EdgeMesh
from stb_plus.build.kn5_export import PolishedModel, hide_meshes
from stb_plus.build.kn5_road import bounding_sphere, mesh_vertices
from stb_plus.core import NODE_DUMMY, NODE_MESH, Kn5, Mesh, Node

EDGE_GROUP = "polish_edges"
"""Name of the dummy holding the edge meshes. No leading digits: graphics only."""


def with_edges(
    models: list[PolishedModel], edges: list[EdgeMesh], hidden: tuple[str, ...]
) -> list[PolishedModel]:
    """`models` with the `hidden` physics meshes hidden and the edges added.

    The edges join the first model whose kn5 has every material they name. Raises
    ValueError when no model has them all.
    """
    names = frozenset(hidden)
    out = [replace(m, kn5=replace(m.kn5, root=hide_meshes(m.kn5.root, names))) for m in models]
    if not edges:
        return out
    wanted = {edge.material for edge in edges}
    for index, model in enumerate(out):
        if wanted <= {material.name for material in model.kn5.materials}:
            out[index] = replace(model, kn5=edge_kn5(model.kn5, edges))
            return out
    raise ValueError(f"no model has the edge materials {sorted(wanted)}")


def edge_kn5(kn5: Kn5, edges: list[EdgeMesh]) -> Kn5:
    """`kn5` with a group holding one mesh node per edge mesh, at the end of its root."""
    ids = {material.name: index for index, material in enumerate(kn5.materials)}
    children = tuple(edge_node(edge, ids[edge.material]) for edge in edges)
    group = Node(NODE_DUMMY, EDGE_GROUP, True, matrix=np.identity(4), children=children)
    return replace(kn5, root=replace(kn5.root, children=(*kn5.root.children, group)))


def edge_node(edge: EdgeMesh, material_id: int) -> Node:
    """One edge mesh as a kn5 mesh node: full vertices, its material, shadows on."""
    vertices = mesh_vertices(edge.positions, edge.uvs, edge.triangles)
    mesh = Mesh(
        cast_shadows=True,
        visible=True,
        transparent=False,
        vertices=vertices,
        indices=edge.triangles.reshape(-1).astype(np.uint16),
        material_id=material_id,
        layer=0,
        lod_in=0.0,
        lod_out=0.0,
        sphere=bounding_sphere(vertices[:, 0:3]),
        renderable=True,
    )
    return Node(NODE_MESH, edge.name, True, mesh=mesh)
