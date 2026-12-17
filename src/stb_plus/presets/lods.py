"""A preset's LOD distances on the meshes this project adds to a kn5 (FR-16).

AC1 draws a mesh while the camera is between its `lodIn` and `lodOut` distances
(0 and 0: always). The preset gives one draw distance per top-level group this
project adds (`polish_road`, `polish_edges`, ...). Each mesh gets that distance
plus its bounding-sphere radius as `lodOut`, so a long mesh (a 300 m wall) is
still drawn while the camera is near any part of it, not only near its centre.
A far, low-detail variant group (`polish_props_lod1`) also gets a `lodIn`, its
preset start distance plus the same radius, so it takes over where the near group
(`polish_props`) stops. Groups the preset does not list keep their meshes as they
are, and the editor's own nodes are never touched (their records stay byte for byte).
"""

from __future__ import annotations

from dataclasses import replace

from stb_plus.core import Kn5, Node
from stb_plus.presets.config import OWN_GROUP_PREFIX, Preset

ALWAYS_DRAWN = 0.0
"""A `lodOut` (and preset distance) that means the mesh is drawn at any distance."""


def with_lods(kn5: Kn5, preset: Preset) -> Kn5:
    """`kn5` with the preset's LOD distances on every mesh of each `polish_*` group it lists."""
    # Step 1: only the project's own groups, and only those the preset names.
    children = tuple(
        _group_with_lods(
            top, preset.lod_in_m.get(top.name, ALWAYS_DRAWN), preset.lod_out_m[top.name]
        )
        if top.name.startswith(OWN_GROUP_PREFIX) and top.name in preset.lod_out_m
        else top
        for top in kn5.root.children
    )
    # Step 2: the root keeps every other field (its own record included).
    return replace(kn5, root=replace(kn5.root, children=children))


def _group_with_lods(node: Node, start_m: float, distance_m: float) -> Node:
    """`node` and every mesh under it drawn from `start_m` to `distance_m`, past its sphere."""
    children = tuple(_group_with_lods(child, start_m, distance_m) for child in node.children)
    mesh = node.mesh
    if mesh is not None:
        radius = mesh.sphere[3]
        mesh = replace(
            mesh, lod_in=lod_out_m(start_m, radius), lod_out=lod_out_m(distance_m, radius)
        )
    return replace(node, mesh=mesh, children=children)


def lod_out_m(distance_m: float, radius_m: float) -> float:
    """A `lodIn` or `lodOut` for a preset distance and a mesh's bounding radius.

    0 stays 0: always drawn (as `lodOut`) or drawn from the camera on (as `lodIn`).
    """
    if distance_m == ALWAYS_DRAWN:
        return ALWAYS_DRAWN
    return distance_m + radius_m
