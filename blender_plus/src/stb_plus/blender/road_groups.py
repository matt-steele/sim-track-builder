"""The road material's node groups, built to their contracts (`stb_plus.surface`, NFR-22).

Each group does in nodes what `stb_plus.surface.compose` does in numpy, step for step, so a
bake of the road material gives the bytes the export without Blender composes. The
groups are rebuilt by each build (the masks group samples this track's images); the
recipe's values are their inputs' defaults, which a person can change in Blender.
"""

from __future__ import annotations

from typing import Any

import bpy

from stb_plus.blender.road_nodes import Graph, new_group
from stb_plus.surface import (
    MASK_IMAGES,
    RECIPE,
    ROAD_FIELDS,
    ROAD_GROUP_PREFIX,
    TO_LINEAR,
    field_range,
    group_contracts,
)

SRGB_KNEE = 0.04045
"""Below this, the sRGB curve is a straight line."""
SRGB_SLOPE = 12.92
"""The slope of that line."""
SRGB_OFFSET, SRGB_SCALE, SRGB_POWER = 0.055, 1.055, 2.4
"""The curve above the knee: ((c + offset) / scale) ^ power."""


def _contract(name: str) -> Any:
    """The contract of the group `name`, from the default recipe."""
    return group_contracts(RECIPE)[name]


def masks_group(images: dict[str, bpy.types.Image]) -> bpy.types.NodeTree:
    """The masks group: each mask image sampled at the UV, its channels decoded to fields.

    Linear filtering, edges held (as the numpy normals hold the image's edges).
    """
    name = ROAD_GROUP_PREFIX + "masks"
    graph, inputs, out = new_group(name, _contract(name))
    for image_name, fields in MASK_IMAGES.items():
        texture = graph.node(
            "ShaderNodeTexImage", image=images[image_name], interpolation="Linear",
            extension="EXTEND",
        )  # fmt: skip
        graph.feed(inputs["UV"], texture.inputs["Vector"])
        channels = (*graph.split(texture.outputs["Color"]), texture.outputs["Alpha"])
        for channel, field in zip(channels, fields, strict=True):
            low, high = field_range(field)
            graph.feed(
                graph.math("MULTIPLY_ADD", channel, high - low, low), out.inputs[field.capitalize()]
            )
    return graph.tree


def asphalt_group() -> bpy.types.NodeTree:
    """The asphalt group: tone darkened by each layer, then sealant, then dust."""
    name = ROAD_GROUP_PREFIX + "asphalt"
    graph, inputs, out = new_group(name, _contract(name))
    value = inputs["Tone"]
    for layer in RECIPE.darkening:
        title = layer.capitalize()
        kept = graph.math(
            "SUBTRACT", 1.0, graph.math("MULTIPLY", inputs[f"{title} darkening"], inputs[title])
        )
        value = graph.math("MULTIPLY", value, kept)
    value = graph.mix(inputs["Sealant"], value, inputs["Sealant tone"], "FLOAT")
    dust = graph.math("MULTIPLY", inputs["Dust strength"], inputs["Dust"])
    graph.feed(graph.mix(dust, value, inputs["Dust colour"]), out.inputs["Colour"])
    return graph.tree


def paint_group() -> bpy.types.NodeTree:
    """The paint group: grimy paint, darkened by rubber and marks, dusted, over the blend."""
    name = ROAD_GROUP_PREFIX + "paint"
    graph, inputs, out = new_group(name, _contract(name))
    grime = graph.math("MULTIPLY_ADD", inputs["Grime"], inputs["Grime amount"], 1.0)
    dirt = graph.math("ADD", inputs["Rubber"], inputs["Marks"], clamp=True)
    kept = graph.math("SUBTRACT", 1.0, graph.math("MULTIPLY", inputs["Rubber on paint"], dirt))
    paint = graph.vector("SCALE", inputs["Paint colour"], graph.math("MULTIPLY", grime, kept))
    dust = graph.math("MULTIPLY", inputs["Dust on paint"], inputs["Dust"])
    paint = graph.mix(dust, paint, inputs["Dust on paint colour"])
    # The shader draws full paint as alpha x diffuse + (1 - alpha) x diffuse x detail.
    rest = graph.math("SUBTRACT", 1.0, inputs["Detail mean"])
    blend = graph.math("MULTIPLY_ADD", inputs["Paint alpha"], rest, inputs["Detail mean"])
    graph.feed(graph.vector("SCALE", paint, graph.math("DIVIDE", 1.0, blend)), out.inputs["Colour"])
    graph.feed(
        graph.math("MULTIPLY", inputs["Painted"], inputs["Paint alpha"]), out.inputs["Alpha"]
    )
    return graph.tree


def maps_group() -> bpy.types.NodeTree:
    """The maps group: base specular and gloss plus each layer's gain; reflection as it is."""
    name = ROAD_GROUP_PREFIX + "maps"
    graph, inputs, out = new_group(name, _contract(name))
    spec, gloss = inputs["Specular"], inputs["Gloss"]
    for layer in RECIPE.maps_gain:
        title = layer.capitalize()
        spec = graph.math("MULTIPLY_ADD", inputs[title], inputs[f"{title} specular"], spec)
        gloss = graph.math("MULTIPLY_ADD", inputs[title], inputs[f"{title} gloss"], gloss)
    graph.feed(graph.combine(spec, gloss, inputs["Reflection"]), out.inputs["Maps"])
    return graph.tree


def height_group() -> bpy.types.NodeTree:
    """The height group: the sum of each layer times its height, metres."""
    name = ROAD_GROUP_PREFIX + "height"
    graph, inputs, out = new_group(name, _contract(name))
    height: Any = 0.0
    for layer in RECIPE.height_m:
        title = layer.capitalize()
        height = graph.math("MULTIPLY_ADD", inputs[title], inputs[f"{title} height"], height)
    graph.feed(height, out.inputs["Height"])
    return graph.tree


def normal_group() -> bpy.types.NodeTree:
    """The normal group: slopes by central differences, exaggerated, as a normal map colour."""
    name = ROAD_GROUP_PREFIX + "normal"
    graph, inputs, out = new_group(name, _contract(name))
    span = graph.math("MULTIPLY", inputs["Texel"], 2.0)
    tilt = []
    for low, high in (("Left", "Right"), ("Down", "Up")):
        slope = graph.math("DIVIDE", graph.math("SUBTRACT", inputs[high], inputs[low]), span)
        tilt.append(graph.math("MULTIPLY", slope, graph.math("MULTIPLY", inputs["Gain"], -1.0)))
    vector = graph.node("ShaderNodeCombineXYZ")
    graph.feed(tilt[0], vector.inputs["X"])
    graph.feed(tilt[1], vector.inputs["Y"])
    graph.feed(1.0, vector.inputs["Z"])
    unit = graph.vector("NORMALIZE", vector.outputs["Vector"], (0.0, 0.0, 0.0))
    colour = graph.vector("ADD", graph.vector("SCALE", unit, 0.5), (0.5, 0.5, 0.5))
    graph.feed(colour, out.inputs["Normal"])
    return graph.tree


def to_linear_group() -> bpy.types.NodeTree:
    """The sRGB curve, channel by channel: a colour in a texture's units to linear light."""
    graph, inputs, out = new_group(TO_LINEAR, _contract(TO_LINEAR))
    channels = []
    for channel in graph.split(inputs["Colour"]):
        line = graph.math("DIVIDE", channel, SRGB_SLOPE)
        lifted = graph.math("DIVIDE", graph.math("ADD", channel, SRGB_OFFSET), SRGB_SCALE)
        curve = graph.math("POWER", lifted, SRGB_POWER)
        below = graph.math("LESS_THAN", channel, SRGB_KNEE)
        channels.append(graph.mix(below, curve, line, "FLOAT"))
    graph.feed(graph.combine(*channels), out.inputs["Linear"])
    return graph.tree


def feed_fields(graph: Graph, masks: bpy.types.Node, node: bpy.types.Node) -> None:
    """Links each wear field output of `masks` to the input of `node` with the same name."""
    for field in ROAD_FIELDS:
        title = field.capitalize()
        if title in node.inputs:
            graph.feed(masks.outputs[title], node.inputs[title])
