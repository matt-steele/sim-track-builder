"""Small helpers for building the road's shader node groups from their contracts.

A `Graph` wraps a node tree and adds math, vector math, mixes and links in one call
each, taking either a socket or a plain number for every operand, so the road's
groups (`road_groups`) read like the numpy they mirror (`stb_plus.surface.compose`).
`new_group` builds an empty group with its contract's inputs and outputs, and
`read_contract` reads one back for `stb_plus.surface.group_problems`.
"""

from __future__ import annotations

from typing import Any

import bpy

from stb_plus.bake import GroupInput
from stb_plus.surface import GroupContract

SOCKET_TYPES = {"RGBA": "NodeSocketColor", "VALUE": "NodeSocketFloat", "VECTOR": "NodeSocketVector"}
"""Blender's interface socket type of each contract kind."""
KINDS = {value: key for key, value in SOCKET_TYPES.items()}
"""The contract kind of each interface socket type."""

Operand = Any
"""A socket or a plain number (or a tuple for a colour or vector)."""


class Graph:
    """A node tree with one-call helpers; each returns the new node's main output socket."""

    def __init__(self, tree: bpy.types.NodeTree) -> None:
        """Wraps `tree`."""
        self.tree = tree

    def feed(self, value: Operand, socket: bpy.types.NodeSocket) -> None:
        """Links `value` into `socket` when it is a socket, else sets it as the default."""
        if isinstance(value, bpy.types.NodeSocket):
            self.tree.links.new(value, socket)
        else:
            socket.default_value = value

    def node(self, kind: str, **settings: Any) -> bpy.types.Node:
        """A new node of `kind` with `settings` set on it."""
        node = self.tree.nodes.new(kind)
        for name, value in settings.items():
            setattr(node, name, value)
        return node

    def math(self, operation: str, *operands: Operand, clamp: bool = False) -> bpy.types.NodeSocket:
        """A Math node of `operation` on up to three operands."""
        node = self.node("ShaderNodeMath", operation=operation, use_clamp=clamp)
        for socket, value in zip(node.inputs, operands, strict=False):
            self.feed(value, socket)
        return node.outputs["Value"]

    def vector(self, operation: str, a: Operand, b: Operand) -> bpy.types.NodeSocket:
        """A Vector Math node of `operation`; SCALE takes `b` as its scale."""
        node = self.node("ShaderNodeVectorMath", operation=operation)
        self.feed(a, node.inputs[0])
        self.feed(b, node.inputs["Scale"] if operation == "SCALE" else node.inputs[1])
        return node.outputs["Vector"]

    def mix(
        self, factor: Operand, a: Operand, b: Operand, kind: str = "RGBA"
    ) -> bpy.types.NodeSocket:
        """`a` towards `b` by `factor` (a Mix node of data type `kind`: RGBA or FLOAT)."""
        node = self.node("ShaderNodeMix", data_type=kind)
        sockets = [s for s in node.inputs if s.enabled]
        names = {"A": None, "B": None, "Factor": None}
        for socket in sockets:
            if socket.name in names and names[socket.name] is None:
                names[socket.name] = socket
        self.feed(factor, names["Factor"])
        self.feed(a, names["A"])
        self.feed(b, names["B"])
        return next(s for s in node.outputs if s.enabled)

    def combine(self, red: Operand, green: Operand, blue: Operand) -> bpy.types.NodeSocket:
        """A colour from three values (Combine Color, RGB)."""
        node = self.node("ShaderNodeCombineColor")
        for socket, value in zip(node.inputs, (red, green, blue), strict=True):
            self.feed(value, socket)
        return node.outputs["Color"]

    def split(self, colour: Operand) -> tuple[bpy.types.NodeSocket, ...]:
        """The red, green and blue of a colour (Separate Color, RGB)."""
        node = self.node("ShaderNodeSeparateColor")
        self.feed(colour, node.inputs["Color"])
        return node.outputs["Red"], node.outputs["Green"], node.outputs["Blue"]

    def group(self, tree: bpy.types.NodeTree) -> bpy.types.Node:
        """A group node using `tree`."""
        node = self.node("ShaderNodeGroup")
        node.node_tree = tree
        return node


def new_group(name: str, contract: GroupContract) -> tuple[Graph, dict[str, Any], Any]:
    """A new shader group `name` built to `contract`: its graph, inputs by name, output node.

    An older group of that name is replaced.
    """
    old = bpy.data.node_groups.get(name)
    if old is not None:
        bpy.data.node_groups.remove(old)
    tree = bpy.data.node_groups.new(name, "ShaderNodeTree")
    for item in contract.inputs:
        socket = tree.interface.new_socket(
            item.name, in_out="INPUT", socket_type=SOCKET_TYPES[item.kind]
        )
        socket.default_value = item.default if item.kind != "VALUE" else item.default[0]
        if item.kind == "VALUE":
            socket.min_value, socket.max_value = item.low, item.high
    for output, kind in contract.outputs:
        tree.interface.new_socket(output, in_out="OUTPUT", socket_type=SOCKET_TYPES[kind])
    inputs, outputs = tree.nodes.new("NodeGroupInput"), tree.nodes.new("NodeGroupOutput")
    return Graph(tree), {s.name: s for s in inputs.outputs if s.name}, outputs


def read_contract(tree: bpy.types.NodeTree) -> GroupContract:
    """The inputs and outputs a group really has, as a contract."""
    inputs, outputs = [], []
    for item in tree.interface.items_tree:
        if item.item_type != "SOCKET":
            continue
        kind = KINDS[item.socket_type]
        if item.in_out == "OUTPUT":
            outputs.append((item.name, kind))
        elif kind == "VALUE":
            default = (round(float(item.default_value), 6),)
            low, high = round(item.min_value, 6), round(item.max_value, 6)
            inputs.append(GroupInput(item.name, kind, low, high, default))
        else:
            default = tuple(round(float(v), 6) for v in item.default_value)
            low, high = 0.0, 1.0
            inputs.append(GroupInput(item.name, kind, low, high, default))
    return GroupContract(tuple(inputs), tuple(outputs))
