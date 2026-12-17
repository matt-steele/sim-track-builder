"""The run-off in the `.blend`: one object per copy, drawn as the kn5 draws it.

Thin on purpose: the meshes come ready from `stb_plus.build.runoff_objects`. Each
surface's material multiplies the macro image (at the atlas UVs) by the library
scan (at the UVs times the detail multiplier) and takes its normals from the scan's
normal map, as `ksPerPixelMultiMap_NMDetail` does in AC. DDS rows run top down, so
the material flips v; DirectX normal maps get their green channel flipped. The
physics meshes the copies draw for are left out of renders, as the kn5's render
flags leave them out in AC.
"""

from __future__ import annotations

import tempfile
from pathlib import Path

import bpy
import numpy as np

from stb_plus.blender.objects import collection, mesh_object
from stb_plus.build import BuildPlan, runoff_objects
from stb_plus.runoff import RunoffSurface

COLLECTION = "STB run-off"
"""Collection holding the run-off copies."""
PREFIX = "stb_runoff_"
"""Prefix of every image and material this module makes."""
MATTE = 0.9
"""Roughness of loose ground (gravel, sand)."""
PAVED_ROUGHNESS = 0.8
"""Roughness of paved run-off."""
NORMAL_STRENGTH = 1.0
"""Strength of the scan's normal map."""
MAX_BYTE = 255.0
"""Largest 8-bit channel value."""


def add_runoff(plan: BuildPlan) -> list[bpy.types.Object]:
    """Creates every run-off copy with its surface's material; hides what they draw for."""
    if plan.runoff is None:
        return []
    target = collection(COLLECTION)
    materials = {s.style.surface: surface_material(s) for s in plan.runoff.surfaces}
    objects = []
    for data in runoff_objects(plan.runoff):
        obj = mesh_object(data, target)
        obj.data.materials.append(materials[data.tags["stb_surface"]])
        objects.append(obj)
    for name in plan.runoff.hidden:
        physics = bpy.data.objects.get(name)
        if physics is not None:
            physics.hide_render = True
    return objects


def missing(plan: BuildPlan) -> list[str]:
    """Run-off objects of the plan that the open file does not have."""
    return [
        f"run-off mesh {data.name} missing"
        for data in runoff_objects(plan.runoff)
        if bpy.data.objects.get(data.name) is None
    ]


def surface_material(surface: RunoffSurface) -> bpy.types.Material:
    """The `.blend` material of one run-off surface: macro times scan, scan normals."""
    material = bpy.data.materials.new(PREFIX + surface.style.prefix.strip("_"))
    material.use_nodes = True
    nodes, links = material.node_tree.nodes, material.node_tree.links
    shader = nodes["Principled BSDF"]
    paved = surface.material.properties.get("ksSpecular", 0.0) > 0.0
    shader.inputs["Roughness"].default_value = PAVED_ROUGHNESS if paved else MATTE
    # UVs with v flipped (DDS rows run top down); the detail reads them scaled.
    flip = _uv_node(material, 1.0)
    detail_uv = _uv_node(material, surface.atlas.detail_multiplier)
    macro = _image_node(material, macro_image(surface), flip)
    samplers = surface.material.samplers
    detail = _image_node(material, pack_image(surface, samplers["txDetail"].role), detail_uv)
    mix = nodes.new("ShaderNodeMix")
    mix.data_type = "RGBA"
    mix.blend_type = "MULTIPLY"
    mix.inputs["Factor"].default_value = 1.0
    links.new(macro.outputs["Color"], mix.inputs["A"])
    links.new(detail.outputs["Color"], mix.inputs["B"])
    links.new(mix.outputs["Result"], shader.inputs["Base Color"])
    normal = pack_image(surface, samplers["txNormalDetail"].role, normal=True)
    _normal_map(material, _image_node(material, normal, detail_uv), shader)
    return material


def macro_image(surface: RunoffSurface) -> bpy.types.Image:
    """The surface's macro texture as a Blender image, packed into the `.blend`."""
    px = surface.macro.shape[0]
    image = bpy.data.images.new(PREFIX + surface.style.surface.lower() + "_macro", px, px)
    rgba = surface.macro.astype(np.float32) / MAX_BYTE
    rgba[:, :, 3] = 1.0
    # Blender's rows run bottom up; the macro's top row first.
    image.pixels.foreach_set(np.flipud(rgba).ravel())
    image.pack()
    return image


def pack_image(surface: RunoffSurface, role: str | None, normal: bool = False) -> bpy.types.Image:
    """The library texture of `role` from the surface's packs as a packed Blender image."""
    texture = next(p.textures[role] for p in surface.packs.values() if role in p.textures)
    name = PREFIX + texture.file
    found = bpy.data.images.get(name)
    if found is not None:
        return found
    # why: Blender loads images from files only; the bytes go through a temporary one.
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / texture.file
        path.write_bytes(texture.data)
        image = bpy.data.images.load(str(path))
        image.pack()
    image.name = name
    if normal:
        image.colorspace_settings.name = "Non-Color"
    return image


def _uv_node(material: bpy.types.Material, scale: float) -> bpy.types.Node:
    """A mapping node giving the UVs with v flipped, then scaled by `scale`."""
    nodes, links = material.node_tree.nodes, material.node_tree.links
    coords = nodes.new("ShaderNodeTexCoord")
    mapping = nodes.new("ShaderNodeMapping")
    mapping.inputs["Location"].default_value = (0.0, scale, 0.0)
    mapping.inputs["Scale"].default_value = (scale, -scale, 1.0)
    links.new(coords.outputs["UV"], mapping.inputs["Vector"])
    return mapping


def _image_node(
    material: bpy.types.Material, image: bpy.types.Image, uv: bpy.types.Node
) -> bpy.types.Node:
    """An image node in `material` showing `image`, read at `uv`."""
    node = material.node_tree.nodes.new("ShaderNodeTexImage")
    node.image = image
    material.node_tree.links.new(uv.outputs["Vector"], node.inputs["Vector"])
    return node


def _normal_map(
    material: bpy.types.Material, image: bpy.types.Node, shader: bpy.types.Node
) -> None:
    """Links a DirectX normal map image into `shader`, its green channel flipped."""
    nodes, links = material.node_tree.nodes, material.node_tree.links
    split = nodes.new("ShaderNodeSeparateColor")
    links.new(image.outputs["Color"], split.inputs["Color"])
    invert = nodes.new("ShaderNodeMath")
    invert.operation = "SUBTRACT"
    invert.inputs[0].default_value = 1.0
    links.new(split.outputs["Green"], invert.inputs[1])
    join = nodes.new("ShaderNodeCombineColor")
    links.new(split.outputs["Red"], join.inputs["Red"])
    links.new(invert.outputs["Value"], join.inputs["Green"])
    links.new(split.outputs["Blue"], join.inputs["Blue"])
    node = nodes.new("ShaderNodeNormalMap")
    node.inputs["Strength"].default_value = NORMAL_STRENGTH
    links.new(join.outputs["Color"], node.inputs["Color"])
    links.new(node.outputs["Normal"], shader.inputs["Normal"])
