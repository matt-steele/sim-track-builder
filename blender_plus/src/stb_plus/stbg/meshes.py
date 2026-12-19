"""kn5 mesh nodes as handoff meshes: GLB files and their manifest entries.

Every kn5 mesh node becomes one or more placed meshes (more when it is cut into chunk
tiles). Its tags (`scene.tags`) decide the role, whether it draws and whether it is
collision, and which physics surface it uses; its material goes to the glTF by name,
mapped to a manifest material id.
"""

from __future__ import annotations

import re
from collections.abc import Iterator
from dataclasses import dataclass
from typing import Any

import numpy as np

from stb_plus.core import ROLE_PHYSICS, Kn5, Node, classify_mesh
from stb_plus.scene import SemanticTags, tags_from_node
from stb_plus.stbg.constants import DEFAULT_ROLE, LABEL_ROLES, MESH_DIR, SURFACE_ROLES
from stb_plus.stbg.glb import MeshArrays, glb_bytes
from stb_plus.stbg.names import safe_name, unique
from stb_plus.stbg.tiles import Tile, split_mesh

LEADING_WORD = re.compile(r"[A-Za-z]+")
"""The letters a label starts with (after any digits), used to find a visual role."""
IDENTITY_TOLERANCE = 1e-6
"""How far an ancestor's matrix may be from identity (a mesh is never moved by one)."""


@dataclass(frozen=True)
class MeshFile:
    """One placed mesh: its handoff entry and its GLB bytes."""

    entry: dict[str, Any]
    path: str
    data: bytes


def mesh_tags(node: Node, surface_keys: tuple[str, ...]) -> SemanticTags:
    """The tags of a mesh node as the `.stbg` needs them: collision wherever AC would collide.

    `tags_from_node` keeps a name it cannot rebuild exactly (`01ROAD1` has a leading zero)
    as a visual label, so the kn5 name never changes; AC still reads that name as a
    collision mesh on `ROAD`, and so must the package, or the road would have no collision.
    """
    tags = tags_from_node(node, surface_keys)
    named = classify_mesh(node.name, surface_keys)
    if tags.role == ROLE_PHYSICS or named.role != ROLE_PHYSICS:
        return tags
    return SemanticTags(
        ROLE_PHYSICS, node.name, named.surface, named.physics_id, lod_group=tags.lod_group
    )


def mesh_role(tags: SemanticTags) -> str:
    """The manifest role of a tagged mesh: from its surface, or from its label's first word."""
    if tags.role == ROLE_PHYSICS and tags.surface is not None:
        return SURFACE_ROLES.get(tags.surface, DEFAULT_ROLE)
    word = LEADING_WORD.search(tags.label)
    return LABEL_ROLES.get(word.group(0).upper(), DEFAULT_ROLE) if word else DEFAULT_ROLE


def _is_identity(node: Node) -> bool:
    """Whether a node leaves what hangs under it where it is (no matrix counts as identity)."""
    return node.matrix is None or bool(np.allclose(node.matrix, np.eye(4), atol=IDENTITY_TOLERANCE))


def mesh_nodes(kn5: Kn5, skip: frozenset[str] = frozenset()) -> Iterator[tuple[Node, bool]]:
    """Every node holding a mesh, depth first, with whether no node above it moves it.

    Nodes named in `skip` and everything under them are left out (the kn5's merged scatter
    groups, which the handoff carries as instance sets instead). A kn5 mesh is in model
    space; a transform above it (a gameplay marker's placement, say) would need baking in,
    which the caller refuses for any mesh it exports.
    """
    pending = [(kn5.root, True)]
    while pending:
        node, unmoved = pending.pop()
        if node.name in skip:
            continue
        unmoved = unmoved and _is_identity(node)
        if node.mesh is not None:
            yield node, unmoved
        pending.extend((child, unmoved) for child in reversed(node.children))


def _entry(ident: str, tile: Tile, tags: SemanticTags, material: tuple[str, str]) -> dict[str, Any]:
    """The handoff entry of one tile; `material` is (glTF name, manifest material id)."""
    low, high = tile.bounds
    collision = tags.role == ROLE_PHYSICS
    return {
        "id": ident,
        "file": f"{MESH_DIR}/{ident}.glb",
        "position": [float(v) for v in tile.position],
        "bounds_min": [float(v) for v in low],
        "bounds_max": [float(v) for v in high],
        "role": mesh_role(tags),
        "render": True,
        "collision": collision,
        "surface": tags.surface.lower() if collision and tags.surface else None,
        "materials": {material[0]: material[1]},
        "lod_group": None,
        "lod": 0,
    }


@dataclass(frozen=True)
class Placement:
    """Where and how a kn5 mesh is written: the model's offset, its material and taken ids."""

    offset: np.ndarray
    """World position of the model's origin (f64)."""
    material: tuple[str, str]
    """The kn5 material's name (the glTF name) and its manifest id."""
    taken: set[str]
    """Mesh ids already used; the ones written now are added."""


def mesh_files(node: Node, tags: SemanticTags, placement: Placement) -> list[MeshFile]:
    """The placed meshes of one kn5 mesh node, moved by the model's offset.

    A mesh that neither draws nor collides gives nothing; one that only collides has
    `render: false`. Raises ValueError for a mesh that cannot be tiled.
    """
    # Step 1: what the mesh is, and whether it is worth writing.
    mesh = node.mesh
    if mesh is None:
        raise ValueError(f"node {node.name!r} has no mesh")
    render = bool(mesh.visible and mesh.renderable)
    if not render and tags.role != ROLE_PHYSICS:
        return []
    # Step 2: vertices in the world (f64), cut into tiles.
    vertices = np.asarray(mesh.vertices, dtype=np.float32).reshape(-1, 11)
    world = MeshArrays(
        vertices[:, 0:3].astype(np.float64) + placement.offset,
        vertices[:, 3:6],
        vertices[:, 6:8],
        np.asarray(mesh.indices),
    )
    tiles = split_mesh(world)
    # Step 3: one file and entry per tile.
    base = unique(safe_name(node.name), placement.taken)
    out = []
    for number, tile in enumerate(tiles):
        ident = base if len(tiles) == 1 else f"{base}_t{number}"
        placement.taken.add(ident)
        entry = _entry(ident, tile, tags, placement.material) | {"render": render}
        out.append(MeshFile(entry, str(entry["file"]), glb_bytes(tile, placement.material[0])))
    return out
