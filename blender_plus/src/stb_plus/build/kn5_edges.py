"""The edges in the polished kn5: one group of kerb and barrier meshes, and the physics they hide.

Edge meshes draw with the edges pack's stock-shader materials (`edge_look`). They join
the kn5 that holds the polished road: the materials and textures they use are
appended after that kn5's own, and their group goes at the end of its root, so every
existing record keeps its index and place. The KERB and WALL physics meshes they
cover are hidden by their render flags in every model, as the road's are.
"""

from __future__ import annotations

from dataclasses import replace

import numpy as np

from stb_plus.build.edge_look import EdgeLook, default_edge_look, edge_material, edge_textures
from stb_plus.build.edge_mesh import EdgeMesh
from stb_plus.build.kn5_export import PolishedModel, hide_meshes
from stb_plus.build.kn5_road import ROAD_GROUP, bounding_sphere, mesh_vertices
from stb_plus.core import NODE_DUMMY, NODE_MESH, Kn5, Mesh, Node

EDGE_GROUP = "polish_edges"
"""Name of the dummy holding the edge meshes. No leading digits: graphics only."""


def with_edges(
    models: list[PolishedModel],
    edges: list[EdgeMesh],
    hidden: tuple[str, ...],
    look: EdgeLook | None = None,
) -> list[PolishedModel]:
    """`models` with the `hidden` physics meshes hidden and the edges added.

    The edges join the model holding the polished road (the first model if none
    does), drawn with `look` (the repository's edges pack when None). Raises
    ValueError when that kn5 already has a texture or material of the edges' names.
    """
    names = frozenset(hidden)
    out = [replace(m, kn5=replace(m.kn5, root=hide_meshes(m.kn5.root, names))) for m in models]
    if not edges:
        return out
    index = next(
        (i for i, m in enumerate(out) if any(c.name == ROAD_GROUP for c in m.kn5.root.children)),
        0,
    )
    kn5 = edge_kn5(out[index].kn5, edges, look or default_edge_look())
    out[index] = replace(out[index], kn5=kn5)
    return out


def edge_kn5(kn5: Kn5, edges: list[EdgeMesh], look: EdgeLook) -> Kn5:
    """`kn5` with the edges' textures and materials appended and their group at the end."""
    # Step 1: the materials the edges use, in first-use order, and their textures.
    used = list(dict.fromkeys(edge.material for edge in edges))
    textures = edge_textures(look, used)
    materials = [edge_material(look, name) for name in used]
    added = {t.name for t in textures} | set(used)
    clash = added & ({t.name for t in kn5.textures} | {m.name for m in kn5.materials})
    if clash:
        raise ValueError(f"the kn5 already has textures or materials named {sorted(clash)}")
    # Step 2: append, so every existing record keeps its index; one node per mesh.
    ids = {name: len(kn5.materials) + offset for offset, name in enumerate(used)}
    children = tuple(edge_node(edge, ids[edge.material]) for edge in edges)
    group = Node(NODE_DUMMY, EDGE_GROUP, True, matrix=np.identity(4), children=children)
    return replace(
        kn5,
        textures=(*kn5.textures, *textures),
        materials=(*kn5.materials, *materials),
        root=replace(kn5.root, children=(*kn5.root.children, group)),
    )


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
