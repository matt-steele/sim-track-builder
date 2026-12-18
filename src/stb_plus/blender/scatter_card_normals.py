"""Plant cards' normal maps, rendered from the full scan (Matt's bake rule).

An offline chore beside `scatter_assets`: after a plant's colour pictures, the same
cameras render it again with every material showing the direction its surface
faces, in the camera's frame, instead of its colour. The scan's own leaf normal maps
are kept, and cut-out leaves stay cut out (the material's alpha mixes in a
transparent surface, as in the colour render), so each texel holds the normal of the
very leaf its colour came from.

The camera's frame is the card plane's: right along +u, up the picture along -v.
So the pictures are tangent-space maps in the build's convention (red along +u,
green along +v of the kn5's UVs, blue out of the plane) for a flat plane. On the
card, whose normals lean out like a dome (`stb_plus.scatter.cards`), the map adds the
leaves' detail to that dome.
"""

from __future__ import annotations

import bpy

NORMAL_SUFFIX = "_normal"
"""Ends the file name of a view's normal picture (`<name>_<view>_normal.png`)."""
ENCODE_SCALE = (0.5, -0.5, -0.5)
ENCODE_OFFSET = (0.5, 0.5, 0.5)
"""Camera-frame normal to colour: x right to red, y up to green turned round (green
along +v, down the picture), z to blue turned round (Cycles' camera frame looks
along +z, so a surface facing the camera has z = -1)."""
VIEW_TRANSFORM = "Raw"
"""Colours are written as rendered: the picture holds data, not a look."""
COLOUR_DEPTH = "8"
"""Bits per channel of the pictures, as the pack's PNG reader takes them."""


def show_normals(objects: list[bpy.types.Object]) -> None:
    """Makes every material of `objects` show its camera-frame normal as its colour."""
    materials = {slot.material for obj in objects for slot in obj.material_slots}
    for material in [m for m in materials if m is not None]:
        material.use_nodes = True
        _normal_surface(material.node_tree)


def _normal_surface(tree: bpy.types.NodeTree) -> None:
    """Points the tree's output at an emission of the encoded normal, cut out by its alpha.

    The normal is the principled shader's own (its normal map) when it has one linked,
    else the surface's; the alpha is the shader's alpha, 1 without a principled shader.
    """
    nodes, links = tree.nodes, tree.links
    shader = next((n for n in nodes if n.type == "BSDF_PRINCIPLED"), None)
    # Step 1: the normal the surface is shaded with, in the camera's frame.
    linked = shader is not None and shader.inputs["Normal"].is_linked
    if linked:
        normal = shader.inputs["Normal"].links[0].from_socket
    else:
        normal = nodes.new("ShaderNodeNewGeometry").outputs["Normal"]
    transform = nodes.new("ShaderNodeVectorTransform")
    transform.vector_type, transform.convert_from, transform.convert_to = (
        "NORMAL",
        "WORLD",
        "CAMERA",
    )
    links.new(normal, transform.inputs["Vector"])
    # Step 2: from -1..1 to a colour, green turned round.
    encode = nodes.new("ShaderNodeVectorMath")
    encode.operation = "MULTIPLY_ADD"
    links.new(transform.outputs["Vector"], encode.inputs[0])
    encode.inputs[1].default_value, encode.inputs[2].default_value = ENCODE_SCALE, ENCODE_OFFSET
    emission = nodes.new("ShaderNodeEmission")
    links.new(encode.outputs["Vector"], emission.inputs["Color"])
    # Step 3: transparent where the leaf is cut out, as the colour render was.
    mix = nodes.new("ShaderNodeMixShader")
    if shader is not None and shader.inputs["Alpha"].is_linked:
        links.new(shader.inputs["Alpha"].links[0].from_socket, mix.inputs["Fac"])
    else:
        alpha = 1.0 if shader is None else float(shader.inputs["Alpha"].default_value)
        mix.inputs["Fac"].default_value = alpha
    links.new(nodes.new("ShaderNodeBsdfTransparent").outputs["BSDF"], mix.inputs[1])
    links.new(emission.outputs["Emission"], mix.inputs[2])
    output = next((n for n in nodes if n.type == "OUTPUT_MATERIAL" and n.is_active_output), None)
    if output is None:
        output = nodes.new("ShaderNodeOutputMaterial")
    links.new(mix.outputs["Shader"], output.inputs["Surface"])


def normal_settings(scene: bpy.types.Scene) -> None:
    """Render settings for the normal pictures: data as rendered, no denoising, no sky."""
    scene.view_settings.view_transform = VIEW_TRANSFORM
    scene.render.dither_intensity = 0.0
    scene.render.image_settings.color_depth = COLOUR_DEPTH
    scene.cycles.use_denoising = False
    if scene.world is not None and scene.world.use_nodes:
        scene.world.node_tree.nodes["Background"].inputs[1].default_value = 0.0
