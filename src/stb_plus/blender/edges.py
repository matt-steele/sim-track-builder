"""The kerbs and barriers in the `.blend`: their collection, objects and materials.

The barriers are one object per mesh, ready from `stb_plus.build.edge_objects` with
their UVs already scaled to the edges pack; the kerbs are made by the kerb node group
(`blender.kerbs`), and `edge_step` runs both. Each material shows the same pack textures the kn5
embeds: the diffuse as base colour (and alpha for the chain-link fence), the normal
map as normals. DDS textures use DirectX conventions, so the material flips v (DDS
rows run top down) and the normal map's green channel (Blender expects OpenGL).
"""

from __future__ import annotations

import tempfile
from pathlib import Path

import bpy

from stb_plus.blender.materials import flat
from stb_plus.blender.objects import collection, mesh_object
from stb_plus.build import EDGE_MATERIALS, KERB_MATERIAL, BuildPlan, EdgeLook, edge_objects

COLLECTION = "STB edges"
"""Collection holding the kerbs and barriers."""
DEFAULT_COLOUR = (0.5, 0.5, 0.5, 1.0)
"""Colour for a material the pack does not know."""
ROUGHNESS = {"polish_steel": 0.35, "polish_fence": 0.4}
"""Roughness of the shinier materials; the rest are matte."""
MATTE = 0.85
"""Roughness of matte materials (concrete, painted kerb, rubber)."""
KERB_PREFIX = "stb_kerb_"
"""Name prefix of each kerb object (`blender.kerbs`); the rest is the document kerb's id."""
IMAGE_PREFIX = "stb_edge_"
"""Prefix of every image and material this module makes."""


def add_edges(plan: BuildPlan) -> list[bpy.types.Object]:
    """Creates an object for every edge mesh of the plan, each with its pack material."""
    target = collection(COLLECTION)
    objects = []
    look = plan.edges.look if plan.edges else None
    for data in edge_objects(plan):
        obj = mesh_object(data, target)
        obj.data.materials.append(material_for(data.tags["stb_material"], look))
        objects.append(obj)
    return objects


def missing(plan: BuildPlan) -> list[str]:
    """Edge objects of the plan that the open file does not have.

    A kerb's meshes are read back from its kerb object, so that object is what is looked for.
    """
    wanted = {
        KERB_PREFIX + str(data.tags["stb_element"])
        if data.tags["stb_material"] == KERB_MATERIAL
        else data.name
        for data in edge_objects(plan)
    }
    return [
        f"edge object {name} missing"
        for name in sorted(wanted)
        if bpy.data.objects.get(name) is None
    ]


def material_for(name: str, look: EdgeLook | None) -> bpy.types.Material:
    """The `.blend` material for the edge material `name`, drawn with `look`'s textures."""
    found = bpy.data.materials.get(IMAGE_PREFIX + name)
    if found is not None:
        return found
    if look is None or name not in EDGE_MATERIALS:
        return flat(IMAGE_PREFIX + name, DEFAULT_COLOUR)
    material = bpy.data.materials.new(IMAGE_PREFIX + name)
    material.use_nodes = True
    nodes, links = material.node_tree.nodes, material.node_tree.links
    shader = nodes["Principled BSDF"]
    shader.inputs["Roughness"].default_value = ROUGHNESS.get(name, MATTE)
    # UVs with v flipped: DDS rows run top down, Blender's v runs bottom up.
    coords = nodes.new("ShaderNodeTexCoord")
    flip = nodes.new("ShaderNodeMapping")
    flip.inputs["Location"].default_value = (0.0, 1.0, 0.0)
    flip.inputs["Scale"].default_value = (1.0, -1.0, 1.0)
    links.new(coords.outputs["UV"], flip.inputs["Vector"])
    samplers = dict(EDGE_MATERIALS[name].samplers)
    diffuse = image_node(material, look, samplers["txDiffuse"], flip)
    links.new(diffuse.outputs["Color"], shader.inputs["Base Color"])
    if EDGE_MATERIALS[name].alpha_tested:
        links.new(diffuse.outputs["Alpha"], shader.inputs["Alpha"])
    if "txNormal" in samplers:
        uv_normal_map(material, image_node(material, look, samplers["txNormal"], flip), shader)
    return material


def image_node(
    material: bpy.types.Material, look: EdgeLook, role: str, uv: bpy.types.Node
) -> bpy.types.Node:
    """An image node in `material` showing the pack texture of `role`, read at `uv`."""
    node = material.node_tree.nodes.new("ShaderNodeTexImage")
    node.image = pack_image(look, role)
    material.node_tree.links.new(uv.outputs["Vector"], node.inputs["Vector"])
    return node


def pack_image(look: EdgeLook, role: str) -> bpy.types.Image:
    """The pack texture of `role` as a Blender image, packed into the `.blend`.

    Normal maps are marked non-colour so Blender reads their values as they are.
    """
    texture = look.pack.textures[role]
    name = IMAGE_PREFIX + texture.file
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
    if role.endswith("Normal"):
        image.colorspace_settings.name = "Non-Color"
    return image


def normal_map(material: bpy.types.Material, image: bpy.types.Node, shader: bpy.types.Node) -> None:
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
    links.new(join.outputs["Color"], node.inputs["Color"])
    links.new(node.outputs["Normal"], shader.inputs["Normal"])


def uv_normal_map(
    material: bpy.types.Material, image: bpy.types.Node, shader: bpy.types.Node
) -> None:
    """Links a kn5 normal map image into `shader` as it is, green along the mesh's +v.

    The mesh keeps the kn5's UVs (v down the picture) and only the lookup flips v, so
    the tangent frame Blender builds from the UVs is the kn5's own: a DirectX map's
    green already points along it. The bake writes the same way, so a flat tile drawn
    with the pack's map bakes back that map (`tests/blender/test_edge_relief.py`).
    """
    node = material.node_tree.nodes.new("ShaderNodeNormalMap")
    material.node_tree.links.new(image.outputs["Color"], node.inputs["Color"])
    material.node_tree.links.new(node.outputs["Normal"], shader.inputs["Normal"])
