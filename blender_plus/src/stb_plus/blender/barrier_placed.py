"""The placed barrier Geometry Nodes group: armco and fence posts, tyre stacks (T-120).

`placed_group` builds `PLACED_GROUP` to `PLACED_CONTRACT` (`stb_plus.build`). Its
geometry input is the wall's frame, one point per station on the face line carrying the
frame's vectors and heights (`FRAME_ATTRIBUTES`). It stands a shape every `Spacing`
metres along the frame, the first `Phase` spacings in (half by default): the frame is
read at each spot's distance along (linearly between stations, by sampling a curve laid
out by distance), and the shape stands on the foot there, turned to the outward
direction, as tall as the top. A shape is a box post (`Along` long) or a tyre stack
(`Sides` sides), reaching from `Near` to `Far` behind the face, with no bottom; its UVs
are in texture repeats of `Tile` metres, and each vertex keeps its spot's distance along (`stb_s`).
"""

from __future__ import annotations

import math

import bpy

from stb_plus.blender.node_math import (
    Socket,
    combine,
    index_switch,
    math_node,
    named,
    new_inputs,
    sample,
    separate,
    store,
    switch,
    vector_math,
)
from stb_plus.blender.objects import UV_LAYER
from stb_plus.build import PLACED_CONTRACT, PLACED_OUTPUTS

PLACED_GROUP = "STB Barrier Placed"
"""Name of the Geometry Nodes group that stands posts or tyre stacks along a frame."""
DISTANCE = list(PLACED_OUTPUTS)[1]
"""Point attribute of the output contract: each vertex's spot's distance along."""
TEMPORARY = "stb_tmp_*"
"""Pattern of the attributes the group uses on the way and removes at the end."""
UV_METRES, SIDE, HEIGHT, OUT = (f"stb_tmp_{n}" for n in ("uv", "side", "height", "out"))
"""A shape corner's UVs in metres (v a share of the height on sides), whether it is on a
side, and each spot's height and outward direction."""
FRAME_VALUES = {"stb_out": "FLOAT_VECTOR", "stb_top": "FLOAT", "stb_bottom": "FLOAT"}
"""Frame attributes read at each spot, besides the face point."""


def placed_group() -> bpy.types.NodeTree:
    """The placed group, built to `PLACED_CONTRACT` the first time it is asked for."""
    found = bpy.data.node_groups.get(PLACED_GROUP)
    if found is not None:
        return found
    tree = bpy.data.node_groups.new(PLACED_GROUP, "GeometryNodeTree")
    new_inputs(tree, PLACED_CONTRACT)
    tree.interface.new_socket("Geometry", in_out="OUTPUT", socket_type="NodeSocketGeometry")
    given = tree.nodes.new("NodeGroupInput").outputs
    shapes = index_switch(tree, "GEOMETRY", given["Shape"], [_box(tree, given), _tyre(tree, given)])
    stood = _stood(tree, _spots(tree, given), shapes)
    tree.links.new(_drawn(tree, stood, given), tree.nodes.new("NodeGroupOutput").inputs["Geometry"])
    return tree


def _spots(tree: bpy.types.NodeTree, given: Socket) -> Socket:
    """A point per shape on the foot under the face, with its distance, height and outward."""
    # Step 1: the frame's first and last distances, and how many spacings fit between.
    frame = given["Geometry"]
    first, last = (_frame_s(tree, frame, end) for end in (0, 1))
    half = math_node(tree, "MULTIPLY", given["Spacing"], given["Phase"])
    room = math_node(tree, "SUBTRACT", math_node(tree, "SUBTRACT", last, first), half)
    count = math_node(
        tree,
        "MAXIMUM",
        math_node(tree, "CEIL", math_node(tree, "DIVIDE", room, given["Spacing"])),
        0.0,
    )
    line = tree.nodes.new("GeometryNodeMeshLine")
    tree.links.new(count, line.inputs["Count"])
    index = tree.nodes.new("GeometryNodeInputIndex").outputs["Index"]
    along = math_node(tree, "ADD", half, math_node(tree, "MULTIPLY", index, given["Spacing"]))
    # Step 2: the frame at each spot, from a curve laid out by distance along.
    curve = _by_distance(tree, frame, first)
    values = {
        name: _at(tree, curve, (kind, named(tree, kind, name)), along)
        for name, kind in FRAME_VALUES.items()
    }
    face = _at(tree, curve, ("FLOAT_VECTOR", named(tree, "FLOAT_VECTOR", "stb_tmp_face")), along)
    x, y, _ = separate(tree, face)
    moved = tree.nodes.new("GeometryNodeSetPosition")
    tree.links.new(line.outputs["Mesh"], moved.inputs["Geometry"])
    tree.links.new(combine(tree, x, y, values["stb_bottom"]), moved.inputs["Position"])
    height = math_node(tree, "SUBTRACT", values["stb_top"], values["stb_bottom"])
    geometry = store(
        tree, moved.outputs["Geometry"], (DISTANCE, "FLOAT", math_node(tree, "ADD", first, along))
    )
    geometry = store(tree, geometry, (HEIGHT, "FLOAT", height))
    return store(
        tree, geometry, (OUT, "FLOAT_VECTOR", vector_math(tree, "NORMALIZE", values["stb_out"]))
    )


def _frame_s(tree: bpy.types.NodeTree, frame: Socket, end: int) -> Socket:
    """The frame's distance along at its first (`end` 0) or last station."""
    count = tree.nodes.new("GeometryNodeAttributeDomainSize")
    tree.links.new(frame, count.inputs["Geometry"])
    stations = math_node(tree, "SUBTRACT", count.outputs["Point Count"], 1.0)
    at = math_node(tree, "MULTIPLY", stations, float(end))
    return sample(tree, frame, ("FLOAT", named(tree, "FLOAT", "stb_s")), at)


def _by_distance(tree: bpy.types.NodeTree, frame: Socket, first: Socket) -> Socket:
    """The frame as one curve along x by distance from its first station, face kept."""
    position = tree.nodes.new("GeometryNodeInputPosition").outputs["Position"]
    geometry = store(tree, frame, ("stb_tmp_face", "FLOAT_VECTOR", position))
    distance = named(tree, "FLOAT", "stb_s")
    moved = tree.nodes.new("GeometryNodeSetPosition")
    tree.links.new(geometry, moved.inputs["Geometry"])
    tree.links.new(
        combine(tree, math_node(tree, "SUBTRACT", distance, first), 0.0, 0.0),
        moved.inputs["Position"],
    )
    points = tree.nodes.new("GeometryNodeMeshToPoints")
    tree.links.new(moved.outputs["Geometry"], points.inputs["Mesh"])
    curve = tree.nodes.new("GeometryNodePointsToCurves")
    tree.links.new(points.outputs["Points"], curve.inputs["Points"])
    tree.links.new(distance, curve.inputs["Weight"])
    return curve.outputs["Curves"]


def _at(
    tree: bpy.types.NodeTree, curve: Socket, field: tuple[str, Socket], along: Socket
) -> Socket:
    """The curve's field `field` (type, value) `along` metres from its start."""
    node = tree.nodes.new("GeometryNodeSampleCurve")
    node.mode, node.data_type = "LENGTH", field[0]
    tree.links.new(curve, node.inputs["Curves"])
    tree.links.new(field[1], node.inputs["Value"])
    tree.links.new(along, node.inputs["Length"])
    return node.outputs["Value"]


def _box(tree: bpy.types.NodeTree, given: Socket) -> Socket:
    """A box post one unit tall, `Along` long, `Near` to `Far` behind the face, UVs in metres."""
    # Step 1: the box, centred along, from near to far outward (y), foot at z = 0.
    width = math_node(tree, "SUBTRACT", given["Far"], given["Near"])
    cube = tree.nodes.new("GeometryNodeMeshCube")
    tree.links.new(combine(tree, given["Along"], width, 1.0), cube.inputs["Size"])
    middle = math_node(tree, "MULTIPLY", math_node(tree, "ADD", given["Near"], given["Far"]), 0.5)
    moved = _offset(tree, cube.outputs["Mesh"], combine(tree, 0.0, middle, 0.5))
    # Step 2: each face by its own width and height: the top along by across.
    x, y, z = separate(tree, tree.nodes.new("GeometryNodeInputPosition").outputs["Position"])
    nx, _, nz = separate(tree, tree.nodes.new("GeometryNodeInputNormal").outputs["Normal"])
    top = math_node(tree, "GREATER_THAN", math_node(tree, "ABSOLUTE", nz), 0.5)
    ends = math_node(tree, "GREATER_THAN", math_node(tree, "ABSOLUTE", nx), 0.5)
    lengthwise = math_node(tree, "ADD", x, math_node(tree, "MULTIPLY", given["Along"], 0.5))
    across = math_node(tree, "SUBTRACT", y, given["Near"])
    u = switch(tree, "FLOAT", ends, (lengthwise, across))
    v = switch(tree, "FLOAT", top, (math_node(tree, "SUBTRACT", 1.0, z), across))
    return _uv_tagged(tree, moved, combine(tree, u, v, 0.0), top)


def _tyre(tree: bpy.types.NodeTree, given: Socket) -> Socket:
    """A tyre stack one unit tall, touching `Near` and reaching `Far`, UVs in metres."""
    # Step 1: a prism of `Sides` sides, centred between near and far, foot at z = 0.
    radius = math_node(
        tree, "MULTIPLY", math_node(tree, "SUBTRACT", given["Far"], given["Near"]), 0.5
    )
    middle = math_node(tree, "ADD", given["Near"], radius)
    prism = tree.nodes.new("GeometryNodeMeshCylinder")
    prism.fill_type = "NGON"
    tree.links.new(given["Sides"], prism.inputs["Vertices"])
    tree.links.new(radius, prism.inputs["Radius"])
    prism.inputs["Depth"].default_value = 1.0
    moved = _offset(tree, prism.outputs["Mesh"], combine(tree, 0.0, middle, 0.5))
    # Step 2: sides by arc round the stack (each face kept on its own side of the seam),
    # up by height; the top flat in plan from the centre.
    position = tree.nodes.new("GeometryNodeInputPosition").outputs["Position"]
    x, y, z = separate(tree, position)
    centre = tree.nodes.new("GeometryNodeFieldOnDomain")
    centre.data_type, centre.domain = "FLOAT_VECTOR", "FACE"
    tree.links.new(position, centre.inputs["Value"])
    cx, cy, _ = separate(tree, centre.outputs["Value"])
    angle = math_node(tree, "ARCTAN2", math_node(tree, "SUBTRACT", y, middle), x)
    face_angle = math_node(tree, "ARCTAN2", math_node(tree, "SUBTRACT", cy, middle), cx)
    turns = math_node(
        tree,
        "ROUND",
        math_node(tree, "DIVIDE", math_node(tree, "SUBTRACT", angle, face_angle), math.tau),
    )
    arc = math_node(
        tree,
        "MULTIPLY",
        math_node(tree, "SUBTRACT", angle, math_node(tree, "MULTIPLY", turns, math.tau)),
        radius,
    )
    _, _, nz = separate(tree, tree.nodes.new("GeometryNodeInputNormal").outputs["Normal"])
    top = math_node(tree, "GREATER_THAN", math_node(tree, "ABSOLUTE", nz), 0.5)
    u = switch(tree, "FLOAT", top, (arc, x))
    v = switch(tree, "FLOAT", top, (z, math_node(tree, "SUBTRACT", y, middle)))
    return _uv_tagged(tree, moved, combine(tree, u, v, 0.0), top)


def _offset(tree: bpy.types.NodeTree, geometry: Socket, by: Socket) -> Socket:
    """`geometry` moved by the vector `by`."""
    moved = tree.nodes.new("GeometryNodeSetPosition")
    tree.links.new(geometry, moved.inputs["Geometry"])
    tree.links.new(by, moved.inputs["Offset"])
    return moved.outputs["Geometry"]


def _uv_tagged(tree: bpy.types.NodeTree, shape: Socket, uv: Socket, top: Socket) -> Socket:
    """`shape` with its corners' UVs in metres and side flags stored, its bottom removed."""
    geometry = store(tree, shape, (UV_METRES, "FLOAT2", uv), "CORNER")
    geometry = store(
        tree, geometry, (SIDE, "FLOAT", math_node(tree, "SUBTRACT", 1.0, top)), "CORNER"
    )
    _, _, nz = separate(tree, tree.nodes.new("GeometryNodeInputNormal").outputs["Normal"])
    drop = tree.nodes.new("GeometryNodeDeleteGeometry")
    drop.domain = "FACE"
    tree.links.new(geometry, drop.inputs["Geometry"])
    tree.links.new(math_node(tree, "LESS_THAN", nz, -0.5), drop.inputs["Selection"])
    return drop.outputs["Geometry"]


def _stood(tree: bpy.types.NodeTree, spots: Socket, shape: Socket) -> Socket:
    """The shape at every spot, turned to face outward, as tall as the spot, realised."""
    turn = tree.nodes.new("FunctionNodeAxesToRotation")
    turn.primary_axis, turn.secondary_axis = "Z", "Y"
    turn.inputs["Primary Axis"].default_value = (0.0, 0.0, 1.0)
    tree.links.new(named(tree, "FLOAT_VECTOR", OUT), turn.inputs["Secondary Axis"])
    stand = tree.nodes.new("GeometryNodeInstanceOnPoints")
    tree.links.new(spots, stand.inputs["Points"])
    tree.links.new(shape, stand.inputs["Instance"])
    tree.links.new(turn.outputs["Rotation"], stand.inputs["Rotation"])
    tree.links.new(combine(tree, 1.0, 1.0, named(tree, "FLOAT", HEIGHT)), stand.inputs["Scale"])
    real = tree.nodes.new("GeometryNodeRealizeInstances")
    tree.links.new(stand.outputs["Instances"], real.inputs["Geometry"])
    return real.outputs["Geometry"]


def _drawn(tree: bpy.types.NodeTree, stood: Socket, given: Socket) -> Socket:
    """The corners' UVs in repeats (sides scaled by their height), working attributes removed."""
    u, v, _ = separate(tree, named(tree, "FLOAT_VECTOR", UV_METRES))
    # A side's v is a share of the unit height: scaled by the spot's height (1 on tops).
    taller = math_node(tree, "SUBTRACT", named(tree, "FLOAT", HEIGHT), 1.0)
    scale = math_node(
        tree, "ADD", 1.0, math_node(tree, "MULTIPLY", named(tree, "FLOAT", SIDE), taller)
    )
    tile = given["Tile"]
    uv = combine(
        tree,
        math_node(tree, "DIVIDE", u, tile),
        math_node(tree, "DIVIDE", math_node(tree, "MULTIPLY", v, scale), tile),
        0.0,
    )
    geometry = store(tree, stood, (UV_LAYER, "FLOAT2", uv), "CORNER")
    tidy = tree.nodes.new("GeometryNodeRemoveAttribute")
    tidy.inputs["Pattern Mode"].default_value = "Wildcard"
    tidy.inputs["Name"].default_value = TEMPORARY
    tree.links.new(geometry, tidy.inputs["Geometry"])
    return tidy.outputs["Geometry"]
