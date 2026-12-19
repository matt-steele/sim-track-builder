"""Baking ambient occlusion into the road atlas image with Cycles on the CPU.

The road chunks carry a second UV layer, the road atlas (`stb_plus.build.road_atlas`),
so every road texel has its own place in one square image. The bake writes AO there;
the same image draws the road in the `.blend` and, read back as an array, becomes
the diffuse of the road material in the kn5 (KN5-GAPS item 5).
"""

from __future__ import annotations

from collections.abc import Iterator
from contextlib import contextmanager

import bpy
import numpy as np

from stb_plus.blender.bake_scene import BAKE_MARGIN_PX

AO_IMAGE = "stb_road_ao"
"""Image that receives the baked occlusion (packed into the .blend)."""
ATLAS_UV = "atlas"
"""UV layer of the road chunks holding their atlas UVs."""
AO_NODE = "stb_ao_image"
"""Name of the image node the bake writes through, in the road material."""
AO_SAMPLES = 32
"""Cycles samples per texel."""
AO_DISTANCE_M = 8.0
"""How far occluders count: walls, banks and terrain beside the road."""
CHANNELS = 4
"""Blender images hold RGBA."""
BAKE_LIFT_M = 0.05
"""How far the road is raised (Blender Z) while baking. Grass and run-off meet the road
edge flush, give or take the 1 cm conform tolerance, and rays from the edge texels
would start under them and come back black; a bank that really rises still occludes."""


def ao_image(size: int) -> bpy.types.Image:
    """The AO image, made white (no occlusion) so an unbaked build still draws sanely."""
    image = bpy.data.images.get(AO_IMAGE)
    if image is None:
        image = bpy.data.images.new(AO_IMAGE, size, size, alpha=False)
        image.generated_color = (1.0, 1.0, 1.0, 1.0)
        # why: AO is data, not colour; stored as-is, it reaches the kn5 unchanged.
        image.colorspace_settings.name = "Non-Color"
    return image


def add_uv_layer(obj: bpy.types.Object, name: str, uvs: np.ndarray, faces: np.ndarray) -> None:
    """Adds UV layer `name` to `obj` from per-vertex `uvs`, spread over `faces`' corners."""
    layer = obj.data.uv_layers.new(name=name)
    per_loop = np.asarray(uvs, dtype=np.float32)[np.asarray(faces).ravel()]
    layer.data.foreach_set("uv", per_loop.ravel())


def bake_ao(targets: list[bpy.types.Object], hidden: list[bpy.types.Object]) -> np.ndarray:
    """Bakes AO for `targets` into the AO image; returns it as uint8 (size, size).

    Rows run from v = 0 up, which is the kn5's top row first: Blender puts UV (0, 0)
    at its first pixel, Direct3D at its first texel. `hidden` holds geometry that
    coincides with the targets (the physics road), which would otherwise occlude them
    completely; its render visibility is restored after.
    """
    # Step 1: Cycles on the CPU, AO settings, the atlas layer active for baking.
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = AO_SAMPLES
    scene.render.bake.margin = BAKE_MARGIN_PX
    # why: keep the unbaked texels white, so mips far down the chain stay unoccluded.
    scene.render.bake.use_clear = False
    scene.world = scene.world or bpy.data.worlds.new("stb_world")
    scene.world.light_settings.distance = AO_DISTANCE_M
    ao_nodes = []
    for obj in targets:
        obj.data.uv_layers.active = obj.data.uv_layers[ATLAS_UV]
        nodes = obj.active_material.node_tree.nodes
        nodes.active = nodes[AO_NODE]
        ao_nodes.append(nodes[AO_NODE])
    # Step 2: hide coinciding geometry, lift the road clear of flush ground, bake.
    was_hidden = [obj.hide_render for obj in hidden]
    for obj in hidden:
        obj.hide_render = True
    for obj in targets:
        obj.location.z += BAKE_LIFT_M
    try:
        bpy.ops.object.select_all(action="DESELECT")
        for obj in targets:
            obj.select_set(True)
        bpy.context.view_layer.objects.active = targets[0]
        with detached_outputs(ao_nodes):
            bpy.ops.object.bake(type="AO", target="IMAGE_TEXTURES")
    finally:
        for obj in targets:
            obj.location.z -= BAKE_LIFT_M
        for obj, state in zip(hidden, was_hidden, strict=True):
            obj.hide_render = state
    # Step 3: keep the result in the .blend and hand it back as bytes.
    image = bpy.data.images[AO_IMAGE]
    image.pack()
    return image_grey(image)


@contextmanager
def detached_outputs(nodes: list[bpy.types.Node]) -> Iterator[None]:
    """Unlinks the outputs of `nodes` for the duration, then links them back as they were.

    The bake writes into the image the AO node reads, so while the node feeds the
    material Blender reports a "Circular dependency" for every road chunk. AO does not
    depend on the material, so the bake result is the same without the links.
    """
    # Step 1: note every link leaving the nodes (a material is shared by many chunks).
    trees = {node.id_data for node in nodes}
    names = {node.name for node in nodes}
    saved = [
        (tree, link.from_socket, link.to_socket)
        for tree in trees
        for link in tree.links
        if link.from_node.name in names
    ]
    # Step 2: remove them for the bake, and restore them however it ends.
    for tree, *_ in saved:
        for link in [link for link in tree.links if link.from_node.name in names]:
            tree.links.remove(link)
    try:
        yield
    finally:
        for tree, from_socket, to_socket in saved:
            tree.links.new(from_socket, to_socket)


def image_grey(image: bpy.types.Image) -> np.ndarray:
    """An image's red channel as uint8 (height, width), first pixel row first."""
    width, height = image.size
    pixels = np.empty(width * height * CHANNELS, dtype=np.float32)
    image.pixels.foreach_get(pixels)
    red = pixels.reshape(height, width, CHANNELS)[:, :, 0]
    return np.asarray(np.rint(np.clip(red, 0.0, 1.0) * 255.0), dtype=np.uint8)
