"""The terrain in the `.blend`, drawn like the kn5's multilayer material, and its horizon.

Thin on purpose: the mesh, UVs, mask and material come ready from
`stb_plus.build.terrain_objects` and the plan's terrain paint. The Blender material
rebuilds what AC's multilayer shader does: the four detail layers tiled in world
metres, mixed by the mask's channels at the UVs, times the macro colour. The kn5's
textures (the editor's borrowed ones and the terrain's own) are decoded and packed
into the `.blend`, so the preview shows the same pixels the game will. The horizon
band shows its one colour map at its UVs, as AC's `ksPerPixel` does.
"""

from __future__ import annotations

import bpy
import numpy as np

from stb_plus.blender.objects import collection, mesh_object
from stb_plus.build import BuildPlan, terrain_objects
from stb_plus.core import TrackPackage, decode_dds

COLLECTION = "STB terrain"
"""Collection holding the terrain."""
LAYER_SAMPLERS = ("txDetailR", "txDetailG", "txDetailB", "txDetailA")
"""Detail samplers in mask channel order."""
LAYER_MULTIPLIERS = ("multR", "multG", "multB", "multA")
"""Each layer's repeats per metre."""
HORIZON_ROLE = "horizon"
"""`stb_role` tag of the horizon band's object."""
ROUGHNESS = 0.95
"""Bare ground is almost fully rough."""


def add_terrain(plan: BuildPlan, package: TrackPackage) -> list[bpy.types.Object]:
    """Creates the plan's terrain object with its material; none without terrain."""
    if plan.terrain is None:
        return []
    target = collection(COLLECTION)
    images = _images(plan, package)
    objects = []
    for data in terrain_objects(plan):
        obj = mesh_object(data, target)
        if data.tags.get("stb_role") == HORIZON_ROLE:
            obj.data.materials.append(horizon_material(plan))
        else:
            obj.data.materials.append(terrain_material(plan, images))
        objects.append(obj)
    return objects


def horizon_material(plan: BuildPlan) -> bpy.types.Material:
    """The horizon's colour map at its UVs, fully rough."""
    assert plan.terrain is not None  # why: only called with terrain
    assert plan.terrain.horizon is not None  # why: only called for the horizon
    paint = plan.terrain.horizon.paint
    material = bpy.data.materials.new("stb_horizon")
    material.use_nodes = True
    nodes, links = material.node_tree.nodes, material.node_tree.links
    shader = nodes["Principled BSDF"]
    shader.inputs["Roughness"].default_value = ROUGHNESS
    colour = _texture(nodes, _image(paint.material.name, paint.mask), "sRGB")
    links.new(nodes.new("ShaderNodeTexCoord").outputs["UV"], colour.inputs["Vector"])
    links.new(colour.outputs["Color"], shader.inputs["Base Color"])
    return material


def missing(plan: BuildPlan) -> list[str]:
    """Terrain objects of the plan that the open file does not have."""
    return [
        f"terrain mesh {data.name} missing"
        for data in terrain_objects(plan)
        if bpy.data.objects.get(data.name) is None
    ]


def _images(plan: BuildPlan, package: TrackPackage) -> dict[str, bpy.types.Image]:
    """Every texture the terrain material samples, as packed Blender images by name."""
    assert plan.terrain is not None  # why: only called with terrain
    paint = plan.terrain.paint
    data = {t.name: t.data for model in package.models for t in model.kn5.textures}
    data |= {t.name: t.data for t in paint.textures}
    images = {}
    for name in set(paint.material.samplers.values()):
        pixels = decode_dds(data[name])[0]
        images[name] = _image(name, pixels)
    return images


def _image(name: str, rgba: np.ndarray) -> bpy.types.Image:
    """A packed Blender image of uint8 RGBA rows; row 0 is sampled at v = 0, as in AC."""
    height, width = rgba.shape[:2]
    image = bpy.data.images.new(f"stb_terrain_{name}", width, height, alpha=True)
    # why: Blender's pixel row 0 sits at v = 0, where AC (DirectX) reads its top row,
    # so the rows go in as stored and the UVs need no flip.
    image.pixels.foreach_set((rgba.astype(np.float32) / 255.0).ravel())
    image.pack()
    return image


def terrain_material(plan: BuildPlan, images: dict[str, bpy.types.Image]) -> bpy.types.Material:
    """Detail layers tiled in metres, mixed by the mask, times the macro colour."""
    assert plan.terrain is not None  # why: only called with terrain
    source = plan.terrain.paint.material
    material = bpy.data.materials.new("stb_terrain")
    material.use_nodes = True
    nodes, links = material.node_tree.nodes, material.node_tree.links
    shader = nodes["Principled BSDF"]
    shader.inputs["Roughness"].default_value = ROUGHNESS
    # Mask and macro at the UVs.
    uv = nodes.new("ShaderNodeTexCoord")
    mask = _texture(nodes, images[source.samplers["txMask"]], "Non-Color")
    macro = _texture(nodes, images[source.samplers["txDiffuse"]], "sRGB")
    for node in (mask, macro):
        links.new(uv.outputs["UV"], node.inputs["Vector"])
    channels = nodes.new("ShaderNodeSeparateColor")
    links.new(mask.outputs["Color"], channels.inputs["Color"])
    weights = [channels.outputs[k] for k in ("Red", "Green", "Blue")] + [mask.outputs["Alpha"]]
    # Each layer tiled in world metres, scaled by its weight, summed.
    total = None
    for sampler, multiplier, weight in zip(LAYER_SAMPLERS, LAYER_MULTIPLIERS, weights, strict=True):
        layer = _texture(nodes, images[source.samplers[sampler]], "sRGB")
        tiling = nodes.new("ShaderNodeVectorMath")
        tiling.operation = "SCALE"
        tiling.inputs["Scale"].default_value = source.properties.get(multiplier, 1.0)
        links.new(uv.outputs["Object"], tiling.inputs[0])
        links.new(tiling.outputs["Vector"], layer.inputs["Vector"])
        scaled = nodes.new("ShaderNodeVectorMath")
        scaled.operation = "SCALE"
        links.new(layer.outputs["Color"], scaled.inputs[0])
        links.new(weight, scaled.inputs["Scale"])
        if total is not None:
            summed = nodes.new("ShaderNodeVectorMath")
            links.new(total, summed.inputs[0])
            links.new(scaled.outputs["Vector"], summed.inputs[1])
            total = summed.outputs["Vector"]
        else:
            total = scaled.outputs["Vector"]
    tint = nodes.new("ShaderNodeVectorMath")
    tint.operation = "MULTIPLY"
    links.new(total, tint.inputs[0])
    links.new(macro.outputs["Color"], tint.inputs[1])
    links.new(tint.outputs["Vector"], shader.inputs["Base Color"])
    return material


def _texture(nodes: bpy.types.Nodes, image: bpy.types.Image, space: str) -> bpy.types.Node:
    """An image texture node over `image`, read in colour space `space`."""
    node = nodes.new("ShaderNodeTexImage")
    node.image = image
    image.colorspace_settings.name = space
    return node
