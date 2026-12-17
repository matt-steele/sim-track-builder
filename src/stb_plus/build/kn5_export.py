"""The polished track kn5: the editor's kn5 with the new road added and the old one hidden.

Matt's decision (docs/DECISIONS.md): a physics mesh may be hidden by clearing its
`visible` and `renderable` flags and nothing else. Only the physics meshes the new
road replaces are hidden (the `ROAD` surface); kerbs, grass and walls still draw
until later tiers rebuild them. Everything else in the editor's kn5 is kept as read.
"""

from __future__ import annotations

from dataclasses import dataclass, replace

from stb_plus.build.kn5_road import road_group
from stb_plus.build.physics import PhysicsMesh
from stb_plus.build.road import RoadGrid
from stb_plus.core import Kn5, Node

REPLACED_SURFACES = ("ROAD",)
"""Surfaces whose physics meshes the polished road replaces visually (they get hidden)."""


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


def road_material(replaced: list[PhysicsMesh]) -> tuple[str, int]:
    """(model file, material id) of the first replaced mesh: where the new road goes.

    The new road takes the editor's road material, so it looks like the editor's
    road on better geometry until Tier 1 materials replace it. Raises ValueError
    when there is no road to replace.
    """
    for mesh in replaced:
        if mesh.node.mesh is not None:
            return mesh.model, mesh.node.mesh.material_id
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
    models: dict[str, Kn5], meshes: list[PhysicsMesh], grid: RoadGrid
) -> list[PolishedModel]:
    """Every model of the package with the replaced road hidden and the new road added.

    `models` maps each models.ini file to its kn5, `meshes` are the package's physics
    meshes and `grid` is the conformed road.
    """
    # Step 1: what to hide, and which model and material the new road joins.
    replaced = replaced_meshes(meshes)
    target, material_id = road_material(replaced)
    names = frozenset(mesh.node.name for mesh in replaced)
    # Step 2: hide in every model; add the road group under the target's root.
    out = []
    for file, kn5 in models.items():
        root = hide_meshes(kn5.root, names)
        if file == target:
            root = replace(root, children=(*root.children, road_group(grid, material_id)))
        out.append(PolishedModel(file, replace(kn5, root=root)))
    return out
