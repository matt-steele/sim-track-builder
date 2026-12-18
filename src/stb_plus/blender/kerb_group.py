"""The kerb Geometry Nodes group: a shipped kerb built from its frame (T-120).

`kerb_group` builds `KERB_GROUP` to `KERB_CONTRACT` (`stb_plus.build`). Its
geometry input is the frame, one point per station on the road edge carrying the
outward vector, width and lap distance. It makes a grid of station rows by `Columns`
plus one skirt column, sweeps the design profile across each row (flat, ramp or
rounded, `Height` high), then lays every column but the shared road-edge one on the
`Physics` collection: straight down within `Level Reach` of the design height, or, for
a vertex with nothing under it, stepping `Step` at a time towards the road edge up to
`Reach`, as road edges do (FR-5). It marks the vertices laid only by stepping in
(`PULLED`) and those that found nothing (`MISSED`), drops the skirt `Skirt` below the
outer edge, writes the UVs in texture repeats of `Tile` metres and turns the faces up.
"""

from __future__ import annotations

import math

import bpy

from stb_plus.blender.node_math import (
    Socket,
    combine,
    math_node,
    new_inputs,
    separate,
    switch,
    vector_math,
)
from stb_plus.blender.objects import UV_LAYER
from stb_plus.build import KERB_CONTRACT, KERB_OUTPUTS

KERB_GROUP = "STB Kerb"
"""Name of the Geometry Nodes group that builds a kerb from its frame."""
UV_POINTS, MISSED, PULLED = list(KERB_OUTPUTS)[1:]
"""Point attributes of the output contract: UVs, no physics found, found by stepping in."""
DOWN = (0.0, 0.0, -1.0)
"""The direction physics is looked for in: straight down (Blender is Z up)."""
TEMPORARY = "stb_tmp_*"
"""Pattern of the attributes the group uses on the way and removes at the end."""
DESIGN, DIRECTION, STOP, OPEN = (f"stb_tmp_{n}" for n in ("design", "direction", "stop", "open"))
"""Per-vertex design point, step direction and limit, and whether it still looks."""


def kerb_group() -> bpy.types.NodeTree:
    """The kerb group, built to `KERB_CONTRACT` the first time it is asked for."""
    found = bpy.data.node_groups.get(KERB_GROUP)
    if found is not None:
        return found
    tree = bpy.data.node_groups.new(KERB_GROUP, "GeometryNodeTree")
    new_inputs(tree, KERB_CONTRACT)
    tree.interface.new_socket("Geometry", in_out="OUTPUT", socket_type="NodeSocketGeometry")
    given = tree.nodes.new("NodeGroupInput").outputs
    grid, cells = _grid(tree, given)
    laid = _laid(tree, grid, cells, given)
    stepped = _stepped(tree, laid, given)
    finished = _finished(tree, stepped, cells, given)
    tree.links.new(finished, tree.nodes.new("NodeGroupOutput").inputs["Geometry"])
    return tree


def _grid(tree: bpy.types.NodeTree, given: Socket) -> tuple[Socket, dict[str, Socket]]:
    """A grid of stations by columns plus skirt, and each vertex's fields from its frame."""
    # Step 1: stations along x, columns across y: index = station * (columns + 1) + column.
    count = tree.nodes.new("GeometryNodeAttributeDomainSize")
    tree.links.new(given["Geometry"], count.inputs["Geometry"])
    across = math_node(tree, "ADD", given["Columns"], 1.0)
    grid = tree.nodes.new("GeometryNodeMeshGrid")
    tree.links.new(count.outputs["Point Count"], grid.inputs["Vertices X"])
    tree.links.new(across, grid.inputs["Vertices Y"])
    # Step 2: station and column of each vertex, and t from 0 (road edge) to 1 (outer edge).
    index = tree.nodes.new("GeometryNodeInputIndex").outputs["Index"]
    station = math_node(tree, "FLOOR", math_node(tree, "DIVIDE", index, across))
    column = math_node(tree, "SUBTRACT", index, math_node(tree, "MULTIPLY", station, across))
    last = math_node(tree, "SUBTRACT", given["Columns"], 1.0)
    t = math_node(tree, "DIVIDE", math_node(tree, "MINIMUM", column, last), last)
    # Step 3: the frame's point, outward vector, width and distance at the vertex's station.
    cells = {
        "t": t,
        "column": column,
        "inner": _sample(tree, given["Geometry"], station, None),
        "out": _sample(tree, given["Geometry"], station, "stb_out"),
        "width": _sample(tree, given["Geometry"], station, "stb_width"),
        "s": _sample(tree, given["Geometry"], station, "stb_s"),
    }
    return grid.outputs["Mesh"], cells


def _sample(tree: bpy.types.NodeTree, frame: Socket, station: Socket, name: str | None) -> Socket:
    """The frame's position (no `name`) or point attribute `name` at `station`."""
    vector = name in (None, "stb_out")
    node = tree.nodes.new("GeometryNodeSampleIndex")
    node.data_type, node.domain = ("FLOAT_VECTOR" if vector else "FLOAT"), "POINT"
    if name is None:
        value = tree.nodes.new("GeometryNodeInputPosition").outputs["Position"]
    else:
        attribute = tree.nodes.new("GeometryNodeInputNamedAttribute")
        attribute.data_type = node.data_type
        attribute.inputs["Name"].default_value = name
        value = attribute.outputs["Attribute"]
    tree.links.new(frame, node.inputs["Geometry"])
    tree.links.new(value, node.inputs["Value"])
    tree.links.new(station, node.inputs["Index"])
    return node.outputs["Value"]


def _design(tree: bpy.types.NodeTree, cells: dict[str, Socket], given: Socket) -> Socket:
    """Each vertex's design point: across by width times t, up by the profile's rise."""
    shape = tree.nodes.new("GeometryNodeIndexSwitch")
    shape.data_type = "FLOAT"
    shape.index_switch_items.new()
    tree.links.new(given["Profile"], shape.inputs["Index"])
    shape.inputs[1].default_value = 0.0
    tree.links.new(cells["t"], shape.inputs[2])
    tree.links.new(
        math_node(tree, "SINE", math_node(tree, "MULTIPLY", cells["t"], math.pi)), shape.inputs[3]
    )
    rise = math_node(tree, "MULTIPLY", shape.outputs["Output"], given["Height"])
    across = vector_math(
        tree, "SCALE", cells["out"], math_node(tree, "MULTIPLY", cells["width"], cells["t"])
    )
    return vector_math(
        tree, "ADD", vector_math(tree, "ADD", cells["inner"], across), combine(tree, 0.0, 0.0, rise)
    )


def _physics(tree: bpy.types.NodeTree, given: Socket) -> Socket:
    """The `Physics` collection's meshes as one realised geometry."""
    info = tree.nodes.new("GeometryNodeCollectionInfo")
    info.transform_space = "RELATIVE"
    tree.links.new(given["Physics"], info.inputs["Collection"])
    real = tree.nodes.new("GeometryNodeRealizeInstances")
    tree.links.new(info.outputs["Instances"], real.inputs["Geometry"])
    return real.outputs["Geometry"]


def _ray(tree: bpy.types.NodeTree, physics: Socket, at: Socket, given: Socket) -> Socket:
    """A raycast down onto `physics` through `at`, looking `Level Reach` above and below."""
    node = tree.nodes.new("GeometryNodeRaycast")
    tree.links.new(physics, node.inputs["Target Geometry"])
    above = vector_math(tree, "ADD", at, combine(tree, 0.0, 0.0, given["Level Reach"]))
    tree.links.new(above, node.inputs["Source Position"])
    node.inputs["Ray Direction"].default_value = DOWN
    tree.links.new(
        math_node(tree, "MULTIPLY", given["Level Reach"], 2.0), node.inputs["Ray Length"]
    )
    return node


def _store(
    tree: bpy.types.NodeTree, geometry: Socket, kind: str, named: tuple[str, Socket]
) -> Socket:
    """`geometry` with the point attribute `named[0]` of type `kind` set to `named[1]`."""
    node = tree.nodes.new("GeometryNodeStoreNamedAttribute")
    node.data_type, node.domain = kind, "POINT"
    node.inputs["Name"].default_value = named[0]
    tree.links.new(geometry, node.inputs["Geometry"])
    tree.links.new(named[1], node.inputs["Value"])
    return node.outputs["Geometry"]


def _laid(
    tree: bpy.types.NodeTree, grid: Socket, cells: dict[str, Socket], given: Socket
) -> Socket:
    """The grid on the design points, every column but the first laid straight down."""
    # Step 1: which vertices lay; those collapsed onto the road edge take its point.
    design = _design(tree, cells, given)
    lays = math_node(tree, "GREATER_THAN", cells["column"], 0.5)
    inward = vector_math(
        tree, "MULTIPLY", vector_math(tree, "SUBTRACT", cells["inner"], design), (1.0, 1.0, 0.0)
    )
    reach = vector_math(tree, "LENGTH", inward)
    collapsed = math_node(
        tree, "MULTIPLY", lays, math_node(tree, "LESS_THAN", reach, given["Step"])
    )
    # Step 2: straight down from the design point.
    ray = _ray(tree, _physics(tree, given), design, given)
    x, y, _ = separate(tree, design)
    down = combine(tree, x, y, separate(tree, ray.outputs["Hit Position"])[2])
    laid = switch(tree, "VECTOR", ray.outputs["Is Hit"], (design, down))
    laid = switch(tree, "VECTOR", collapsed, (laid, cells["inner"]))
    moved = tree.nodes.new("GeometryNodeSetPosition")
    tree.links.new(grid, moved.inputs["Geometry"])
    tree.links.new(switch(tree, "VECTOR", lays, (design, laid)), moved.inputs["Position"])
    # Step 3: what the stepping in needs: design point, direction, limit, still looking.
    found = math_node(tree, "MAXIMUM", collapsed, ray.outputs["Is Hit"])
    still = math_node(tree, "MULTIPLY", lays, math_node(tree, "SUBTRACT", 1.0, found))
    stop = math_node(
        tree,
        "ADD",
        math_node(tree, "MINIMUM", given["Reach"], reach),
        math_node(tree, "MULTIPLY", given["Step"], 0.5),
    )
    geometry = _store(tree, moved.outputs["Geometry"], "FLOAT_VECTOR", (DESIGN, design))
    geometry = _store(
        tree, geometry, "FLOAT_VECTOR", (DIRECTION, vector_math(tree, "NORMALIZE", inward))
    )
    geometry = _store(tree, geometry, "FLOAT", (STOP, stop))
    geometry = _store(tree, geometry, "BOOLEAN", (OPEN, still))
    return _store(tree, geometry, "BOOLEAN", (PULLED, math_node(tree, "MULTIPLY", still, 0.0)))


def _named(tree: bpy.types.NodeTree, kind: str, name: str) -> Socket:
    """The point attribute `name` of type `kind` as a field."""
    node = tree.nodes.new("GeometryNodeInputNamedAttribute")
    node.data_type = kind
    node.inputs["Name"].default_value = name
    return node.outputs["Attribute"]


def _stepped(tree: bpy.types.NodeTree, laid: Socket, given: Socket) -> Socket:
    """Vertices with nothing under them stepped towards the road edge onto the physics."""
    # Step 1: one pass per step, as many as fit in the reach.
    start, end = (
        tree.nodes.new("GeometryNodeRepeatInput"),
        tree.nodes.new("GeometryNodeRepeatOutput"),
    )
    start.pair_with_output(end)
    passes = math_node(tree, "ROUND", math_node(tree, "DIVIDE", given["Reach"], given["Step"]))
    tree.links.new(passes, start.inputs["Iterations"])
    tree.links.new(laid, start.inputs["Geometry"])
    # Step 2: this pass's step from the design point, for vertices still looking within their limit.
    along = math_node(
        tree, "MULTIPLY", math_node(tree, "ADD", start.outputs["Iteration"], 1.0), given["Step"]
    )
    candidate = vector_math(
        tree,
        "ADD",
        _named(tree, "FLOAT_VECTOR", DESIGN),
        vector_math(tree, "SCALE", _named(tree, "FLOAT_VECTOR", DIRECTION), along),
    )
    ray = _ray(tree, _physics(tree, given), candidate, given)
    allowed = math_node(
        tree,
        "MULTIPLY",
        _named(tree, "BOOLEAN", OPEN),
        math_node(tree, "LESS_THAN", along, _named(tree, "FLOAT", STOP)),
    )
    take = math_node(tree, "MULTIPLY", allowed, ray.outputs["Is Hit"])
    # Step 3: a hit takes the physics point there and stops looking.
    moved = tree.nodes.new("GeometryNodeSetPosition")
    tree.links.new(start.outputs["Geometry"], moved.inputs["Geometry"])
    tree.links.new(take, moved.inputs["Selection"])
    tree.links.new(ray.outputs["Hit Position"], moved.inputs["Position"])
    geometry = _store(
        tree,
        moved.outputs["Geometry"],
        "BOOLEAN",
        (PULLED, math_node(tree, "MAXIMUM", _named(tree, "BOOLEAN", PULLED), take)),
    )
    geometry = _store(
        tree,
        geometry,
        "BOOLEAN",
        (OPEN, math_node(tree, "SUBTRACT", _named(tree, "BOOLEAN", OPEN), take)),
    )
    tree.links.new(geometry, end.inputs["Geometry"])
    return end.outputs["Geometry"]


def _finished(
    tree: bpy.types.NodeTree, stepped: Socket, cells: dict[str, Socket], given: Socket
) -> Socket:
    """Misses marked, the skirt dropped, UVs written, faces up, working attributes removed."""
    # Step 1: still looking after every step is a miss.
    geometry = _store(tree, stepped, "BOOLEAN", (MISSED, _named(tree, "BOOLEAN", OPEN)))
    # Step 2: the skirt column below the outer edge.
    skirt = tree.nodes.new("GeometryNodeSetPosition")
    tree.links.new(geometry, skirt.inputs["Geometry"])
    tree.links.new(
        math_node(
            tree,
            "GREATER_THAN",
            cells["column"],
            math_node(tree, "SUBTRACT", given["Columns"], 0.5),
        ),
        skirt.inputs["Selection"],
    )
    tree.links.new(
        combine(tree, 0.0, 0.0, math_node(tree, "MULTIPLY", given["Skirt"], -1.0)),
        skirt.inputs["Offset"],
    )
    # Step 3: UVs in repeats, u across from the road edge and v along, on points and corners.
    u = math_node(
        tree, "DIVIDE", math_node(tree, "MULTIPLY", cells["width"], cells["t"]), given["Tile"]
    )
    v = math_node(tree, "DIVIDE", cells["s"], given["Tile"])
    geometry = _store(
        tree, skirt.outputs["Geometry"], "FLOAT2", (UV_POINTS, combine(tree, u, v, 0.0))
    )
    corners = tree.nodes.new("GeometryNodeStoreNamedAttribute")
    corners.data_type, corners.domain = "FLOAT2", "CORNER"
    corners.inputs["Name"].default_value = UV_LAYER
    tree.links.new(geometry, corners.inputs["Geometry"])
    tree.links.new(_named(tree, "FLOAT_VECTOR", UV_POINTS), corners.inputs["Value"])
    # Step 4: faces up on a right-hand kerb (its columns run the other way round).
    flip = tree.nodes.new("GeometryNodeFlipFaces")
    tree.links.new(corners.outputs["Geometry"], flip.inputs["Mesh"])
    tree.links.new(math_node(tree, "GREATER_THAN", given["Side"], 0.5), flip.inputs["Selection"])
    tidy = tree.nodes.new("GeometryNodeRemoveAttribute")
    tidy.inputs["Pattern Mode"].default_value = "Wildcard"
    tidy.inputs["Name"].default_value = TEMPORARY
    tree.links.new(flip.outputs["Mesh"], tidy.inputs["Geometry"])
    return tidy.outputs["Geometry"]
