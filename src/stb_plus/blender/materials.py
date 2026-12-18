"""Tier 1 materials: the road as the kn5 draws it, flat colours for the rest.

The road material is the layered road (`road_layers`: the wear masks through the
road's node groups) and previews the kn5's `ksPerPixelMultiMap_NMDetail` road: the
CC0 asphalt pack tiles over the road (the atlas UVs times the detail multiplier),
times the layered colour over the wear's neutral and the AO baked into the atlas; the
baked relief adds to the pack's detail normal, and the layers' gloss sets the
roughness. Where the paint draws, the detail fades to white, as in AC's shader. So
the `.blend` previews what AC will show, and the slots bake from the same layers.
"""

from __future__ import annotations

import bpy
import numpy as np

from stb_plus.blender.bake import AO_NODE, ATLAS_UV
from stb_plus.blender.bake_slots import add_slots_node
from stb_plus.blender.road_layers import layered_road, to_linear
from stb_plus.build import RoadLook
from stb_plus.core import decode_dds
from stb_plus.surface import NEUTRAL

ROAD_SHADER = "ksPerPixelMultiMap_NMDetail"
"""The stock shader the road's slots are baked for."""
ASPHALT_ROUGHNESS = (0.95, 0.45)
"""Roughness of the road at no gloss and at full gloss (the wear maps' green)."""
CHANNELS = 4
"""Blender images hold RGBA."""
SURFACE_COLOURS = {
    "ROAD": (0.08, 0.08, 0.085, 1.0),
    "PIT": (0.1, 0.1, 0.105, 1.0),
    "KERB": (0.6, 0.12, 0.1, 1.0),
    "GRASS": (0.22, 0.26, 0.12, 1.0),
    "RUNOFF": (0.16, 0.16, 0.16, 1.0),
    "GRAVEL": (0.45, 0.4, 0.33, 1.0),
    "SAND": (0.62, 0.53, 0.38, 1.0),
    "WALL": (0.55, 0.55, 0.55, 1.0),
}
"""Flat colours for physics surfaces shown as context."""
DEFAULT_COLOUR = (0.5, 0.5, 0.5, 1.0)


def array_image(name: str, rgb: np.ndarray, colour: bool) -> bpy.types.Image:
    """A packed Blender image from uint8 `rgb` (rows, cols, 3), first row at v = 0.

    `colour` False stores it as Non-Color data (normals, maps).
    """
    rows, cols = rgb.shape[:2]
    image = bpy.data.images.new(name, cols, rows, alpha=False)
    image.colorspace_settings.name = "sRGB" if colour else "Non-Color"
    pixels = np.ones((rows, cols, CHANNELS), dtype=np.float32)
    pixels[:, :, :3] = rgb.astype(np.float32) / 255.0
    image.pixels.foreach_set(pixels.ravel())
    image.pack()
    return image


def pack_image(look: RoadLook, role: str, colour: bool) -> bpy.types.Image:
    """The style pack's texture of `role`, decoded from its DDS with its first row at v = 0.

    That is the kn5's own orientation (Direct3D's first texel is UV (0, 0)), so the
    preview tiles the asphalt exactly as AC does.
    """
    top = decode_dds(look.pack.textures[role].data)[0]
    return array_image(f"stb_pack_{role}", top[:, :, :3], colour)


def asphalt(ao: bpy.types.Image, look: RoadLook, detail_multiplier: float) -> bpy.types.Material:
    """The road material (see the module note); the AO bake writes through `AO_NODE`.

    Its slots node (`bake_slots`) is fed what the kn5's atlas textures are baked from:
    the layered road (`road_layers`) times the AO, its paint as alpha, its relief as
    the normal map and its maps. An unworn road's diffuse is the AO alone. Raises
    ValueError for wear maps that do not carry their masks.
    """
    material = bpy.data.materials.new("stb_asphalt")
    material.use_nodes = True
    tree = material.node_tree
    shader = tree.nodes["Principled BSDF"]
    # Step 1: the atlas UVs, and the same UVs scaled so the pack tiles every `tileM`.
    atlas = tree.nodes.new("ShaderNodeUVMap")
    atlas.uv_map = ATLAS_UV
    scale = tree.nodes.new("ShaderNodeVectorMath")
    scale.operation = "SCALE"
    scale.inputs["Scale"].default_value = detail_multiplier
    tree.links.new(atlas.outputs["UV"], scale.inputs[0])
    # Step 2: the pack's detail and the AO the bake fills.
    detail = _image_node(tree, pack_image(look, "detail", True), scale)
    ao_node = _image_node(tree, ao, atlas)
    ao_node.name = AO_NODE
    # why: the AO is coarser than the wear maps; its edge texels are held, not wrapped.
    ao_node.extension = "EXTEND"
    slots = add_slots_node(material, ROAD_SHADER)
    occlusion = ao_node.outputs["Color"]
    if look.wear is None:
        tree.links.new(to_linear(tree, occlusion), slots.inputs["txDiffuse"])
        tree.links.new(
            _multiply(tree, detail.outputs["Color"], occlusion), shader.inputs["Base Color"]
        )
        return material
    if look.wear.layers is None:
        raise ValueError("the road's wear maps carry no masks to build the layered material from")
    nodes = {"atlas": atlas, "scale": scale, "detail": detail, "ao": ao_node, "slots": slots}
    _worn(material, look, nodes)
    return material


def _worn(material: bpy.types.Material, look: RoadLook, nodes: dict[str, bpy.types.Node]) -> None:
    """The layered road, times the AO, into the slots, and the preview of what AC draws.

    `nodes` are the material's atlas UV, scaled UV, detail, AO and slots nodes.
    """
    tree = material.node_tree
    shader = tree.nodes["Principled BSDF"]
    occlusion, slots = nodes["ao"].outputs["Color"], nodes["slots"]
    # Step 1: the layered road, times the AO, into the slots.
    road = layered_road(tree, look.wear.layers, nodes["atlas"].outputs["UV"])
    tree.links.new(
        to_linear(tree, _multiply(tree, road.colour, occlusion)), slots.inputs["txDiffuse"]
    )
    tree.links.new(road.alpha, slots.inputs["txDiffuseAlpha"])
    tree.links.new(road.normal, slots.inputs["txNormal"])
    tree.links.new(road.maps, slots.inputs["txMaps"])
    # Step 2: the preview, as AC draws it: the detail (faded under paint) x AO x wear.
    grain = _paint_mix(tree, nodes["detail"].outputs["Color"], road.alpha)
    shaded = _multiply(tree, grain, occlusion)
    shaded = _multiply(tree, shaded, to_linear(tree, road.colour), 1.0 / NEUTRAL)
    tree.links.new(shaded, shader.inputs["Base Color"])
    detail_nm = _image_node(tree, pack_image(look, "detailNormal", False), nodes["scale"])
    tree.links.new(_normal(tree, detail_nm.outputs["Color"], road.normal), shader.inputs["Normal"])
    tree.links.new(_roughness(tree, road.maps), shader.inputs["Roughness"])


def _image_node(
    tree: bpy.types.NodeTree, image: bpy.types.Image, uv: bpy.types.Node
) -> bpy.types.Node:
    """An image texture node reading `image` at the vector output of `uv`."""
    node = tree.nodes.new("ShaderNodeTexImage")
    node.image = image
    tree.links.new(uv.outputs[0], node.inputs["Vector"])
    return node


def _multiply(
    tree: bpy.types.NodeTree, a: bpy.types.NodeSocket, b: bpy.types.NodeSocket, gain: float = 1.0
) -> bpy.types.NodeSocket:
    """The colour socket `a` x `b` x `gain`."""
    mix = tree.nodes.new("ShaderNodeMix")
    mix.data_type = "RGBA"
    mix.blend_type = "MULTIPLY"
    mix.inputs["Factor"].default_value = 1.0
    tree.links.new(a, mix.inputs["A"])
    tree.links.new(b, mix.inputs["B"])
    if gain == 1.0:
        return mix.outputs["Result"]
    boost = tree.nodes.new("ShaderNodeVectorMath")
    boost.operation = "SCALE"
    boost.inputs["Scale"].default_value = gain
    tree.links.new(mix.outputs["Result"], boost.inputs[0])
    return boost.outputs["Vector"]


def _paint_mix(
    tree: bpy.types.NodeTree, detail: bpy.types.NodeSocket, paint: bpy.types.NodeSocket
) -> bpy.types.NodeSocket:
    """The detail colour mixed towards white by the paint alpha, as AC's shader does."""
    mix = tree.nodes.new("ShaderNodeMix")
    mix.data_type = "RGBA"
    mix.blend_type = "MIX"
    tree.links.new(paint, mix.inputs["Factor"])
    tree.links.new(detail, mix.inputs["A"])
    mix.inputs["B"].default_value = (1.0, 1.0, 1.0, 1.0)
    return mix.outputs["Result"]


def _normal(
    tree: bpy.types.NodeTree, detail: bpy.types.NodeSocket, wear: bpy.types.NodeSocket
) -> bpy.types.NodeSocket:
    """A Normal Map output from the sum of two tangent-space maps' tilts."""
    # Each map's tilt is its colour minus 0.5; the sum, plus 0.5, is one map again.
    total = tree.nodes.new("ShaderNodeVectorMath")
    total.operation = "ADD"
    tree.links.new(detail, total.inputs[0])
    tree.links.new(wear, total.inputs[1])
    centred = tree.nodes.new("ShaderNodeVectorMath")
    centred.operation = "SUBTRACT"
    centred.inputs[1].default_value = (0.5, 0.5, 0.0)
    tree.links.new(total.outputs["Vector"], centred.inputs[0])
    normal = tree.nodes.new("ShaderNodeNormalMap")
    normal.uv_map = ATLAS_UV
    tree.links.new(centred.outputs["Vector"], normal.inputs["Color"])
    return normal.outputs["Normal"]


def _roughness(tree: bpy.types.NodeTree, maps: bpy.types.NodeSocket) -> bpy.types.NodeSocket:
    """Roughness from the maps' gloss (green): rough at no gloss, smoother at full."""
    split = tree.nodes.new("ShaderNodeSeparateColor")
    tree.links.new(maps, split.inputs["Color"])
    remap = tree.nodes.new("ShaderNodeMapRange")
    remap.inputs["To Min"].default_value = ASPHALT_ROUGHNESS[0]
    remap.inputs["To Max"].default_value = ASPHALT_ROUGHNESS[1]
    tree.links.new(split.outputs["Green"], remap.inputs["Value"])
    return remap.outputs["Result"]


def flat(name: str, colour: tuple[float, float, float, float]) -> bpy.types.Material:
    """A plain material of one colour (reused if it exists)."""
    material = bpy.data.materials.get(name) or bpy.data.materials.new(name)
    material.use_nodes = True
    material.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = colour
    material.diffuse_color = colour
    return material


def surface_material(surface: str) -> bpy.types.Material:
    """The flat context material for a physics surface key."""
    return flat(f"stb_surface_{surface.lower()}", SURFACE_COLOURS.get(surface, DEFAULT_COLOUR))
