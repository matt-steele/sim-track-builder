"""The polished track kn5: the editor's kn5 with the new road added and the old one hidden.

Matt's decision (docs/decisions/): a physics mesh may be hidden by clearing its
`visible` and `renderable` flags and nothing else. Only road that polished road
covers is hidden (`road_cover`, by the `hidden` stage); the rest keeps drawing.
The new road brings its own material and textures (`road_look`), appended after
the editor's, so every existing record keeps its index. Everything else in the
editor's kn5 is kept as read.
"""

from __future__ import annotations

from dataclasses import dataclass, replace

from stb_plus.build.kn5_road import road_group
from stb_plus.build.physics import PhysicsMesh
from stb_plus.build.road import RoadGrid
from stb_plus.build.road_atlas import road_atlas
from stb_plus.build.road_look import RoadLook, road_material, road_textures
from stb_plus.core import Kn5, Node

REPLACED_SURFACES = ("ROAD",)
"""Surfaces of the physics meshes the polished road is laid over (hidden where it covers them)."""


@dataclass(frozen=True)
class PolishedModel:
    """One kn5 of the output package: its file name and contents."""

    file: str
    kn5: Kn5


def replaced_meshes(
    meshes: list[PhysicsMesh], surfaces: tuple[str, ...] = REPLACED_SURFACES
) -> list[PhysicsMesh]:
    """The physics meshes the polished road draws over, which the export hides."""
    return [mesh for mesh in meshes if mesh.surface in surfaces]


def road_model(replaced: list[PhysicsMesh]) -> str:
    """The model file of the first replaced mesh: where the new road goes.

    Raises ValueError when there is no road to replace.
    """
    for mesh in replaced:
        if mesh.node.mesh is not None:
            return mesh.model
    raise ValueError("no physics road mesh to replace")


def hide_meshes(node: Node, names: frozenset[str]) -> Node:
    """A copy of the tree under `node` with the named meshes' render flags cleared."""
    children = tuple(hide_meshes(child, names) for child in node.children)
    if node.mesh is not None and node.name in names:
        mesh = replace(node.mesh, visible=False, renderable=False)
        # why: the record no longer matches `raw`; an empty `raw` says "built in code".
        return replace(node, mesh=mesh, children=children, raw=b"")
    return replace(node, children=children)


def polished_models(
    models: dict[str, Kn5], meshes: list[PhysicsMesh], grid: RoadGrid, look: RoadLook
) -> list[PolishedModel]:
    """Every model of the package, the one holding the road with the new road added.

    `models` maps each models.ini file to its kn5, `meshes` are the package's physics
    meshes, `grid` is the conformed road and `look` its pack and baked AO. Nothing is
    hidden here: the `hidden` stage hides what the export hides, which is only the road
    that polished road covers (`road_cover`). Raises ValueError if the target kn5
    already has a texture of the road's names.
    """
    target = road_model(replaced_meshes(meshes))
    return [
        PolishedModel(file, with_road(kn5, grid, look) if file == target else kn5)
        for file, kn5 in models.items()
    ]


def with_road(kn5: Kn5, grid: RoadGrid, look: RoadLook) -> Kn5:
    """`kn5` with the polished road added.

    Its textures and material go after the editor's, its group at the end of the root.

    Raises ValueError when the kn5 already has a texture or material of the road's names.
    """
    # Step 1: the atlas fixes the UVs and the detail scale.
    atlas = road_atlas(grid, look.pack.textures["detail"].tile_m)
    textures, material = road_textures(look), road_material(atlas, look.wear is not None)
    names = {t.name for t in textures} | {material.name}
    clash = names & ({t.name for t in kn5.textures} | {m.name for m in kn5.materials})
    if clash:
        raise ValueError(f"the kn5 already has textures or materials named {sorted(clash)}")
    # Step 2: append, so every existing texture and material keeps its index.
    group = road_group(grid, len(kn5.materials), atlas.uvs)
    root = replace(kn5.root, children=(*kn5.root.children, group))
    return replace(
        kn5,
        textures=(*kn5.textures, *textures),
        materials=(*kn5.materials, material),
        root=root,
    )
