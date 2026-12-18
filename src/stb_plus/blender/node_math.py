"""Small helpers for building Geometry Nodes groups from code: math nodes and contracts.

Each helper adds one node to a tree and returns the output socket to link on, taking
numbers or sockets for its inputs, so a group's graph reads as the expression it is.
`new_inputs` and `group_inputs` turn a node-group contract (`bake.GroupInput`: name,
kind, range, default) into a group's interface and back, for the contract checks.
"""

from __future__ import annotations

from typing import Any

import bpy

from stb_plus.bake import GroupInput

Socket = Any
"""A node socket, or a number for an unlinked input."""
SOCKETS = {
    "GEOMETRY": "NodeSocketGeometry",
    "COLLECTION": "NodeSocketCollection",
    "INT": "NodeSocketInt",
    "VALUE": "NodeSocketFloat",
}
"""Blender socket type of each contract kind."""
KINDS = {value: key for key, value in SOCKETS.items()}
"""Contract kind of each Blender socket type."""
UNRANGED = ("GEOMETRY", "COLLECTION")
"""Contract kinds that carry no range or default."""
FLOAT_DIGITS = 6
"""Decimals a socket's float values are read back to (they are stored in single precision)."""


def math_node(tree: bpy.types.NodeTree, operation: str, *values: Socket) -> Socket:
    """The output of a math node doing `operation` on `values` (sockets or numbers)."""
    node = tree.nodes.new("ShaderNodeMath")
    node.operation = operation
    _feed(tree, node, values)
    return node.outputs["Value"]


def vector_math(tree: bpy.types.NodeTree, operation: str, *values: Socket) -> Socket:
    """The vector (or, for `DOT_PRODUCT` and `LENGTH`, value) output of a vector math node.

    A number feeds the `Scale` input of `SCALE`; vectors are given as sockets or tuples.
    """
    node = tree.nodes.new("ShaderNodeVectorMath")
    node.operation = operation
    inputs = [s for s in node.inputs if s.enabled]
    # Step 1: each value into the next enabled input, linked or set.
    for socket, value in zip(inputs, values, strict=False):
        if isinstance(value, (int, float, tuple)):
            socket.default_value = value
        else:
            tree.links.new(value, socket)
    scalar = operation in ("DOT_PRODUCT", "LENGTH", "DISTANCE")
    return node.outputs["Value" if scalar else "Vector"]


def combine(tree: bpy.types.NodeTree, x: Socket, y: Socket, z: Socket) -> Socket:
    """A vector from three values (sockets or numbers)."""
    node = tree.nodes.new("ShaderNodeCombineXYZ")
    _feed(tree, node, (x, y, z))
    return node.outputs["Vector"]


def separate(tree: bpy.types.NodeTree, vector: Socket) -> tuple[Socket, Socket, Socket]:
    """A vector's x, y and z outputs."""
    node = tree.nodes.new("ShaderNodeSeparateXYZ")
    tree.links.new(vector, node.inputs["Vector"])
    return node.outputs["X"], node.outputs["Y"], node.outputs["Z"]


def switch(
    tree: bpy.types.NodeTree, kind: str, test: Socket, branches: tuple[Socket, Socket]
) -> Socket:
    """`branches[1]` where `test` holds, else `branches[0]`; `kind` is the input type (VECTOR)."""
    node = tree.nodes.new("GeometryNodeSwitch")
    node.input_type = kind
    _feed(tree, node, (test, *branches))
    return node.outputs["Output"]


def named(tree: bpy.types.NodeTree, kind: str, name: str) -> Socket:
    """The attribute `name` of type `kind` as a field."""
    node = tree.nodes.new("GeometryNodeInputNamedAttribute")
    node.data_type = kind
    node.inputs["Name"].default_value = name
    return node.outputs["Attribute"]


def store(
    tree: bpy.types.NodeTree,
    geometry: Socket,
    field: tuple[str, str, Socket],
    domain: str = "POINT",
) -> Socket:
    """`geometry` with the attribute `field` (name, type, value) stored on `domain`."""
    node = tree.nodes.new("GeometryNodeStoreNamedAttribute")
    node.data_type, node.domain = field[1], domain
    node.inputs["Name"].default_value = field[0]
    tree.links.new(geometry, node.inputs["Geometry"])
    _feed_one(tree, node.inputs["Value"], field[2])
    return node.outputs["Geometry"]


def sample(
    tree: bpy.types.NodeTree, geometry: Socket, field: tuple[str, Socket], index: Socket
) -> Socket:
    """The point field `field` (type, value) of `geometry` at point `index`."""
    node = tree.nodes.new("GeometryNodeSampleIndex")
    node.data_type, node.domain = field[0], "POINT"
    tree.links.new(geometry, node.inputs["Geometry"])
    tree.links.new(field[1], node.inputs["Value"])
    _feed_one(tree, node.inputs["Index"], index)
    return node.outputs["Value"]


def index_switch(
    tree: bpy.types.NodeTree, kind: str, index: Socket, values: list[Socket]
) -> Socket:
    """`values[index]` (sockets or numbers) from an index switch of type `kind`."""
    node = tree.nodes.new("GeometryNodeIndexSwitch")
    node.data_type = kind
    # why: a new switch has two items; add one per further value.
    for _ in range(len(values) - 2):
        node.index_switch_items.new()
    _feed(tree, node, (index, *values))
    return node.outputs["Output"]


def new_inputs(tree: bpy.types.NodeTree, contract: tuple[GroupInput, ...]) -> None:
    """Adds `contract`'s inputs to the group `tree`, with their ranges and defaults."""
    for item in contract:
        socket = tree.interface.new_socket(
            item.name, in_out="INPUT", socket_type=SOCKETS[item.kind]
        )
        if item.default:
            # why: an int socket refuses floats; its own type converts each value.
            cast = type(socket.default_value)
            socket.default_value = cast(item.default[0])
            socket.min_value, socket.max_value = cast(item.low), cast(item.high)


def group_inputs(tree: bpy.types.NodeTree) -> tuple[GroupInput, ...]:
    """The inputs a node group has, in the contract's terms (for the contract check)."""
    found = []
    for item in tree.interface.items_tree:
        if item.item_type != "SOCKET" or item.in_out != "INPUT":
            continue
        kind = KINDS.get(item.socket_type, item.socket_type)
        if kind in UNRANGED:
            found.append(GroupInput(item.name, kind, 0.0, 0.0, ()))
            continue
        # why: Blender keeps float sockets in single precision (0.01 reads 0.00999...).
        low, high, default = (
            round(float(x), FLOAT_DIGITS)
            for x in (item.min_value, item.max_value, item.default_value)
        )
        found.append(GroupInput(item.name, kind, low, high, (default,)))
    return tuple(found)


def set_inputs(modifier: bpy.types.Modifier, values: dict[str, Any]) -> None:
    """Sets a nodes modifier's group inputs by name, each cast to its socket's type."""
    by_name = {
        i.name: i for i in modifier.node_group.interface.items_tree if i.item_type == "SOCKET"
    }
    for name, given in values.items():
        item = by_name[name]
        default = getattr(item, "default_value", None)
        # why: an int socket refuses floats; a collection socket takes the datablock as is.
        cast = type(default)(given) if isinstance(default, (bool, int, float)) else given
        getattr(modifier.properties.inputs, item.identifier).value = cast


def _feed_one(tree: bpy.types.NodeTree, socket: Socket, value: Socket) -> None:
    """Links `value` into `socket`, or sets it when `value` is a number or a tuple."""
    if isinstance(value, (int, float, bool, tuple)):
        socket.default_value = value
    else:
        tree.links.new(value, socket)


def _feed(tree: bpy.types.NodeTree, node: bpy.types.Node, values: tuple[Socket, ...]) -> None:
    """Links or sets `node`'s first inputs to `values` in order."""
    for index, value in enumerate(values):
        _feed_one(tree, node.inputs[index], value)
