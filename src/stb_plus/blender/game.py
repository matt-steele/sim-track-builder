"""The Game collection: every kn5 the build exports, realised in the scene without loss.

`realise_game` puts each kn5 under its own child collection of Game: textures as
images packed with their exact bytes, materials as Blender materials, nodes as empties
and mesh objects parented as in the kn5. Each datablock keeps its kn5 record
(`stb_plus.scene`) in its `kn5` ID property; mesh positions are the mesh's vertices,
normals, UVs and tangents float32 point attributes. `game_read.game_models` reads them
back, so the package is written from the scene (Blender-first plan, slice 1).
"""

from __future__ import annotations

from collections.abc import Sequence

import bpy
import numpy as np
from mathutils import Matrix

from stb_plus.blender.objects import collection
from stb_plus.build import to_blender
from stb_plus.core import Kn5, Mesh, Node, Texture
from stb_plus.scene import (
    RECORD_KEY,
    flat_nodes,
    material_record,
    mesh_record,
    model_record,
    node_record,
    split_vertices,
    texture_record,
)

GAME = "Game"
"""The collection the package is exported from."""
ATTRIBUTES = {"normal": "kn5_normal", "uv": "kn5_uv", "tangent": "kn5_tangent"}
"""Point attributes holding each vertex part beyond its position."""
ATTRIBUTE_TYPES = {"normal": "FLOAT_VECTOR", "uv": "FLOAT2", "tangent": "FLOAT_VECTOR"}
"""Blender attribute type of each part."""
UV_MAP = "UVMap"
"""Face-corner UV layer copied from the kn5 UVs, for drawing only."""
TRIANGLE = 3
"""Corners per kn5 face."""


def realise_game(models: Sequence[tuple[str, Kn5]]) -> bpy.types.Collection:
    """Replaces the Game collection with `models` ((models.ini file, kn5) pairs, in order).

    Raises ValueError for a mesh whose index count is not a whole number of triangles.
    """
    # Step 1: an empty Game, hidden: the generated objects are what people look at.
    game = clear_game()
    game.hide_render = True
    game.hide_viewport = True
    # Step 2: one child collection per kn5, holding its images, materials and nodes.
    for order, (file, kn5) in enumerate(models):
        part = collection(f"{GAME}: {file}", game)
        part[RECORD_KEY] = model_record(file, order, kn5.version, kn5.extra)
        for index, texture in enumerate(kn5.textures):
            _image(texture, file, index)
        materials = []
        for index, material in enumerate(kn5.materials):
            block = bpy.data.materials.new(f"{file}: {material.name}")
            block[RECORD_KEY] = material_record(material, file, index)
            block.use_fake_user = True
            materials.append(block)
        _nodes(kn5.root, materials, part)
    return game


def clear_game() -> bpy.types.Collection:
    """The Game collection, emptied of an earlier run's collections, objects and data."""
    game = collection(GAME)
    for part in list(game.children):
        for obj in list(part.objects):
            data = obj.data
            bpy.data.objects.remove(obj)
            if isinstance(data, bpy.types.Mesh) and data.users == 0:
                bpy.data.meshes.remove(data)
        bpy.data.collections.remove(part)
    for blocks in (bpy.data.images, bpy.data.materials):
        for block in [block for block in blocks if RECORD_KEY in block]:
            blocks.remove(block)
    return game


def _image(texture: Texture, model: str, index: int) -> bpy.types.Image:
    """An image packed with the texture's exact bytes, its record under `kn5`."""
    image = bpy.data.images.new(f"{model}: {texture.name}", 1, 1)
    image.pack(data=texture.data, data_len=len(texture.data))
    image[RECORD_KEY] = texture_record(texture, model, index)
    # why: a texture no material draws with has no user, and Blender saves no orphans.
    image.use_fake_user = True
    return image


def _nodes(root: Node, materials: list[bpy.types.Material], part: bpy.types.Collection) -> None:
    """Every node of the tree as an object in `part`, parented as in the kn5."""
    made: list[bpy.types.Object] = []
    for flat in flat_nodes(root):
        node = flat.node
        data = None if node.mesh is None else _mesh(node, materials)
        obj = bpy.data.objects.new(node.name or "kn5_node", data)
        obj[RECORD_KEY] = node_record(node, flat.order) | _mesh_extra(node.mesh)
        part.objects.link(obj)
        if flat.parent is not None:
            obj.parent = made[flat.parent]
        obj.matrix_basis = _shown_matrix(node, flat.parent is None)
        made.append(obj)


def _mesh_extra(mesh: Mesh | None) -> dict[str, object]:
    """The mesh part of a node's record (empty for a dummy)."""
    return {} if mesh is None else {"mesh": mesh_record(mesh)}


def _shown_matrix(node: Node, is_root: bool) -> Matrix:
    """The transform shown in Blender: the dummy's (row vectors, so transposed).

    The root also turns the kn5 frame (Y up) into Blender's (Z up). Display only: the
    exported matrix is the record's.
    """
    local = np.eye(4) if node.matrix is None else np.asarray(node.matrix, dtype=np.float64)
    if is_root:
        turn = np.eye(4)
        turn[:3, :3] = to_blender(np.eye(3))
        local = local @ turn
    return Matrix(local.T.tolist())


def _mesh(node: Node, materials: list[bpy.types.Material]) -> bpy.types.Mesh:
    """A Blender mesh holding the kn5 mesh exactly: vertices, triangles and point attributes."""
    mesh = node.mesh
    assert mesh is not None  # why: only called for mesh nodes
    if len(mesh.indices) % TRIANGLE:
        raise ValueError(f"mesh {node.name!r} has {len(mesh.indices)} indices, not triangles")
    parts = split_vertices(mesh.vertices)
    faces = np.asarray(mesh.indices, dtype=np.int32)
    if len(faces) and not 0 <= int(faces.min()) <= int(faces.max()) < len(parts["position"]):
        raise ValueError(f"mesh {node.name!r} has an index outside its vertices")
    data = bpy.data.meshes.new(node.name or "kn5_mesh")
    # Step 1: vertices and triangles in bulk, never validated (that would drop faces).
    data.vertices.add(len(parts["position"]))
    data.vertices.foreach_set("co", parts["position"].ravel())
    data.loops.add(len(faces))
    data.loops.foreach_set("vertex_index", faces)
    count = len(faces) // TRIANGLE
    data.polygons.add(count)
    data.polygons.foreach_set("loop_start", np.arange(0, len(faces), TRIANGLE, dtype=np.int32))
    data.polygons.foreach_set("loop_total", np.full(count, TRIANGLE, dtype=np.int32))
    data.update(calc_edges=True)
    # Step 2: the other vertex parts exactly, a UV map to draw with, and the material.
    for part, name in ATTRIBUTES.items():
        attribute = data.attributes.new(name, ATTRIBUTE_TYPES[part], "POINT")
        attribute.data.foreach_set("vector", parts[part].ravel())
    uv = data.uv_layers.new(name=UV_MAP)
    uv.data.foreach_set("uv", parts["uv"][faces].ravel())
    data.materials.append(materials[mesh.material_id])
    return data
