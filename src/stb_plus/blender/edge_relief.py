"""The edges' relief node group and the bake tiles that use it (Matt's bake rule).

`relief_group` builds the Geometry Nodes group `RELIEF_GROUP` to its contract
(`stb_plus.build.edge_detail`): subdivide the tile, then move every point along its
normal by seams, flutes and grain, all functions of the UVs that repeat per tile.
`add_relief_tiles` puts, for each edge material in use with relief values, a flat
low tile (one texture tile, UVs 0 to 1) and its high twin (the same quad through the
group, drawn with the material's pack normal map so the pack's grain is kept) in the
`TILES` collection, and tags the low one for the bake step's high-to-low bake. The
baked map becomes the material's `txNormal` in the kn5 (`bake.with_normals`).
"""

from __future__ import annotations

import math
from typing import Any

import bpy
import numpy as np

from stb_plus.bake import GroupInput
from stb_plus.blender.bake_stage import MATERIAL_TAG, tag_low
from stb_plus.blender.edges import material_for, pack_image
from stb_plus.blender.objects import UV_LAYER, collection
from stb_plus.build import (
    EDGE_MATERIALS,
    RELIEF_CONTRACT,
    RELIEF_GROUP,
    EdgeDetail,
    EdgeLook,
    edge_tile_m,
)

TILES = "STB edge relief tiles"
"""Collection of the bake tiles; nothing in it reaches the kn5."""
TILE_DEPTH_M = -10000.0
"""Height the tiles sit at, far below any track, so they cast nothing on the road's bakes."""
TILE_GAP_M = 10.0
"""Space between neighbouring tiles, metres."""
SOCKETS = {"GEOMETRY": "NodeSocketGeometry", "INT": "NodeSocketInt", "VALUE": "NodeSocketFloat"}
"""Blender socket type of each contract kind."""
KINDS = {value: key for key, value in SOCKETS.items()}
"""Contract kind of each Blender socket type."""
GRAIN_DETAIL = 4.0
"""Octaves of the grain noise."""
TAU = 2.0 * math.pi
FLOAT_DIGITS = 6
"""Decimals a socket's float values are read back to (they are stored in single precision)."""

Socket = Any
"""A node socket, or a number for an unlinked input."""


def relief_group() -> bpy.types.NodeTree:
    """The relief group, built to `RELIEF_CONTRACT` the first time it is asked for."""
    found = bpy.data.node_groups.get(RELIEF_GROUP)
    if found is not None:
        return found
    tree = bpy.data.node_groups.new(RELIEF_GROUP, "GeometryNodeTree")
    for item in RELIEF_CONTRACT:
        socket = tree.interface.new_socket(
            item.name, in_out="INPUT", socket_type=SOCKETS[item.kind]
        )
        if item.default:
            # why: an int socket refuses floats; its own type converts each value.
            cast = type(socket.default_value)
            socket.default_value = cast(item.default[0])
            socket.min_value, socket.max_value = cast(item.low), cast(item.high)
    tree.interface.new_socket("Geometry", in_out="OUTPUT", socket_type=SOCKETS["GEOMETRY"])
    _relief_nodes(tree)
    return tree


def _relief_nodes(tree: bpy.types.NodeTree) -> None:
    """Subdivide, sum the relief from the UVs, move each point along its normal."""
    nodes, links = tree.nodes, tree.links
    given = nodes.new("NodeGroupInput").outputs
    # Step 1: the tile, subdivided to the asked level.
    subdivide = nodes.new("GeometryNodeSubdivideMesh")
    links.new(given["Geometry"], subdivide.inputs["Mesh"])
    links.new(given["Level"], subdivide.inputs["Level"])
    # Step 2: the UVs (one unit per texture tile) as u and v.
    uv = nodes.new("GeometryNodeInputNamedAttribute")
    uv.data_type = "FLOAT_VECTOR"
    uv.inputs["Name"].default_value = UV_LAYER
    split = nodes.new("ShaderNodeSeparateXYZ")
    links.new(uv.outputs["Attribute"], split.inputs["Vector"])
    u, v = split.outputs["X"], split.outputs["Y"]
    # Step 3: seams sink, flutes and grain lift and sink.
    seams = _math(
        tree, "MAXIMUM", _seam(tree, u, given["Seams U"]), _seam(tree, v, given["Seams V"])
    )
    sunk = _math(tree, "MULTIPLY", seams, _math(tree, "MULTIPLY", given["Seam Depth"], -1.0))
    flutes = _math(
        tree,
        "ADD",
        _flute(tree, u, given["Flutes U"], given["Flute Depth U"]),
        _flute(tree, v, given["Flutes V"], given["Flute Depth V"]),
    )
    height = _math(tree, "ADD", _math(tree, "ADD", sunk, flutes), _grain(tree, (u, v), given))
    # Step 4: each point moved along its normal by the height.
    normal = nodes.new("GeometryNodeInputNormal")
    offset = nodes.new("ShaderNodeVectorMath")
    offset.operation = "SCALE"
    links.new(normal.outputs["Normal"], offset.inputs[0])
    links.new(height, offset.inputs["Scale"])
    move = nodes.new("GeometryNodeSetPosition")
    links.new(subdivide.outputs["Mesh"], move.inputs["Geometry"])
    links.new(offset.outputs["Vector"], move.inputs["Offset"])
    links.new(move.outputs["Geometry"], nodes.new("NodeGroupOutput").inputs["Geometry"])


def _math(tree: bpy.types.NodeTree, operation: str, *values: Socket) -> Socket:
    """The output of a math node doing `operation` on `values` (sockets or numbers)."""
    node = tree.nodes.new("ShaderNodeMath")
    node.operation = operation
    for index, value in enumerate(values):
        if isinstance(value, (int, float)):
            node.inputs[index].default_value = float(value)
        else:
            tree.links.new(value, node.inputs[index])
    return node.outputs["Value"]


def _seam(tree: bpy.types.NodeTree, x: Socket, count: Socket) -> Socket:
    """1 on the `count` whole-number lines across a tile along `x`, easing to 0 at the width.

    0 everywhere when `count` is 0.
    """
    # Step 1: distance to the nearest line, in tiles: |fract(x n + 1/2) - 1/2| / n.
    wrapped = _math(tree, "FRACT", _math(tree, "MULTIPLY_ADD", x, count, 0.5))
    centred = _math(tree, "ABSOLUTE", _math(tree, "SUBTRACT", wrapped, 0.5))
    distance = _math(tree, "DIVIDE", centred, _math(tree, "MAXIMUM", count, 1.0))
    # Step 2: a smooth groove of the given width, off when there are no seams.
    groove = tree.nodes.new("ShaderNodeMapRange")
    groove.interpolation_type = "SMOOTHSTEP"
    tree.links.new(distance, groove.inputs["Value"])
    tree.links.new(tree.nodes["Group Input"].outputs["Seam Width"], groove.inputs["From Max"])
    groove.inputs["To Min"].default_value, groove.inputs["To Max"].default_value = 1.0, 0.0
    return _math(tree, "MULTIPLY", groove.outputs["Result"], _math(tree, "MINIMUM", count, 1.0))


def _flute(tree: bpy.types.NodeTree, x: Socket, count: Socket, depth: Socket) -> Socket:
    """Cosine ridges, `count` per tile along `x`, from 0 up to `depth`."""
    phase = _math(tree, "MULTIPLY", _math(tree, "MULTIPLY", x, count), TAU)
    rise = _math(tree, "MULTIPLY", _math(tree, "SUBTRACT", 1.0, _math(tree, "COSINE", phase)), 0.5)
    return _math(tree, "MULTIPLY", rise, depth)


def _grain(tree: bpy.types.NodeTree, uv: tuple[Socket, Socket], given: Any) -> Socket:
    """Noise that repeats per tile: 4D noise on a torus, `Grain Depth` either side of 0."""
    # Step 1: the tile wrapped on a torus of radius scale / 2 pi, so features keep the scale.
    radius = _math(tree, "DIVIDE", given["Grain Scale"], TAU)
    ring = [
        _math(tree, op, _math(tree, "MULTIPLY", x, TAU)) for x in uv for op in ("COSINE", "SINE")
    ]
    point = tree.nodes.new("ShaderNodeCombineXYZ")
    for axis, value in zip("XYZ", ring[:3], strict=True):
        tree.links.new(_math(tree, "MULTIPLY", value, radius), point.inputs[axis])
    noise = tree.nodes.new("ShaderNodeTexNoise")
    noise.noise_dimensions = "4D"
    noise.inputs["Scale"].default_value = 1.0
    noise.inputs["Detail"].default_value = GRAIN_DETAIL
    tree.links.new(point.outputs["Vector"], noise.inputs["Vector"])
    tree.links.new(_math(tree, "MULTIPLY", ring[3], radius), noise.inputs["W"])
    # Step 2: from 0..1 around a half to plus or minus the depth.
    centred = _math(tree, "SUBTRACT", noise.outputs["Factor"], 0.5)
    return _math(tree, "MULTIPLY", centred, _math(tree, "MULTIPLY", given["Grain Depth"], 2.0))


def group_inputs(tree: bpy.types.NodeTree) -> tuple[GroupInput, ...]:
    """The inputs a node group has, in the contract's terms (for the contract check)."""
    found = []
    for item in tree.interface.items_tree:
        if item.item_type != "SOCKET" or item.in_out != "INPUT":
            continue
        kind = KINDS.get(item.socket_type, item.socket_type)
        if kind == "GEOMETRY":
            found.append(GroupInput(item.name, kind, 0.0, 0.0, ()))
            continue
        # why: Blender keeps float sockets in single precision (0.01 reads 0.00999...).
        low, high, default = (
            round(float(x), FLOAT_DIGITS)
            for x in (item.min_value, item.max_value, item.default_value)
        )
        found.append(GroupInput(item.name, kind, low, high, (default,)))
    return tuple(found)


def relief_tile(
    material: str, size_m: float, slot: int, detail: EdgeDetail
) -> list[bpy.types.Object]:
    """The low and high bake tiles of `material`, a texture tile of `size_m` a side.

    The low tile is a flat quad, UVs 0 to 1, tagged as the stand-in of the high one
    (the same quad through the relief group with `material`'s values). `slot` places
    the pair beside the others. The high tile has no material yet; the low one is
    tagged with its kn5 material but not with a side (`tag_low` needs it).
    """
    where = (slot * (size_m + TILE_GAP_M), 0.0, TILE_DEPTH_M)
    low, high = (_quad(f"stb_relief_{material}_{part}", size_m, where) for part in ("low", "high"))
    modifier = high.modifiers.new(RELIEF_GROUP, "NODES")
    modifier.node_group = relief_group()
    by_name = {
        i.name: i for i in modifier.node_group.interface.items_tree if i.item_type == "SOCKET"
    }
    for name, value in detail.values[material].items():
        item = by_name[name]
        getattr(modifier.properties.inputs, item.identifier).value = type(item.default_value)(value)
    low[MATERIAL_TAG] = material
    return [low, high]


def _quad(name: str, size_m: float, where: tuple[float, float, float]) -> bpy.types.Object:
    """A flat square of `size_m` facing up at `where`, UVs 0 to 1, in the tiles' collection."""
    mesh = bpy.data.meshes.new(name)
    corners = [(0.0, 0.0, 0.0), (size_m, 0.0, 0.0), (size_m, size_m, 0.0), (0.0, size_m, 0.0)]
    mesh.from_pydata(corners, [], [(0, 1, 2, 3)])
    uvs = np.array([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], dtype=np.float32)
    mesh.uv_layers.new(name=UV_LAYER).data.foreach_set("uv", uvs.ravel())
    obj = bpy.data.objects.new(name, mesh)
    obj.location = where
    collection(TILES).objects.link(obj)
    return obj


def add_relief_tiles(look: EdgeLook, used: list[str], detail: EdgeDetail) -> list[bpy.types.Object]:
    """The bake tiles of every material in `used` with relief values; the low tiles.

    The high tile draws with the material's pack textures, so its normal map's grain
    is baked along with the relief; the low tile bakes at the pack normal map's side.
    """
    lows = []
    for slot, name in enumerate(m for m in used if m in detail.values):
        low, high = relief_tile(name, edge_tile_m(look, name), slot, detail)
        high.data.materials.append(material_for(name, look))
        normal_role = dict(EDGE_MATERIALS[name].samplers)["txNormal"]
        tag_low(low, [high], detail.reach_m, int(pack_image(look, normal_role).size[0]))
        lows.append(low)
    return lows
