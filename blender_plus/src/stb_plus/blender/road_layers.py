"""The road surface as a layered material: the wear masks wired through the road's groups (FR-35).

`layered_road` adds to a material's tree everything the road's three atlas slots are
baked from (`bake_slots`), built from the wear masks (`stb_plus.surface`) and the
road's node groups (`road_groups`):

- colour: the asphalt multiplier (tone, rubber, marbles, marks, joints, cracks,
  sealant, dust) with the paint left on top, times `NEUTRAL`, in the texture's units;
- alpha: the paint left times the paint's alpha;
- maps: specular, gloss and reflection;
- normal: the relief baked to a normal map. The surface's height (long waves, ruts
  under the rubber, sealant ridges, sunken patches and cracks, the paint's thickness)
  is read one texel either side along u and v, and its slopes become the normal: the
  high-resolution surface detail baked down onto the low road (Matt's rule).

The mask images are packed into the .blend, so a person can see and paint the layers.
"""

from __future__ import annotations

from dataclasses import dataclass

import bpy
import numpy as np

from stb_plus.blender.road_groups import (
    asphalt_group,
    feed_fields,
    height_group,
    maps_group,
    masks_group,
    normal_group,
    paint_group,
    to_linear_group,
)
from stb_plus.blender.road_nodes import Graph
from stb_plus.surface import MASK_IMAGES, NEUTRAL, TO_LINEAR, RoadLayers

MASK_IMAGE = "stb_road_mask_{}"
"""Blender image name of each mask image, by its `MASK_IMAGES` name."""
NEIGHBOURS = {"Left": (-1, 0), "Right": (1, 0), "Down": (0, -1), "Up": (0, 1)}
"""The texels whose heights the normal reads, as steps in u and v."""


@dataclass(frozen=True)
class LayeredSockets:
    """The layered road's outputs in a material's tree: what the slots bake from."""

    colour: bpy.types.NodeSocket
    alpha: bpy.types.NodeSocket
    maps: bpy.types.NodeSocket
    normal: bpy.types.NodeSocket


def mask_images(layers: RoadLayers) -> dict[str, bpy.types.Image]:
    """Packed Blender images of the masks, first row v = 0, by `MASK_IMAGES` name.

    Data, not colour, and channel packed: the alpha is a field of its own, never a
    coverage that would scale the other channels.
    """
    images = {}
    for name in MASK_IMAGES:
        pixels = layers.images[name]
        rows, cols = pixels.shape[:2]
        title = MASK_IMAGE.format(name)
        old = bpy.data.images.get(title)
        if old is not None:
            bpy.data.images.remove(old)
        image = bpy.data.images.new(title, cols, rows, alpha=True)
        image.colorspace_settings.name = "Non-Color"
        image.alpha_mode = "CHANNEL_PACKED"
        image.pixels.foreach_set((pixels.astype(np.float32) / 255.0).ravel())
        image.pack()
        images[name] = image
    return images


def layered_road(
    tree: bpy.types.NodeTree, layers: RoadLayers, uv: bpy.types.NodeSocket
) -> LayeredSockets:
    """Adds the layered road to `tree`, reading the masks at `uv`; returns its outputs."""
    # Step 1: the groups, with the masks group sampling this road's images.
    graph = Graph(tree)
    masks_tree = masks_group(mask_images(layers))
    trees = {
        "asphalt": asphalt_group(), "paint": paint_group(), "maps": maps_group(),
        "height": height_group(), "normal": normal_group(),
    }  # fmt: skip
    # Step 2: colour, alpha and maps from the masks at the texel itself.
    masks = graph.group(masks_tree)
    graph.feed(uv, masks.inputs["UV"])
    nodes = {name: graph.group(trees[name]) for name in ("asphalt", "paint", "maps")}
    for node in nodes.values():
        feed_fields(graph, masks, node)
    painted = masks.outputs["Painted"]
    surface = graph.mix(
        painted, nodes["asphalt"].outputs["Colour"], nodes["paint"].outputs["Colour"]
    )
    colour = graph.vector("SCALE", surface, NEUTRAL)
    # Step 3: the normal from the heights one texel either side.
    normal = graph.group(trees["normal"])
    normal.inputs["Texel"].default_value = layers.texel_m
    for side, (du, dv) in NEIGHBOURS.items():
        offset = graph.vector("ADD", uv, (du / layers.side, dv / layers.side, 0.0))
        there = graph.group(masks_tree)
        graph.feed(offset, there.inputs["UV"])
        height = graph.group(trees["height"])
        feed_fields(graph, there, height)
        graph.feed(height.outputs["Height"], normal.inputs[side])
    return LayeredSockets(
        colour,
        nodes["paint"].outputs["Alpha"],
        nodes["maps"].outputs["Maps"],
        normal.outputs["Normal"],
    )


def to_linear(tree: bpy.types.NodeTree, colour: bpy.types.NodeSocket) -> bpy.types.NodeSocket:
    """`colour` (in a texture's units) as linear light, through the sRGB curve group."""
    graph = Graph(tree)
    group = bpy.data.node_groups.get(TO_LINEAR) or to_linear_group()
    node = graph.group(group)
    graph.feed(colour, node.inputs["Colour"])
    return node.outputs["Linear"]
