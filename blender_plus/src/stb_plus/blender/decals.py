"""The ground decals in the `.blend`: one object per merged decal mesh, cut out of the atlas.

Thin on purpose: the meshes come ready from `stb_plus.build.decals_objects` and draw
with the same atlas and normal map the kn5 carries (alpha tested, as `ksPerPixelAT_NM`
does), packed into the `.blend`. They are display objects: the kn5's decals are written
from the plan, not read back from these, so moving one in the scene does not move it in
the export.
"""

from __future__ import annotations

import bpy

from stb_plus.blender.edges import uv_normal_map
from stb_plus.blender.objects import collection, mesh_object
from stb_plus.blender.scatter import packed_image
from stb_plus.build import BuildPlan, decals_objects
from stb_plus.scatter import look_of

COLLECTION = "STB decals"
"""Collection holding the decal meshes."""
MATERIAL_FORMAT = "stb_decals_{}"
"""`.blend` material and image name per pack texture role."""
ROUGHNESS = 0.9
"""Debris on the ground is matte."""


def add_decals(plan: BuildPlan) -> list[bpy.types.Object]:
    """Creates every decal object of the plan, each with the atlas material."""
    objects = decals_objects(plan)
    if not objects:
        return []
    target = collection(COLLECTION)
    created = []
    for data in objects:
        obj = mesh_object(data, target)
        obj.data.materials.append(material_for(plan, data.tags["stb_texture"]))
        created.append(obj)
    return created


def missing(plan: BuildPlan) -> list[str]:
    """Decal objects of the plan that the open file does not have."""
    return [
        f"decals mesh {data.name} missing"
        for data in decals_objects(plan)
        if bpy.data.objects.get(data.name) is None
    ]


def material_for(plan: BuildPlan, role: str) -> bpy.types.Material:
    """The material cutting the decal atlas `role` out by its look, made once."""
    name = MATERIAL_FORMAT.format(role)
    found = bpy.data.materials.get(name)
    if found is not None:
        return found
    assert plan.decals is not None  # why: only called for the plan's decal meshes
    pack = plan.decals.pack
    look = look_of(pack.looks, role)
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    nodes, links = material.node_tree.nodes, material.node_tree.links
    shader = nodes["Principled BSDF"]
    shader.inputs["Roughness"].default_value = ROUGHNESS
    # UVs with v flipped: DDS rows run top down, Blender's v runs bottom up.
    coords = nodes.new("ShaderNodeTexCoord")
    flip = nodes.new("ShaderNodeMapping")
    flip.inputs["Location"].default_value = (0.0, 1.0, 0.0)
    flip.inputs["Scale"].default_value = (1.0, -1.0, 1.0)
    links.new(coords.outputs["UV"], flip.inputs["Vector"])
    image = nodes.new("ShaderNodeTexImage")
    image.image = packed_image(name, pack.style.textures[role].data)
    links.new(flip.outputs["Vector"], image.inputs["Vector"])
    links.new(image.outputs["Color"], shader.inputs["Base Color"])
    links.new(image.outputs["Alpha"], shader.inputs["Alpha"])
    material.surface_render_method = "DITHERED"
    if look.normal is not None:
        normal = nodes.new("ShaderNodeTexImage")
        normal.image = packed_image(
            MATERIAL_FORMAT.format(look.normal), pack.style.textures[look.normal].data
        )
        normal.image.colorspace_settings.name = "Non-Color"
        links.new(flip.outputs["Vector"], normal.inputs["Vector"])
        uv_normal_map(material, normal, shader)
    return material
