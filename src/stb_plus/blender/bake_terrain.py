"""The terrain material's graph fed to its stock shader's slots, and baked (FR-33).

The terrain's kn5 material is `ksMultilayer_fresnel_nm`: a macro colour (`txDiffuse`)
over four tiled layers weighed by a mask (`txMask`, the fourth weight in its alpha).
Its only normal map is the tiled detail, so the baked relief (`terrain.normal_bake`:
the gullies and ribs the coarse rings lost) has no slot of its own. Here the relief
reaches the game as shade in the macro colour: each texel is darkened by how steep
the lost relief is there, so washes and ribs read at any sun. The slots node is added
to the material `blender.terrain` built, fed from that material's own image nodes.
"""

from __future__ import annotations

import bpy
import numpy as np

from stb_plus.bake import ALPHA_SUFFIX
from stb_plus.blender.bake_slots import BakeTarget, add_slots_node, bake_slots
from stb_plus.blender.objects import UV_LAYER
from stb_plus.blender.terrain import RELIEF_NORMAL
from stb_plus.terrain import TERRAIN_SHADER

TERRAIN_SCOPE = "terrain_"
"""The scope of the terrain's baked images (`BakeTarget.scope`)."""
IMAGE_PREFIX = "stb_terrain_"
"""What `blender.terrain` puts before a kn5 texture's name to name its image."""
RELIEF_SHADE = 0.6
"""How much the steepest lost relief darkens the macro colour: the tone is
1 - RELIEF_SHADE * the sine of the relief's slope."""
FLAT_STORED = 128.0 / 255.0
"""A flat normal's red and green as the 8-bit map stores them."""
TONE_FLOOR = 0.4
"""The darkest tone the relief gives, so a spike in the map cannot blacken the ground."""


def add_terrain_slots(material: bpy.types.Material, samplers: dict[str, str]) -> bpy.types.Node:
    """Adds the terrain's slots node to `material`, fed from its own image nodes.

    `samplers` are the kn5 material's (sampler to texture name): its `txDiffuse` and
    `txMask` name the image nodes to read. A relief normal map in the material shades
    the macro colour. Raises ValueError when the material lacks one of the two images.
    """
    tree = material.node_tree
    macro = _image_node(material, samplers["txDiffuse"])
    mask = _image_node(material, samplers["txMask"])
    # why: the mask's alpha is a fourth weight, not a coverage: colour must not be
    # multiplied by it when the image is sampled.
    mask.image.alpha_mode = "CHANNEL_PACKED"
    slots = add_slots_node(material, TERRAIN_SHADER)
    colour = macro.outputs["Color"]
    relief = next((n for n in tree.nodes if n.label == RELIEF_NORMAL), None)
    if relief is not None:
        colour = _shaded(tree, colour, relief.outputs["Color"])
    tree.links.new(colour, slots.inputs["txDiffuse"])
    tree.links.new(mask.outputs["Color"], slots.inputs["txMask"])
    tree.links.new(mask.outputs["Alpha"], slots.inputs["txMask" + ALPHA_SUFFIX])
    return slots


def _image_node(material: bpy.types.Material, texture: str) -> bpy.types.Node:
    """The image node of `material` that reads the kn5 texture named `texture`."""
    wanted = IMAGE_PREFIX + texture
    for node in material.node_tree.nodes:
        if node.bl_idname == "ShaderNodeTexImage" and node.image and node.image.name == wanted:
            return node
    raise ValueError(f"material {material.name} has no image {wanted} to bake from")


def _shaded(
    tree: bpy.types.NodeTree, colour: bpy.types.NodeSocket, normal: bpy.types.NodeSocket
) -> bpy.types.NodeSocket:
    """`colour` darkened by the slope of the tangent-space `normal` map's texel."""
    nodes, links = tree.nodes, tree.links
    # Step 1: the normal's part in the surface (its red and green about the flat value).
    planar = _vector_math(nodes, "MULTIPLY")
    planar.inputs[1].default_value = (1.0, 1.0, 0.0)
    links.new(normal, planar.inputs[0])
    centred = _vector_math(nodes, "SUBTRACT")
    centred.inputs[1].default_value = (FLAT_STORED, FLAT_STORED, 0.0)
    links.new(planar.outputs["Vector"], centred.inputs[0])
    length = _vector_math(nodes, "LENGTH")
    links.new(centred.outputs["Vector"], length.inputs[0])
    # Step 2: tone = 1 - RELIEF_SHADE * slope sine (the stored length is half of it).
    tone = nodes.new("ShaderNodeMath")
    tone.operation = "MULTIPLY_ADD"
    tone.inputs[1].default_value = -2.0 * RELIEF_SHADE
    tone.inputs[2].default_value = 1.0
    links.new(length.outputs["Value"], tone.inputs[0])
    floor = nodes.new("ShaderNodeMath")
    floor.operation = "MAXIMUM"
    floor.inputs[1].default_value = TONE_FLOOR
    links.new(tone.outputs["Value"], floor.inputs[0])
    shaded = _vector_math(nodes, "SCALE")
    links.new(colour, shaded.inputs[0])
    links.new(floor.outputs["Value"], shaded.inputs["Scale"])
    return shaded.outputs["Vector"]


def _vector_math(nodes: bpy.types.Nodes, operation: str) -> bpy.types.Node:
    """A vector maths node doing `operation`."""
    node = nodes.new("ShaderNodeVectorMath")
    node.operation = operation
    return node


def bake_terrain(
    objects: list[bpy.types.Object], samplers: dict[str, str], side: int
) -> dict[str, np.ndarray]:
    """Bakes the terrain `objects`' material to its slots; uint8 arrays by slot name.

    The objects share one material and the terrain's UV frame. `side` is the mask
    and macro's side (capped as `bake_slots` caps it).
    """
    material = objects[0].material_slots[0].material
    add_terrain_slots(material, samplers)
    return bake_slots(BakeTarget(objects, UV_LAYER, side, TERRAIN_SCOPE), TERRAIN_SHADER)
