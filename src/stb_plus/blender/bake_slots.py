"""Baking a node material to its stock shader's texture slots with Cycles (FR-33).

A material that reaches the game ends in a slots node group (`stb_plus.bake`): its
inputs are the stock shader's baked slots, and inside it a Principled shader previews
them. Each slot is baked by wiring whatever feeds its input to an emission shader for
the length of the bake, so the image holds the graph's own values with no lighting,
at one sample, the same on every machine. A slot's alpha is baked the same way and
joined on. Colour slots are stored sRGB, as the kn5's textures are; data slots as-is.
"""

from __future__ import annotations

from dataclasses import dataclass

import bpy
import numpy as np

from stb_plus.bake import GroupInput, Slot, group_contract, group_name, stock_slots
from stb_plus.bake.slots import ALPHA_SUFFIX

BAKE_IMAGE = "stb_bake_{}"
"""Name of a slot's baked image (packed into the .blend), by slot name."""
BAKE_MARGIN_PX = 8
"""Texels each UV island is extended by, so filtering and mips stay inside the bake."""
CHANNELS = 4
"""Blender images hold RGBA."""
SOCKET_TYPES = {"RGBA": "NodeSocketColor", "VALUE": "NodeSocketFloat"}
"""Blender's interface socket type of each contract input kind."""


@dataclass(frozen=True)
class BakeTarget:
    """Where a bake lands: the objects, their UV layer and the image's side in texels."""

    objects: list[bpy.types.Object]
    uv: str
    side: int


def slots_group(shader: str) -> bpy.types.NodeTree:
    """The slots node group of `shader`, built to its contract on first use.

    Inside, a Principled shader previews the slots a viewport can show: `txDiffuse`
    as the base colour and `txNormal` as a tangent-space normal map.
    """
    name = group_name(shader)
    tree = bpy.data.node_groups.get(name)
    if tree is not None:
        return tree
    tree = bpy.data.node_groups.new(name, "ShaderNodeTree")
    for item in group_contract(shader):
        socket = tree.interface.new_socket(
            item.name, in_out="INPUT", socket_type=SOCKET_TYPES[item.kind]
        )
        socket.default_value = item.default if item.kind == "RGBA" else item.default[0]
        if item.kind == "VALUE":
            socket.min_value, socket.max_value = item.low, item.high
    tree.interface.new_socket("Shader", in_out="OUTPUT", socket_type="NodeSocketShader")
    inputs, outputs = tree.nodes.new("NodeGroupInput"), tree.nodes.new("NodeGroupOutput")
    shader_node = tree.nodes.new("ShaderNodeBsdfPrincipled")
    tree.links.new(shader_node.outputs["BSDF"], outputs.inputs["Shader"])
    names = {slot.name for slot in stock_slots(shader)}
    if "txDiffuse" in names:
        tree.links.new(inputs.outputs["txDiffuse"], shader_node.inputs["Base Color"])
    if "txNormal" in names:
        normal = tree.nodes.new("ShaderNodeNormalMap")
        tree.links.new(inputs.outputs["txNormal"], normal.inputs["Color"])
        tree.links.new(normal.outputs["Normal"], shader_node.inputs["Normal"])
    return tree


def read_contract(tree: bpy.types.NodeTree) -> tuple[GroupInput, ...]:
    """The inputs a slots node group really has, for `stb_plus.bake.contract_problems`."""
    found = []
    for item in tree.interface.items_tree:
        if item.item_type != "SOCKET" or item.in_out != "INPUT":
            continue
        if item.socket_type == "NodeSocketColor":
            default = tuple(round(float(v), 6) for v in item.default_value)
            found.append(GroupInput(item.name, "RGBA", 0.0, 1.0, default))
        else:
            default = (round(float(item.default_value), 6),)
            found.append(GroupInput(item.name, "VALUE", item.min_value, item.max_value, default))
    return tuple(found)


def slots_material(name: str, shader: str) -> tuple[bpy.types.Material, bpy.types.Node]:
    """A new node material ending in `shader`'s slots group; returns it and the group node.

    The caller links its graph to the group node's inputs.
    """
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    tree = material.node_tree
    tree.nodes.clear()
    node = tree.nodes.new("ShaderNodeGroup")
    node.node_tree = slots_group(shader)
    node.name = node.node_tree.name
    output = tree.nodes.new("ShaderNodeOutputMaterial")
    tree.links.new(node.outputs["Shader"], output.inputs["Surface"])
    material["stb_shader"] = shader
    return material, node


def slots_node(material: bpy.types.Material, shader: str) -> bpy.types.Node:
    """The slots group node of `shader` in `material`. Raises ValueError without one."""
    wanted = group_name(shader)
    for node in material.node_tree.nodes:
        if node.bl_idname == "ShaderNodeGroup" and node.node_tree and node.node_tree.name == wanted:
            return node
    raise ValueError(f"material {material.name} has no {wanted} node group to bake from")


def bake_slots(target: BakeTarget, shader: str) -> dict[str, np.ndarray]:
    """Bakes every slot of `shader` from the target's materials; uint8 arrays by slot name.

    Each array is (side, side, 3) or, for a slot with an alpha, (side, side, 4), its
    first row at v = 0 (the kn5's top row). The images stay packed in the .blend.
    """
    baked = {}
    for slot in stock_slots(shader):
        image = _slot_image(slot, target.side)
        rgb = _bake_input(target, shader, slot.name, image)
        if slot.alpha is not None:
            # why: an emission bake carries colour only, so the alpha is a bake of its own.
            alpha = _bake_input(
                target, shader, slot.name + ALPHA_SUFFIX, _slot_image(None, target.side)
            )
            rgb = np.dstack([rgb, alpha[:, :, 0]])
        baked[slot.name] = rgb
    scratch = bpy.data.images.get(BAKE_IMAGE.format("scratch"))
    if scratch is not None:
        bpy.data.images.remove(scratch)
    return baked


def _slot_image(slot: Slot | None, side: int) -> bpy.types.Image:
    """A fresh square image for `slot` (None: the scratch image an alpha is baked to)."""
    name = BAKE_IMAGE.format(slot.name if slot is not None else "scratch")
    old = bpy.data.images.get(name)
    if old is not None:
        bpy.data.images.remove(old)
    image = bpy.data.images.new(name, side, side, alpha=False)
    image.colorspace_settings.name = "sRGB" if slot is not None and slot.colour else "Non-Color"
    return image


def _bake_input(target: BakeTarget, shader: str, name: str, image: bpy.types.Image) -> np.ndarray:
    """Bakes what feeds input `name` of each object's slots group into `image`; uint8 RGB."""
    # Step 1: in every material, an emission of the input's source, and the image to fill.
    undo = []
    materials = {obj.active_material for obj in target.objects}
    for material in materials:
        undo.append(_wire_emission(material, slots_node(material, shader).inputs[name], image))
    for obj in target.objects:
        obj.data.uv_layers.active = obj.data.uv_layers[target.uv]
    # Step 2: one emission sample a texel on the CPU: no light, no noise.
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = 1
    scene.render.bake.margin = BAKE_MARGIN_PX
    scene.render.bake.use_clear = True
    try:
        select_only(target.objects)
        bpy.ops.object.bake(type="EMIT", target="IMAGE_TEXTURES")
    finally:
        for restore in undo:
            restore()
    if image.name != BAKE_IMAGE.format("scratch"):
        image.pack()
    return image_bytes(image)


def _wire_emission(
    material: bpy.types.Material, socket: bpy.types.NodeSocket, image: bpy.types.Image
):
    """Routes `socket`'s source to the material's surface as emission; returns the undo."""
    tree = material.node_tree
    emission = tree.nodes.new("ShaderNodeEmission")
    if socket.is_linked:
        tree.links.new(socket.links[0].from_socket, emission.inputs["Color"])
    else:
        value = socket.default_value
        colour = tuple(value) if socket.type == "RGBA" else (value, value, value, 1.0)
        emission.inputs["Color"].default_value = colour
    output = next(
        n for n in tree.nodes if n.bl_idname == "ShaderNodeOutputMaterial" and n.is_active_output
    )
    before = output.inputs["Surface"].links[0].from_socket
    tree.links.new(emission.outputs["Emission"], output.inputs["Surface"])
    picture = tree.nodes.new("ShaderNodeTexImage")
    picture.image = image
    tree.nodes.active = picture

    def restore() -> None:
        tree.links.new(before, output.inputs["Surface"])
        tree.nodes.remove(emission)
        tree.nodes.remove(picture)

    return restore


def select_only(objects: list[bpy.types.Object]) -> None:
    """Selects `objects` alone, the first of them active."""
    bpy.ops.object.select_all(action="DESELECT")
    for obj in objects:
        obj.select_set(True)
    bpy.context.view_layer.objects.active = objects[0]


def image_bytes(image: bpy.types.Image) -> np.ndarray:
    """An image's colour as uint8 (height, width, 3), first pixel row (v = 0) first."""
    width, height = image.size
    pixels = np.empty(width * height * CHANNELS, dtype=np.float32)
    image.pixels.foreach_get(pixels)
    rgb = pixels.reshape(height, width, CHANNELS)[:, :, :3]
    return np.asarray(np.rint(np.clip(rgb, 0.0, 1.0) * 255.0), dtype=np.uint8)
