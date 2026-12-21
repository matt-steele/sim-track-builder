"""The editor's barriers in the polished kn5: the same meshes, with polished materials.

The editor builds every barrier shape and writes it as drawn-only `WALLDETAIL` meshes
(TP-FR-45). This stage never adds or moves a vertex of them: it picks each triangle's
material (a tyre wall's facing and tyres are one editor mesh, told apart by texture
band, so the mesh is split in two), and gives the steel and rubber parts positional
texture coordinates so the pack textures keep their real-world scale.
"""

from __future__ import annotations

from dataclasses import replace

import numpy as np

from stb_plus.build.barrier_look import (
    DETAIL_PREFIX,
    POLISHED_PARTS,
    Part,
    urethane_material,
    urethane_texture,
)
from stb_plus.build.edge_look import (
    EdgeLook,
    default_edge_look,
    edge_material,
    edge_textures,
    tile_m,
)
from stb_plus.build.kn5_export import PolishedModel
from stb_plus.build.kn5_road import vertex_tangents
from stb_plus.core import Kn5, Material, Mesh, Node, Texture

URETHANE_PREFIX = "polish_urethane_"
"""Name start of the generated urethane materials."""
UV_COLUMNS = slice(6, 8)
"""Columns of a kn5 vertex that hold its texture coordinates."""
NORMAL_COLUMNS = slice(3, 6)
"""Columns of a kn5 vertex that hold its normal."""
TANGENT_COLUMNS = slice(8, 11)
"""Columns of a kn5 vertex that hold its tangent."""
PART_SUFFIX = "p{}"
"""Added to a split mesh's name for its second part and on (no leading digit kept)."""


def with_polished_barriers(
    models: list[PolishedModel], look: EdgeLook | None = None
) -> list[PolishedModel]:
    """`models` with every editor barrier mesh given its polished material(s)."""
    look = look or default_edge_look()
    out = []
    for model in models:
        kn5 = polish_kn5(model.kn5, look)
        out.append(model if kn5 is model.kn5 else replace(model, kn5=kn5))
    return out


def polish_kn5(kn5: Kn5, look: EdgeLook) -> Kn5:
    """`kn5` with its barrier meshes re-materialled; `kn5` itself when it has none."""
    editor = {m.name: i for i, m in enumerate(kn5.materials) if m.name in POLISHED_PARTS}
    if not editor or not _has_detail(kn5.root, set(editor.values())):
        return kn5
    registry = _Registry(kn5, look)
    root = _polish_node(kn5.root, editor, registry)
    return replace(kn5, root=root, materials=registry.materials, textures=registry.textures)


def _has_detail(node: Node, editor_ids: set[int]) -> bool:
    """Whether any barrier mesh under `node` uses one of the editor materials."""
    mesh = node.mesh
    if mesh is not None and node.name.startswith(DETAIL_PREFIX) and mesh.material_id in editor_ids:
        return True
    return any(_has_detail(child, editor_ids) for child in node.children)


class _Registry:
    """The kn5's materials and textures, growing as polished ones are first needed."""

    def __init__(self, kn5: Kn5, look: EdgeLook) -> None:
        """Starts from the kn5's own lists; an existing polished record is reused."""
        self.look = look
        self.materials: tuple[Material, ...] = kn5.materials
        self.textures: tuple[Texture, ...] = kn5.textures

    def material_id(self, name: str) -> int:
        """The index of polished material `name`, appended with its textures if new."""
        for index, material in enumerate(self.materials):
            if material.name == name:
                return index
        if name.startswith(URETHANE_PREFIX):
            variant = name.removeprefix(URETHANE_PREFIX)
            material, textures = urethane_material(variant), [urethane_texture(variant)]
        else:
            material, textures = edge_material(self.look, name), edge_textures(self.look, [name])
        have = {t.name for t in self.textures}
        self.textures += tuple(t for t in textures if t.name not in have)
        self.materials += (material,)
        return len(self.materials) - 1


def _polish_node(node: Node, editor: dict[str, int], registry: _Registry) -> Node:
    """`node`'s tree with each barrier mesh replaced by its polished parts."""
    children: list[Node] = []
    for child in node.children:
        polished = _polish_node(child, editor, registry)
        children.extend(_split_barrier(polished, editor, registry))
    return replace(node, children=tuple(children))


def _split_barrier(node: Node, editor: dict[str, int], registry: _Registry) -> list[Node]:
    """A barrier mesh node as one node per polished part; any other node as it is."""
    mesh = node.mesh
    names = {i: n for n, i in editor.items()}
    if mesh is None or not node.name.startswith(DETAIL_PREFIX) or mesh.material_id not in names:
        return [node]
    nodes: list[Node] = []
    triangles = mesh.indices.reshape(-1, 3).astype(np.int64)
    v = mesh.vertices[triangles][:, :, 7].mean(axis=1)
    for number, part in enumerate(POLISHED_PARTS[names[mesh.material_id]]):
        chosen = triangles[_in_band(v, part.band)]
        if len(chosen) == 0:
            continue
        part_mesh = _part_mesh(mesh, chosen, part, registry)
        name = node.name if not nodes else node.name + PART_SUFFIX.format(number)
        nodes.append(replace(node, name=name, mesh=part_mesh, raw=b""))
    return nodes


def _in_band(v: np.ndarray, band: tuple[float, float] | None) -> np.ndarray:
    """Which of the triangle texture heights `v` fall in `band` (all when None)."""
    if band is None:
        return np.ones(len(v), dtype=bool)
    return (v >= band[0]) & (v < band[1])


def _part_mesh(mesh: Mesh, triangles: np.ndarray, part: Part, registry: _Registry) -> Mesh:
    """The mesh of just `triangles`, on `part`'s material, boxed UVs if the part asks."""
    used, inverse = np.unique(triangles, return_inverse=True)
    vertices = mesh.vertices[used].copy()
    indices = inverse.reshape(-1, 3)
    if part.boxed:
        scale = 1.0 / tile_m(registry.look, part.material)
        _box_project(vertices, indices, scale)
    return replace(
        mesh,
        vertices=vertices,
        indices=indices.reshape(-1).astype(np.uint16),
        material_id=registry.material_id(part.material),
    )


def _box_project(vertices: np.ndarray, indices: np.ndarray, per_metre: float) -> None:
    """Rewrites the UVs (and tangents) in place: planar from the side each vertex faces.

    A vertex facing up reads the texture along x and z, one facing mostly along x
    along z and up, otherwise along x and up. `per_metre` is repeats a metre.
    """
    position, normal = vertices[:, 0:3], vertices[:, NORMAL_COLUMNS]
    up = np.abs(normal[:, 1]) > np.maximum(np.abs(normal[:, 0]), np.abs(normal[:, 2]))
    along_z = ~up & (np.abs(normal[:, 0]) > np.abs(normal[:, 2]))
    u = np.where(along_z, position[:, 2], position[:, 0])
    v = np.where(up, position[:, 2], position[:, 1])
    uvs = np.stack([u, v], axis=1) * per_metre
    vertices[:, UV_COLUMNS] = uvs
    vertices[:, TANGENT_COLUMNS] = vertex_tangents(
        position.astype(np.float64), uvs.astype(np.float64), normal.astype(np.float64), indices
    )


__all__ = ["with_polished_barriers"]
