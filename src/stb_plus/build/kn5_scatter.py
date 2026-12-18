"""The scatter in the polished kn5: one group per kind, one material per pack texture.

Every material is a stock shader the pack's look names for its diffuse texture
(`ksPerPixel`, `ksPerPixelNM` with its normal map, `ksPerPixelAT` alpha tested, or
`ksPerPixelAT_NM` alpha tested with its normal map),
so vanilla AC1 and Formula Libre draw it. Meshes whose shapes carry their own
normals (scanned rocks, foliage cards) keep them. Textures and materials are
appended after the kn5's own (every existing record keeps its index), and each
kind's group goes at the end of the root, in the model that holds the polished
road. Each mesh draws between its rule's distances (`lod_in`, `lod_out`); far cards
have a group of their own (`polish_scatter_tree_lod1`).
"""

from __future__ import annotations

from dataclasses import replace

import numpy as np

from stb_plus.build.kn5_export import PolishedModel
from stb_plus.build.kn5_road import ROAD_GROUP, bounding_sphere, mesh_vertices, vertex_tangents
from stb_plus.build.road_look import LICENCE_FOLDER, TEXTURE_KIND
from stb_plus.core import NODE_DUMMY, NODE_MESH, Kn5, Material, Mesh, Node, Texture
from stb_plus.scatter import ScatterBuild, ScatterLook, ScatterMesh, group_name, look_of

MATERIAL_FORMAT = "polish_scatter_{}"
"""Material name per pack texture role."""
TEXTURE_FORMAT = "polish_scatter_{}.dds"
"""Embedded texture name per pack texture role."""
PROPERTIES = {
    "ksAmbient": 0.55,
    "ksDiffuse": 0.65,
    "ksSpecular": 0.02,
    "ksSpecularEXP": 4.0,
    "ksEmissive": 0.0,
    "ksAlphaRef": 0.0,
}
"""Matte natural surfaces: little specular, the editor's ambient and diffuse range."""


def with_scatter(models: list[PolishedModel], scatter: ScatterBuild | None) -> list[PolishedModel]:
    """`models` with the scatter added to the one holding the polished road.

    Unchanged when there is no scatter or it is empty. Raises ValueError when no model
    holds the road, or that kn5 already has a texture or material of the scatter's names.
    """
    if scatter is None or not scatter.meshes:
        return models
    for index, model in enumerate(models):
        if any(child.name == ROAD_GROUP for child in model.kn5.root.children):
            out = list(models)
            out[index] = replace(model, kn5=scatter_kn5(model.kn5, scatter))
            return out
    raise ValueError(f"no model holds the {ROAD_GROUP} group to add the scatter to")


def scatter_kn5(kn5: Kn5, scatter: ScatterBuild) -> Kn5:
    """`kn5` with the scatter's textures, materials and one group per kind appended."""
    # Step 1: one material per diffuse texture the meshes use, in rule order, and the
    # textures they sample (the diffuse, then its normal map if its look has one).
    roles = list(dict.fromkeys(mesh.texture for mesh in scatter.meshes))
    looks = {role: look_of(scatter.pack.looks, role) for role in roles}
    sampled = [r for role in roles for r in (role, looks[role].normal) if r is not None]
    textures = [
        Texture(TEXTURE_KIND, TEXTURE_FORMAT.format(r), scatter.pack.style.textures[r].data)
        for r in dict.fromkeys(sampled)
    ]
    materials = [scatter_material(looks[role]) for role in roles]
    names = {t.name for t in textures} | {m.name for m in materials}
    clash = names & ({t.name for t in kn5.textures} | {m.name for m in kn5.materials})
    if clash:
        raise ValueError(f"the kn5 already has textures or materials named {sorted(clash)}")
    # Step 2: the groups, each mesh pointing at its material's appended index.
    ids = {role: len(kn5.materials) + index for index, role in enumerate(roles)}
    groups = []
    for kind in dict.fromkeys(mesh.kind for mesh in scatter.meshes):
        children = tuple(
            scatter_node(m, ids[m.texture], looks[m.texture].shadows)
            for m in scatter.meshes
            if m.kind == kind
        )
        groups.append(
            Node(NODE_DUMMY, group_name(kind), True, matrix=np.identity(4), children=children)
        )
    return replace(
        kn5,
        textures=(*kn5.textures, *textures),
        materials=(*kn5.materials, *materials),
        root=replace(kn5.root, children=(*kn5.root.children, *groups)),
    )


def scatter_material(look: ScatterLook) -> Material:
    """The stock material drawing a pack diffuse texture by its `look`."""
    samplers = {"txDiffuse": TEXTURE_FORMAT.format(look.texture)}
    if look.normal is not None:
        samplers["txNormal"] = TEXTURE_FORMAT.format(look.normal)
    properties = dict(PROPERTIES)
    if look.alpha_ref is not None:
        properties["ksAlphaRef"] = look.alpha_ref
    return Material(
        name=MATERIAL_FORMAT.format(look.texture),
        shader=look.shader,
        blend_mode=0,
        alpha_tested=look.alpha_ref is not None,
        depth_mode=0,
        properties=properties,
        samplers=samplers,
        sampler_slots={name: slot for slot, name in enumerate(samplers)},
    )


def scatter_vertices(mesh: ScatterMesh) -> np.ndarray:
    """Full kn5 vertices of `mesh`: its own normals when it has them, else worked out."""
    if mesh.normals is None:
        return mesh_vertices(mesh.positions, mesh.uvs, mesh.triangles)
    tangents = vertex_tangents(mesh.positions, mesh.uvs, mesh.normals, mesh.triangles)
    return np.concatenate([mesh.positions, mesh.normals, mesh.uvs, tangents], axis=1).astype(
        np.float32
    )


def scatter_node(mesh: ScatterMesh, material_id: int, shadows: bool = True) -> Node:
    """One merged scatter mesh as a kn5 mesh node that stops drawing at its LOD distance."""
    vertices = scatter_vertices(mesh)
    data = Mesh(
        cast_shadows=shadows,
        visible=True,
        transparent=False,
        vertices=vertices,
        indices=mesh.triangles.reshape(-1).astype(np.uint16),
        material_id=material_id,
        layer=0,
        lod_in=mesh.lod_in_m,
        lod_out=mesh.lod_out_m,
        sphere=bounding_sphere(vertices[:, 0:3]),
        renderable=True,
    )
    return Node(NODE_MESH, mesh.name, True, mesh=data)


def scatter_licences(scatter: ScatterBuild | None) -> dict[str, bytes]:
    """Package-relative path and bytes of the scatter pack's licence; empty with no scatter."""
    if scatter is None or not scatter.meshes:
        return {}
    style = scatter.pack.style
    return {f"{LICENCE_FOLDER}/{style.name}.txt": style.licence_text.encode("utf-8")}
