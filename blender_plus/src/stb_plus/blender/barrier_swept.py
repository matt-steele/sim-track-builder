"""The swept barrier Geometry Nodes group: a concrete wall, armco rail or fence panel (T-120).

`swept_group` builds `SWEPT_GROUP` to `SWEPT_CONTRACT` (`stb_plus.build`). Its geometry
input is the wall's frame, one point per station on the face line carrying the frame's
vectors and heights (`FRAME_ATTRIBUTES`). It makes a grid of station rows by the
section's points, places each point outward of the face (no further than the station's
reach, so the part never folds on a bend) and below the top (never under the foot),
writes the UVs in texture repeats of `Tile` metres (u along, v round the section),
turns the faces out and closes both ends with an n-gon cap.
"""

from __future__ import annotations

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
    vector_math,
)
from stb_plus.blender.objects import UV_LAYER
from stb_plus.build import SECTIONS, SWEPT_CONTRACT, SWEPT_OUTPUTS

SWEPT_GROUP = "STB Barrier Swept"
"""Name of the Geometry Nodes group that sweeps a barrier part along its frame."""
UV_POINTS = list(SWEPT_OUTPUTS)[1]
"""Point attribute of the output contract: each vertex's UVs in texture repeats."""
TEMPORARY = "stb_tmp_*"
"""Pattern of the attributes the group uses on the way and removes at the end."""
FACING = "stb_tmp_facing"
"""Per-vertex direction the cap at its station faces."""


def swept_group() -> bpy.types.NodeTree:
    """The swept group, built to `SWEPT_CONTRACT` the first time it is asked for."""
    found = bpy.data.node_groups.get(SWEPT_GROUP)
    if found is not None:
        return found
    tree = bpy.data.node_groups.new(SWEPT_GROUP, "GeometryNodeTree")
    new_inputs(tree, SWEPT_CONTRACT)
    tree.interface.new_socket("Geometry", in_out="OUTPUT", socket_type="NodeSocketGeometry")
    given = tree.nodes.new("NodeGroupInput").outputs
    grid, cells = _grid(tree, given)
    placed = _placed(tree, grid, cells)
    drawn = _drawn(tree, placed, cells, given)
    joined = tree.nodes.new("GeometryNodeJoinGeometry")
    # why: a multi-input socket puts the latest link first; the grid's vertices must lead.
    for end in (1, 0):
        tree.links.new(_cap(tree, drawn, cells, end), joined.inputs["Geometry"])
    tree.links.new(drawn, joined.inputs["Geometry"])
    tidy = tree.nodes.new("GeometryNodeRemoveAttribute")
    tidy.inputs["Pattern Mode"].default_value = "Wildcard"
    tidy.inputs["Name"].default_value = TEMPORARY
    tree.links.new(joined.outputs["Geometry"], tidy.inputs["Geometry"])
    tree.links.new(tidy.outputs["Geometry"], tree.nodes.new("NodeGroupOutput").inputs["Geometry"])
    return tree


def _grid(tree: bpy.types.NodeTree, given: Socket) -> tuple[Socket, dict[str, Socket]]:
    """A grid of stations by section points, and each vertex's fields from frame and section."""
    # Step 1: stations along x, section points across y: index = station * points + point.
    count = tree.nodes.new("GeometryNodeAttributeDomainSize")
    tree.links.new(given["Geometry"], count.inputs["Geometry"])
    stations = count.outputs["Point Count"]
    points = index_switch(tree, "INT", given["Section"], [len(v) for v in SECTIONS.values()])
    grid = tree.nodes.new("GeometryNodeMeshGrid")
    tree.links.new(stations, grid.inputs["Vertices X"])
    tree.links.new(points, grid.inputs["Vertices Y"])
    # Step 2: station and section point of each vertex.
    index = tree.nodes.new("GeometryNodeInputIndex").outputs["Index"]
    station = math_node(tree, "FLOOR", math_node(tree, "DIVIDE", index, points))
    column = math_node(tree, "SUBTRACT", index, math_node(tree, "MULTIPLY", station, points))
    # Step 3: the section point's (outward, down) and the frame at the vertex's station.
    frame = given["Geometry"]
    position = tree.nodes.new("GeometryNodeInputPosition").outputs["Position"]
    cells = {
        "station": station,
        "column": column,
        "points": points,
        "last": math_node(tree, "SUBTRACT", stations, 1.0),
        "across": _section(tree, given["Section"], column, 0),
        "down": _section(tree, given["Section"], column, 1),
        "face": sample(tree, frame, ("FLOAT_VECTOR", position), station),
        "out": sample(
            tree, frame, ("FLOAT_VECTOR", named(tree, "FLOAT_VECTOR", "stb_out")), station
        ),
        "forward": sample(
            tree, frame, ("FLOAT_VECTOR", named(tree, "FLOAT_VECTOR", "stb_forward")), station
        ),
    }
    for name in ("top", "bottom", "s", "reach"):
        cells[name] = sample(tree, frame, ("FLOAT", named(tree, "FLOAT", f"stb_{name}")), station)
    return grid.outputs["Mesh"], cells


def _section(tree: bpy.types.NodeTree, section: Socket, column: Socket, axis: int) -> Socket:
    """Value `axis` (0 outward, 1 down) of each section's point `column`, by `section`."""
    by_section = [
        index_switch(tree, "FLOAT", column, [float(v) for v in values[:, axis]])
        for values in SECTIONS.values()
    ]
    return index_switch(tree, "FLOAT", section, by_section)


def _placed(tree: bpy.types.NodeTree, grid: Socket, cells: dict[str, Socket]) -> Socket:
    """The grid's points outward of the face (within reach), below the top, above the foot."""
    across = math_node(tree, "MINIMUM", cells["across"], cells["reach"])
    x, y, _ = separate(
        tree,
        vector_math(tree, "ADD", cells["face"], vector_math(tree, "SCALE", cells["out"], across)),
    )
    z = math_node(
        tree, "MAXIMUM", math_node(tree, "SUBTRACT", cells["top"], cells["down"]), cells["bottom"]
    )
    moved = tree.nodes.new("GeometryNodeSetPosition")
    tree.links.new(grid, moved.inputs["Geometry"])
    tree.links.new(combine(tree, x, y, z), moved.inputs["Position"])
    return moved.outputs["Geometry"]


def _drawn(
    tree: bpy.types.NodeTree, placed: Socket, cells: dict[str, Socket], given: Socket
) -> Socket:
    """UVs in repeats (u along, v round the section) on points and corners, faces turned out."""
    # Step 1: v is the distance round the section from its first point, at each station.
    position = tree.nodes.new("GeometryNodeInputPosition").outputs["Position"]
    index = tree.nodes.new("GeometryNodeInputIndex").outputs["Index"]
    before = sample(
        tree, placed, ("FLOAT_VECTOR", position), math_node(tree, "SUBTRACT", index, 1.0)
    )
    step = math_node(
        tree,
        "MULTIPLY",
        vector_math(tree, "DISTANCE", position, before),
        math_node(tree, "GREATER_THAN", cells["column"], 0.5),
    )
    total = tree.nodes.new("GeometryNodeAccumulateField")
    tree.links.new(step, total.inputs["Value"])
    tree.links.new(cells["station"], total.inputs["Group ID"])
    u = math_node(tree, "DIVIDE", cells["s"], given["Tile"])
    v = math_node(tree, "DIVIDE", total.outputs["Leading"], given["Tile"])
    geometry = store(tree, placed, (UV_POINTS, "FLOAT2", combine(tree, u, v, 0.0)))
    geometry = store(
        tree, geometry, (UV_LAYER, "FLOAT2", named(tree, "FLOAT_VECTOR", UV_POINTS)), "CORNER"
    )
    # Step 2: a cap faces back along the wall at the first station, on along it at the last.
    ahead = math_node(tree, "GREATER_THAN", cells["station"], 0.5)
    sign = math_node(tree, "SUBTRACT", math_node(tree, "MULTIPLY", ahead, 2.0), 1.0)
    geometry = store(
        tree, geometry, (FACING, "FLOAT_VECTOR", vector_math(tree, "SCALE", cells["forward"], sign))
    )
    # Step 3: the grid's faces turned out of the solid.
    flip = tree.nodes.new("GeometryNodeFlipFaces")
    tree.links.new(geometry, flip.inputs["Mesh"])
    tree.links.new(math_node(tree, "GREATER_THAN", given["Flip"], 0.5), flip.inputs["Selection"])
    return flip.outputs["Mesh"]


def _cap(tree: bpy.types.NodeTree, drawn: Socket, cells: dict[str, Socket], end: int) -> Socket:
    """An n-gon over the section at the first (`end` 0) or last station, facing away."""
    # Step 1: a polygon with a corner per section point, on the end row's points.
    circle = tree.nodes.new("GeometryNodeMeshCircle")
    circle.fill_type = "NGON"
    tree.links.new(cells["points"], circle.inputs["Vertices"])
    index = tree.nodes.new("GeometryNodeInputIndex").outputs["Index"]
    row = math_node(tree, "MULTIPLY", cells["last"], float(end))
    at = math_node(tree, "ADD", math_node(tree, "MULTIPLY", row, cells["points"]), index)
    position = tree.nodes.new("GeometryNodeInputPosition").outputs["Position"]
    moved = tree.nodes.new("GeometryNodeSetPosition")
    tree.links.new(circle.outputs["Mesh"], moved.inputs["Geometry"])
    tree.links.new(sample(tree, drawn, ("FLOAT_VECTOR", position), at), moved.inputs["Position"])
    # Step 2: the end row's UVs and facing; the face turned to face that way.
    uv = sample(tree, drawn, ("FLOAT_VECTOR", named(tree, "FLOAT_VECTOR", UV_POINTS)), at)
    geometry = store(tree, moved.outputs["Geometry"], (UV_POINTS, "FLOAT2", uv))
    geometry = store(
        tree, geometry, (UV_LAYER, "FLOAT2", named(tree, "FLOAT_VECTOR", UV_POINTS)), "CORNER"
    )
    # The face's own index picks the end row's first point: one facing serves the row.
    facing = sample(tree, drawn, ("FLOAT_VECTOR", named(tree, "FLOAT_VECTOR", FACING)), at)
    normal = tree.nodes.new("GeometryNodeInputNormal").outputs["Normal"]
    flip = tree.nodes.new("GeometryNodeFlipFaces")
    tree.links.new(geometry, flip.inputs["Mesh"])
    away = vector_math(tree, "DOT_PRODUCT", normal, facing)
    tree.links.new(math_node(tree, "LESS_THAN", away, 0.0), flip.inputs["Selection"])
    return flip.outputs["Mesh"]
