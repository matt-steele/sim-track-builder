"""Tier 1 materials: the road as the kn5 draws it, flat colours for the rest.

The road material mirrors the kn5's `ksPerPixelMultiMap_NMDetail` road: the CC0
asphalt pack tiles over the road (the atlas UVs times the detail multiplier), times the
wear colour over the wear's neutral and the AO baked into the atlas; the wear's macro
normal map adds to the pack's detail normal, and the wear's gloss sets the roughness.
Where the wear's alpha paints lines, the detail fades to white, as in AC's shader.
So the `.blend` previews what AC will show.
"""

from __future__ import annotations

import bpy
import numpy as np

from stb_plus.blender.bake import AO_NODE, ATLAS_UV
from stb_plus.blender.bake_slots import add_slots_node
from stb_plus.build import NEUTRAL, RoadLook, WearMaps
from stb_plus.core import decode_dds

ROAD_SHADER = "ksPerPixelMultiMap_NMDetail"
"""The stock shader the road's slots are baked for."""
AO_GAMMA = 2.2
"""How hard the baked AO darkens the road's colour: the AO is raised to this before it
multiplies the (linear) colour, which matches the look tuned when the two were
multiplied as stored bytes."""
ASPHALT_ROUGHNESS = (0.95, 0.45)
"""Roughness of the road at no gloss and at full gloss (the wear maps' green)."""
WEAR_IMAGES = {
    "colour": "stb_road_wear",
    "normal": "stb_road_wear_nm",
    "maps": "stb_road_maps",
    "alpha": "stb_road_paint",
}
"""Blender image names of the three wear maps (packed into the .blend)."""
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

    Its slots node (`bake_slots`) is fed the atlas maps the kn5 carries: the wear
    colour times the AO, the paint as alpha, the wear normal and the maps.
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
    # Step 2: colour = pack detail x AO x wear colour / neutral.
    detail = _image_node(tree, pack_image(look, "detail", True), scale)
    ao_node = _image_node(tree, ao, atlas)
    ao_node.name = AO_NODE
    # why: the AO is coarser than the wear maps; its edge texels are held, not wrapped.
    ao_node.extension = "EXTEND"
    wear = look.wear or _neutral_wear()
    colour = _image_node(tree, array_image(WEAR_IMAGES["colour"], wear.colour, True), atlas)
    # The paint (wear alpha) draws its own colour: the detail fades to white under it.
    paint = _image_node(tree, array_image(WEAR_IMAGES["alpha"], _grey(wear.alpha), False), atlas)
    grain = _paint_mix(tree, detail.outputs["Color"], paint.outputs["Color"])
    shaded = _multiply(tree, grain, ao_node.outputs["Color"])
    shaded = _multiply(tree, shaded, colour.outputs["Color"], 1.0 / NEUTRAL)
    tree.links.new(shaded, shader.inputs["Base Color"])
    # Step 3: normals (pack detail plus wear macro) and roughness from the wear gloss.
    detail_nm = _image_node(tree, pack_image(look, "detailNormal", False), scale)
    wear_nm = _image_node(tree, array_image(WEAR_IMAGES["normal"], wear.normal, False), atlas)
    tree.links.new(_normal(tree, detail_nm, wear_nm), shader.inputs["Normal"])
    maps = _image_node(tree, array_image(WEAR_IMAGES["maps"], wear.maps, False), atlas)
    tree.links.new(_roughness(tree, maps), shader.inputs["Roughness"])
    worn = {"colour": colour, "paint": paint, "normal": wear_nm, "maps": maps}
    _road_slots(material, ao_node, worn if look.wear is not None else worn | {"colour": None})
    return material


def _road_slots(
    material: bpy.types.Material, ao: bpy.types.Node, worn: dict[str, bpy.types.Node | None]
) -> None:
    """Adds the road's slots node, fed what the kn5's atlas textures are baked from.

    `worn` holds the wear image nodes by role; a `colour` of None is an unworn road,
    whose diffuse is the AO alone. The shader tiles the detail itself, so it is not here.
    """
    tree = material.node_tree
    slots = add_slots_node(material, ROAD_SHADER)
    occlusion = tree.nodes.new("ShaderNodeGamma")
    occlusion.inputs["Gamma"].default_value = AO_GAMMA
    tree.links.new(ao.outputs["Color"], occlusion.inputs["Color"])
    shade = occlusion.outputs["Color"]
    colour = worn["colour"]
    if colour is not None:
        shade = _multiply(tree, colour.outputs["Color"], shade)
    tree.links.new(shade, slots.inputs["txDiffuse"])
    for role, name in (("paint", "txDiffuseAlpha"), ("normal", "txNormal"), ("maps", "txMaps")):
        node = worn[role]
        if node is not None:
            tree.links.new(node.outputs["Color"], slots.inputs[name])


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


def _grey(values: np.ndarray) -> np.ndarray:
    """A (rows, cols) uint8 image as (rows, cols, 3), the same value in each channel."""
    return np.repeat(values[:, :, None], 3, axis=2)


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
    tree: bpy.types.NodeTree, detail: bpy.types.Node, wear: bpy.types.Node
) -> bpy.types.NodeSocket:
    """A Normal Map output from the sum of two tangent-space maps' tilts."""
    # Each map's tilt is its colour minus 0.5; the sum, plus 0.5, is one map again.
    total = tree.nodes.new("ShaderNodeVectorMath")
    total.operation = "ADD"
    tree.links.new(detail.outputs["Color"], total.inputs[0])
    tree.links.new(wear.outputs["Color"], total.inputs[1])
    centred = tree.nodes.new("ShaderNodeVectorMath")
    centred.operation = "SUBTRACT"
    centred.inputs[1].default_value = (0.5, 0.5, 0.0)
    tree.links.new(total.outputs["Vector"], centred.inputs[0])
    normal = tree.nodes.new("ShaderNodeNormalMap")
    normal.uv_map = ATLAS_UV
    tree.links.new(centred.outputs["Vector"], normal.inputs["Color"])
    return normal.outputs["Normal"]


def _roughness(tree: bpy.types.NodeTree, maps: bpy.types.Node) -> bpy.types.NodeSocket:
    """Roughness from the maps' gloss (green): rough at no gloss, smoother at full."""
    split = tree.nodes.new("ShaderNodeSeparateColor")
    tree.links.new(maps.outputs["Color"], split.inputs["Color"])
    remap = tree.nodes.new("ShaderNodeMapRange")
    remap.inputs["To Min"].default_value = ASPHALT_ROUGHNESS[0]
    remap.inputs["To Max"].default_value = ASPHALT_ROUGHNESS[1]
    tree.links.new(split.outputs["Green"], remap.inputs["Value"])
    return remap.outputs["Result"]


def _neutral_wear() -> WearMaps:
    """One-texel wear maps that change nothing (a build without wear)."""
    one = np.full((1, 1, 3), round(NEUTRAL * 255), dtype=np.uint8)
    flat_normal = np.full((1, 1, 3), (128, 128, 255), dtype=np.uint8)
    return WearMaps(one, flat_normal, one, np.zeros((1, 1), dtype=np.uint8))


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
