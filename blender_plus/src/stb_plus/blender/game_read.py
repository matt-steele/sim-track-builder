"""Reading the Game collection back into the kn5 files the package is written from.

The mirror of `game.realise_game`: each child collection of Game is one kn5, its
textures the packed images that list it (`game_images.served`) and its materials the
Blender materials recorded for that file, in their recorded order, and its node tree
the objects' parents. What Blender holds is what is exported: a mesh's vertices,
triangles and point attributes from the mesh itself (a lent scene mesh's faces cut into
fans, `game_meshes`), its material from the object's slot.
"""

from __future__ import annotations

from collections.abc import Hashable
from dataclasses import replace

import bpy
import numpy as np

from stb_plus.blender.game import ATTRIBUTES, GAME, TRIANGLE
from stb_plus.blender.game_images import served
from stb_plus.blender.game_meshes import (
    BLENDER_FRAME,
    FRAME_KEY,
    fan_corners,
    kn5_frame,
    mesh_corners,
)
from stb_plus.core import Kn5, Mesh, Node
from stb_plus.scene import (
    RECORD_KEY,
    TAGS_KEY,
    ac_name,
    joined_vertices,
    material_from_record,
    mesh_from_record,
    node_from_record,
    tags_from_record,
    texture_from_record,
    tree,
)

POINT_WIDTH = {"normal": 3, "uv": 2, "tangent": 3}
"""Floats per vertex in each point attribute."""


def game_models() -> list[tuple[str, Kn5]]:
    """(models.ini file, kn5) for every kn5 in Game, in their recorded order.

    Raises LookupError when the scene has no Game collection, ValueError when a kn5
    in it cannot be read back (a missing attribute, a face that is not a triangle).
    """
    game = bpy.data.collections.get(GAME)
    if game is None:
        raise LookupError(f"the scene has no {GAME} collection to export")
    stray = [part.name for part in game.children if RECORD_KEY not in part]
    if stray:
        raise ValueError(f"collections {stray} in {GAME} have no kn5 record")
    parts = sorted(game.children, key=lambda part: int(part[RECORD_KEY]["order"]))
    return [_model(part) for part in parts]


def _records(blocks: bpy.types.bpy_prop_collection, file: str) -> list[bpy.types.ID]:
    """The datablocks recorded for kn5 `file`, in their recorded order."""
    mine = [b for b in blocks if RECORD_KEY in b and b[RECORD_KEY]["model"] == file]
    return sorted(mine, key=lambda block: int(block[RECORD_KEY]["index"]))


def _model(part: bpy.types.Collection) -> tuple[str, Kn5]:
    """The kn5 one child collection of Game holds."""
    # Step 1: the header, the textures' packed bytes and the materials.
    record = part[RECORD_KEY].to_dict()
    file = str(record["file"])
    served_textures = sorted(served(file), key=lambda entry: entry[0])
    textures = tuple(
        texture_from_record(record, bytes(image.packed_file.data))
        for _, record, image in served_textures
    )
    blocks = _records(bpy.data.materials, file)
    materials = tuple(material_from_record(block[RECORD_KEY].to_dict()) for block in blocks)
    # Step 2: the tree, from each object's record and its parent.
    index = {block.name: at for at, block in enumerate(blocks)}
    entries: list[tuple[Hashable, Hashable | None, int, Node]] = []
    for obj in part.objects:
        if RECORD_KEY not in obj:
            raise ValueError(f"object {obj.name!r} in {part.name!r} has no kn5 record")
        head = obj[RECORD_KEY].to_dict()
        mesh = _mesh(obj, head, index) if obj.type == "MESH" else None
        parent = obj.parent.name if obj.parent is not None else None
        entries.append((obj.name, parent, int(head["order"]), _named(obj, head, mesh)))
    extra = record.get("extra")
    root = tree(entries)
    return file, Kn5(int(record["version"]), extra, textures, materials, root)


def _named(obj: bpy.types.Object, head: dict[str, object], mesh: Mesh | None) -> Node:
    """The kn5 node of an object, named from its tags (its record's name when it has none)."""
    node = node_from_record(head, mesh)
    if TAGS_KEY not in obj:
        return node
    # why: the AC name derives from the tags, so retagging an object renames its node.
    return replace(node, name=ac_name(tags_from_record(obj[TAGS_KEY].to_dict())))


def _mesh(obj: bpy.types.Object, head: dict[str, object], index: dict[str, int]) -> Mesh:
    """The kn5 mesh of a mesh object: its vertices, triangles, attributes and material."""
    data = obj.data
    lent = data.get(FRAME_KEY) == BLENDER_FRAME
    # Step 1: triangles, as the kn5 holds them; a lent scene mesh's faces cut into fans.
    totals, indices = mesh_corners(data)
    if lent and np.any(totals != TRIANGLE):
        indices = fan_corners(totals, indices)
    elif np.any(totals != TRIANGLE):
        raise ValueError(f"mesh {obj.name!r} has faces that are not triangles")
    # Step 2: positions from the mesh, the other parts from their point attributes.
    count = len(data.vertices)
    parts = {"position": np.empty(count * 3, dtype=np.float32)}
    data.vertices.foreach_get("co", parts["position"])
    for part, name in ATTRIBUTES.items():
        attribute = data.attributes.get(name)
        if attribute is None or attribute.domain != "POINT":
            raise ValueError(f"mesh {obj.name!r} has no point attribute {name}")
        parts[part] = np.empty(count * POINT_WIDTH[part], dtype=np.float32)
        attribute.data.foreach_get("vector", parts[part])
    shaped = {part: values.reshape(count, -1) for part, values in parts.items()}
    if lent:
        shaped["position"] = kn5_frame(shaped["position"])
    # Step 3: the material from the object's first slot (a lent mesh's is the object's).
    material = obj.material_slots[0].material if len(obj.material_slots) else None
    if material is None or material.name not in index:
        raise ValueError(f"mesh {obj.name!r} has no material of its kn5")
    record = dict(head["mesh"])  # type: ignore[call-overload]  why: an ID property dict
    return mesh_from_record(record, joined_vertices(shaped), indices, index[material.name])
