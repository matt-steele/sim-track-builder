"""The cuts that bring a kn5 under a draw budget, one pure function each (auto-reduce).

Every cut touches only what this project added (`polish_*` groups and materials), never
the editor's own nodes, and returns a new `Kn5`. They are cheapest to the picture first:
`compact_materials` and `merge_meshes` change nothing the player sees, `tighten_lods`
draws far detail sooner out of sight, and `drop_group` removes a whole group of dressing.
`stb_plus.build.reduce` decides which of them to apply and in what order.
"""

from __future__ import annotations

from collections.abc import Hashable
from dataclasses import replace

import numpy as np

from stb_plus.budgets import draws
from stb_plus.build.kn5_runoff import RUNOFF_GROUP
from stb_plus.core import Kn5, Material, Mesh, Node
from stb_plus.core.kn5_writer import MAX_MESH_VERTICES
from stb_plus.presets.config import OWN_GROUP_PREFIX

LOD_SQUEEZE = 0.7
"""Factor `tighten_lods` puts on every LOD distance (0.7 draws 30% sooner out of sight)."""
MAX_JOIN_RADIUS_M = 60.0
"""Largest bounding radius a joined mesh may have, metres. A bigger one would be drawn
from far beyond its LOD distance and never culled, which costs more than it saves."""
DISTANCE_DECIMALS = 3
"""Decimals a LOD distance is rounded to when meshes are compared (millimetres)."""


def _material_key(material: Material) -> Hashable:
    """Everything about `material` but its name: two with an equal key draw identically."""
    return (
        material.shader,
        material.blend_mode,
        material.alpha_tested,
        material.depth_mode,
        tuple(sorted(material.properties.items())),
        tuple(sorted(material.samplers.items())),
        tuple(sorted(material.property_tails.items())),
        tuple(sorted(material.sampler_slots.items())),
    )


def _remapped(node: Node, table: dict[int, int]) -> Node:
    """`node` and its children with each mesh's material id looked up in `table`."""
    children = tuple(_remapped(child, table) for child in node.children)
    mesh = node.mesh
    if mesh is not None:
        mesh = replace(mesh, material_id=table.get(mesh.material_id, mesh.material_id))
    return replace(node, mesh=mesh, children=children)


def compact_materials(kn5: Kn5) -> Kn5:
    """`kn5` without its own materials that nothing uses, and with equal ones shared.

    Only materials named `polish_*` are removed or merged (the editor's keep their
    names, which other config refers to). Meshes are pointed at the survivors.
    """
    # Step 1: which materials some mesh uses, and the first of each equal `polish_*` kind.
    used = {node.mesh.material_id for node, _ in kn5.root.walk() if node.mesh is not None}
    kept: list[int] = []
    first: dict[Hashable, int] = {}
    table: dict[int, int] = {}
    for index, material in enumerate(kn5.materials):
        own = material.name.startswith(OWN_GROUP_PREFIX)
        if own and index not in used:
            continue
        key = _material_key(material) if own else None
        if key is not None and key in first:
            table[index] = table[first[key]]
            continue
        if key is not None:
            first[key] = index
        table[index] = len(kept)
        kept.append(index)
    # Step 2: renumber the meshes; nothing changes when no material went.
    if len(kept) == len(kn5.materials):
        return kn5
    materials = tuple(kn5.materials[index] for index in kept)
    return replace(kn5, materials=materials, root=_remapped(kn5.root, table))


def _distance_out(mesh: Mesh) -> float:
    """The preset distance a mesh's `lodOut` was made from (0: always drawn)."""
    if mesh.lod_out == 0:
        return 0.0
    return round(mesh.lod_out - mesh.sphere[3], DISTANCE_DECIMALS)


def _merge_key(node: Node) -> Hashable | None:
    """What two sibling meshes must share to become one; None when `node` cannot merge."""
    mesh = node.mesh
    if mesh is None or node.children or node.matrix is not None or not draws(node):
        return None
    return (
        mesh.material_id,
        mesh.cast_shadows,
        mesh.transparent,
        mesh.layer,
        mesh.lod_in,
        _distance_out(mesh),
    )


def _joined(meshes: list[Mesh]) -> Mesh:
    """One mesh holding all of `meshes` (which share a merge key), its sphere and LOD refit."""
    first = meshes[0]
    # Step 1: vertices end to end, each mesh's indices moved past the ones before it.
    vertices = np.concatenate([m.vertices for m in meshes])
    shifts = np.cumsum([0] + [len(m.vertices) for m in meshes[:-1]])
    indices = np.concatenate(
        [m.indices.astype(np.int64) + shift for m, shift in zip(meshes, shifts, strict=True)]
    ).astype(first.indices.dtype)
    # Step 2: the sphere round every vertex, and the LOD distance past its new radius.
    positions = vertices[:, 0:3]
    low, high = positions.min(axis=0), positions.max(axis=0)
    centre = (low + high) / 2
    radius = float(np.linalg.norm(positions - centre, axis=1).max())
    distance = _distance_out(first)
    lod_out = distance + radius if distance else 0.0
    sphere = (float(centre[0]), float(centre[1]), float(centre[2]), radius)
    return replace(first, vertices=vertices, indices=indices, sphere=sphere, lod_out=lod_out)


def _grown(box: tuple[np.ndarray, np.ndarray] | None, mesh: Mesh) -> tuple[np.ndarray, np.ndarray]:
    """`box` (low, high corners; None for empty) grown to hold `mesh`'s bounding sphere."""
    centre, radius = np.asarray(mesh.sphere[:3]), mesh.sphere[3]
    low, high = centre - radius, centre + radius
    return (low, high) if box is None else (np.minimum(box[0], low), np.maximum(box[1], high))


def _batches(nodes: list[Node]) -> list[list[Node]]:
    """`nodes` in order, split into batches that each stay joinable.

    No batch passes the vertices one mesh can address or spreads wider than
    `MAX_JOIN_RADIUS_M`, so far-apart tiles stay separate meshes.
    """
    batches: list[list[Node]] = []
    size = 0
    box: tuple[np.ndarray, np.ndarray] | None = None
    for node in nodes:
        mesh = node.mesh
        if mesh is None:
            continue
        grown = _grown(box, mesh)
        wide = float(np.linalg.norm(grown[1] - grown[0])) / 2 > MAX_JOIN_RADIUS_M
        if not batches or size + len(mesh.vertices) > MAX_MESH_VERTICES or wide:
            batches.append([])
            size, grown = 0, _grown(None, mesh)
        batches[-1].append(node)
        size += len(mesh.vertices)
        box = grown
    return batches


def _merge_siblings(kids: tuple[Node, ...]) -> tuple[Node, ...]:
    """`kids` with equal-keyed meshes joined, each join standing where its first mesh did."""
    # Step 1: bucket the mergeable meshes by key, in order.
    buckets: dict[Hashable, list[Node]] = {}
    for kid in kids:
        key = _merge_key(kid)
        if key is not None:
            buckets.setdefault(key, []).append(kid)
    # Step 2: each batch becomes its first node with the joined mesh; the rest vanish.
    joined: dict[int, Node] = {}
    gone: set[int] = set()
    for nodes in buckets.values():
        for batch in _batches(nodes):
            meshes = [n.mesh for n in batch if n.mesh is not None]
            joined[id(batch[0])] = replace(batch[0], mesh=_joined(meshes))
            gone.update(id(n) for n in batch[1:])
    # Step 3: walk the original order, swapping or dropping the merged ones.
    return tuple(joined.get(id(kid), kid) for kid in kids if id(kid) not in gone)


def _merged(node: Node) -> Node:
    """`node` with its children's equal meshes joined, at every depth."""
    kids = tuple(_merged(child) if child.children else child for child in node.children)
    return replace(node, children=_merge_siblings(kids))


def _mergeable_group(top: Node) -> bool:
    """True for a top-level group whose meshes `merge_meshes` may join.

    Only this project's `polish_*` groups, and not the run-off copies: each copy stands in for
    one hidden physics mesh and must keep its exact positions and triangles (the run-off check).
    """
    return top.name.startswith(OWN_GROUP_PREFIX) and top.name != RUNOFF_GROUP


def merge_meshes(kn5: Kn5) -> Kn5:
    """`kn5` with sibling `polish_*` meshes of one material and LOD joined (fewer draw calls)."""
    children = tuple(_merged(top) if _mergeable_group(top) else top for top in kn5.root.children)
    return replace(kn5, root=replace(kn5.root, children=children))


def _squeezed(node: Node) -> Node:
    """`node` and its children with every LOD distance cut by `LOD_SQUEEZE`."""
    children = tuple(_squeezed(child) for child in node.children)
    mesh = node.mesh
    if mesh is not None:
        out = _distance_out(mesh) * LOD_SQUEEZE
        mesh = replace(
            mesh,
            lod_in=mesh.lod_in * LOD_SQUEEZE,
            lod_out=out + mesh.sphere[3] if out else 0.0,
        )
    return replace(node, mesh=mesh, children=children)


def tighten_lods(kn5: Kn5) -> Kn5:
    """`kn5` with the LOD distances of its `polish_*` groups cut (always-drawn stays so)."""
    children = tuple(
        _squeezed(top) if top.name.startswith(OWN_GROUP_PREFIX) else top
        for top in kn5.root.children
    )
    return replace(kn5, root=replace(kn5.root, children=children))


def drop_group(kn5: Kn5, group: str) -> Kn5:
    """`kn5` without its top-level node `group` (the same file when it has none)."""
    children = tuple(top for top in kn5.root.children if top.name != group)
    if len(children) == len(kn5.root.children):
        return kn5
    return replace(kn5, root=replace(kn5.root, children=children))
