"""The placed props in the polished kn5: one top-level group per library group.

Props go in the model that holds the polished road, after its own groups:
`polish_props`, `polish_structures` and their `_lod1` far variants, so the
presets' `lodInM`/`lodOutM` rows swap near and far models by distance. Textures
and materials are appended after the kn5's own (every existing record keeps its
index). Vertices keep the library's flat normals; tangents follow the UVs, as the
normal-mapped stock shaders need.
"""

from __future__ import annotations

from dataclasses import replace

import numpy as np

from stb_plus.build.kn5_export import PolishedModel
from stb_plus.build.kn5_road import ROAD_GROUP, bounding_sphere, vertex_tangents
from stb_plus.build.props_look import PropsLook, blended
from stb_plus.core import NODE_DUMMY, NODE_MESH, Kn5, Mesh, Node
from stb_plus.props import PropsBuild, PropsMesh


def with_props(
    models: list[PolishedModel], props: PropsBuild | None, look: PropsLook | None
) -> list[PolishedModel]:
    """`models` with the props, drawn with `look`, added to the one holding the polished road.

    Unchanged when there are no props. Raises ValueError when no model holds the
    road, or that kn5 already has a texture or material of the props' names.
    """
    if props is None or not props.meshes or look is None:
        return models
    for index, model in enumerate(models):
        if any(child.name == ROAD_GROUP for child in model.kn5.root.children):
            out = list(models)
            out[index] = replace(model, kn5=props_kn5(model.kn5, props.meshes, look))
            return out
    raise ValueError(f"no model holds the {ROAD_GROUP} group to add the props to")


def props_kn5(kn5: Kn5, meshes: list[PropsMesh], look: PropsLook) -> Kn5:
    """`kn5` with the props' textures, materials and one group per kn5 group appended."""
    # Step 1: refuse a name clash rather than shadow an existing record.
    names = set(look.textures) | {m.name for m in look.materials}
    clash = names & ({t.name for t in kn5.textures} | {m.name for m in kn5.materials})
    if clash:
        raise ValueError(f"the kn5 already has textures or materials named {sorted(clash)}")
    # Step 2: the groups, each mesh pointing at its material's appended index.
    first = len(kn5.materials)
    groups = []
    for group in dict.fromkeys(mesh.group for mesh in meshes):
        children = tuple(
            props_node(m, first + look.index[m.material], blended(look.material(m.material)))
            for m in meshes
            if m.group == group
        )
        groups.append(Node(NODE_DUMMY, group, True, matrix=np.identity(4), children=children))
    return replace(
        kn5,
        textures=(*kn5.textures, *look.textures.values()),
        materials=(*kn5.materials, *look.materials),
        root=replace(kn5.root, children=(*kn5.root.children, *groups)),
    )


def props_node(mesh: PropsMesh, material_id: int, decal: bool = False) -> Node:
    """One merged props mesh as a kn5 mesh node (LOD distances come from the preset).

    A `decal` (contact shadow) is drawn transparent and casts no shadow of its own.
    """
    tangents = vertex_tangents(mesh.positions, mesh.uvs, mesh.normals, mesh.triangles)
    vertices = np.concatenate([mesh.positions, mesh.normals, mesh.uvs, tangents], axis=1)
    data = Mesh(
        cast_shadows=not decal,
        visible=True,
        transparent=decal,
        vertices=vertices.astype(np.float32),
        indices=mesh.triangles.reshape(-1).astype(np.uint16),
        material_id=material_id,
        layer=0,
        lod_in=0.0,
        lod_out=0.0,
        sphere=bounding_sphere(mesh.positions),
        renderable=True,
    )
    return Node(NODE_MESH, mesh.name, True, mesh=data)
