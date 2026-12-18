"""The scatter's Geometry Nodes group, built to its contract (`stb_plus.scatter.NODE_CONTRACT`).

Points in, realised models out: points whose `stb_keep` is at or above `Density`
are dropped, then each remaining point gets its model (`stb_variant`, the index
of a child of the `Models` collection, children in name order), turned by
`stb_yaw` about up and scaled by `stb_scale` times `Scale`, and the instances are
realised into one mesh (custom normals and UVs turn with them).

Built from code until the versioned node-group library exists (the bake's slots
groups do the same); the contract check (`group_inputs`) then reads it from there.
"""

from __future__ import annotations

import bpy

from stb_plus.scatter import KEEP, NODE_CONTRACT, NODE_GROUP, SCALE, VARIANT, YAW, NodeInput


def instances_group() -> bpy.types.NodeTree:
    """The scatter's node group, built on first use (found by name after)."""
    tree = bpy.data.node_groups.get(NODE_GROUP)
    if tree is not None:
        return tree
    tree = bpy.data.node_groups.new(NODE_GROUP, "GeometryNodeTree")
    # Step 1: the interface, to the contract.
    for item in NODE_CONTRACT:
        socket = tree.interface.new_socket(item.name, in_out="INPUT", socket_type=item.socket)
        if item.default is not None:
            socket.default_value = item.default
            socket.min_value, socket.max_value = item.low, item.high
    tree.interface.new_socket("Geometry", in_out="OUTPUT", socket_type="NodeSocketGeometry")
    # Step 2: thin, instance, realise.
    nodes, links = tree.nodes, tree.links
    given, result = nodes.new("NodeGroupInput"), nodes.new("NodeGroupOutput")
    thinned = _thinned(tree, given)
    placed = nodes.new("GeometryNodeInstanceOnPoints")
    placed.inputs["Pick Instance"].default_value = True
    links.new(thinned.outputs["Geometry"], placed.inputs["Points"])
    links.new(_models(tree, given).outputs["Instances"], placed.inputs["Instance"])
    links.new(_attribute(tree, VARIANT, "INT"), placed.inputs["Instance Index"])
    turn = nodes.new("ShaderNodeCombineXYZ")
    links.new(_attribute(tree, YAW, "FLOAT"), turn.inputs["Z"])
    links.new(turn.outputs["Vector"], placed.inputs["Rotation"])
    size = nodes.new("ShaderNodeMath")
    size.operation = "MULTIPLY"
    links.new(_attribute(tree, SCALE, "FLOAT"), size.inputs[0])
    links.new(given.outputs["Scale"], size.inputs[1])
    links.new(size.outputs["Value"], placed.inputs["Scale"])
    real = nodes.new("GeometryNodeRealizeInstances")
    links.new(placed.outputs["Instances"], real.inputs["Geometry"])
    links.new(real.outputs["Geometry"], result.inputs["Geometry"])
    return tree


def group_inputs(tree: bpy.types.NodeTree) -> tuple[NodeInput, ...]:
    """The inputs `tree` has, in the contract's terms (for `node_contract_problems`)."""
    found = []
    for item in tree.interface.items_tree:
        if item.item_type != "SOCKET" or item.in_out != "INPUT":
            continue
        if not hasattr(item, "default_value") or item.socket_type != "NodeSocketFloat":
            found.append(NodeInput(item.name, item.socket_type))
            continue
        # why: Blender keeps 32-bit floats; six places give the contract's numbers back.
        low, high, default = (
            round(v, 6) for v in (item.min_value, item.max_value, item.default_value)
        )
        found.append(NodeInput(item.name, item.socket_type, low, high, default))
    return tuple(found)


def set_input(modifier: bpy.types.Modifier, name: str, value: object) -> None:
    """Sets the group input `name` on a Geometry Nodes `modifier` to `value`."""
    tree = modifier.node_group
    inputs = [i for i in tree.interface.items_tree if i.item_type == "SOCKET"]
    identifier = next(i.identifier for i in inputs if i.in_out == "INPUT" and i.name == name)
    getattr(modifier.properties.inputs, identifier).value = value
    # why: a value set this way does not tag the object; the next evaluation must see it.
    modifier.id_data.update_tag()


def _thinned(tree: bpy.types.NodeTree, given: bpy.types.Node) -> bpy.types.Node:
    """A Delete Geometry node dropping the points whose `stb_keep` is at or above `Density`."""
    nodes, links = tree.nodes, tree.links
    compare = nodes.new("FunctionNodeCompare")
    compare.data_type, compare.operation = "FLOAT", "GREATER_EQUAL"
    links.new(_attribute(tree, KEEP, "FLOAT"), compare.inputs["A"])
    links.new(given.outputs["Density"], compare.inputs["B"])
    drop = nodes.new("GeometryNodeDeleteGeometry")
    drop.domain = "POINT"
    links.new(given.outputs["Geometry"], drop.inputs["Geometry"])
    links.new(compare.outputs["Result"], drop.inputs["Selection"])
    return drop


def _models(tree: bpy.types.NodeTree, given: bpy.types.Node) -> bpy.types.Node:
    """A Collection Info node giving the `Models` collection's children, each at the origin."""
    info = tree.nodes.new("GeometryNodeCollectionInfo")
    info.inputs["Separate Children"].default_value = True
    info.inputs["Reset Children"].default_value = True
    tree.links.new(given.outputs["Models"], info.inputs["Collection"])
    return info


def _attribute(tree: bpy.types.NodeTree, name: str, kind: str) -> bpy.types.NodeSocket:
    """The output socket of a Named Attribute node reading the point attribute `name`."""
    node = tree.nodes.new("GeometryNodeInputNamedAttribute")
    node.data_type = kind
    node.inputs["Name"].default_value = name
    return node.outputs["Attribute"]
