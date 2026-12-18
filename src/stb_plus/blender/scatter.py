"""The scatter in the `.blend`: one object per merged mesh, in its own collection.

Thin on purpose: the meshes come ready from `stb_plus.build.scatter_objects`.
Each draws with its pack texture (the same DDS the kn5 carries), packed into the
`.blend` so the file stands alone, as its look says: a normal map for scanned rocks,
cut-out alpha for foliage cards. Meshes that carry their own normals keep them.
Far LOD cards are in the file but hidden: the near cards they stand in for show.
"""

from __future__ import annotations

import tempfile
from pathlib import Path

import bpy

from stb_plus.blender.edges import normal_map
from stb_plus.blender.objects import collection, mesh_object
from stb_plus.build import BuildPlan, scatter_objects, to_blender
from stb_plus.scatter import look_of

COLLECTION = "STB scatter"
"""Collection holding the scatter meshes."""
MATERIAL_FORMAT = "stb_scatter_{}"
"""`.blend` material name per pack texture role."""
ROUGHNESS = 0.9
"""Natural surfaces are matte."""


def add_scatter(plan: BuildPlan) -> list[bpy.types.Object]:
    """Creates every scatter object of the plan, each with its pack texture's material."""
    target = collection(COLLECTION)
    objects = []
    meshes = plan.scatter.meshes if plan.scatter else []
    for data, mesh in zip(scatter_objects(plan), meshes, strict=True):
        obj = mesh_object(data, target)
        obj.data.materials.append(material_for(plan, data.tags["stb_texture"]))
        if mesh.normals is None:
            obj.data.shade_flat()
        else:
            obj.data.shade_smooth()
            obj.data.normals_split_custom_set_from_vertices(to_blender(mesh.normals).tolist())
        # why: far cards repeat planes of the near cards; the game swaps them by distance.
        obj.hide_render = obj.hide_viewport = mesh.lod_in_m > 0.0
        objects.append(obj)
    return objects


def missing(plan: BuildPlan) -> list[str]:
    """Scatter objects of the plan that the open file does not have."""
    return [
        f"scatter mesh {data.name} missing"
        for data in scatter_objects(plan)
        if bpy.data.objects.get(data.name) is None
    ]


def material_for(plan: BuildPlan, role: str) -> bpy.types.Material:
    """The material drawing the scatter pack's texture `role` by its look, made once."""
    name = MATERIAL_FORMAT.format(role)
    found = bpy.data.materials.get(name)
    if found is not None:
        return found
    assert plan.scatter is not None  # why: only called for the plan's scatter meshes
    look = look_of(plan.scatter.pack.looks, role)
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    nodes, links = material.node_tree.nodes, material.node_tree.links
    shader = nodes["Principled BSDF"]
    shader.inputs["Roughness"].default_value = ROUGHNESS
    # why: a card or blade drawn from both sides holds both windings, as AC culls back faces.
    material.use_backface_culling = True
    # UVs with v flipped: DDS rows run top down, Blender's v runs bottom up.
    coords = nodes.new("ShaderNodeTexCoord")
    flip = nodes.new("ShaderNodeMapping")
    flip.inputs["Location"].default_value = (0.0, 1.0, 0.0)
    flip.inputs["Scale"].default_value = (1.0, -1.0, 1.0)
    links.new(coords.outputs["UV"], flip.inputs["Vector"])
    image = image_node(material, plan, role, flip)
    links.new(image.outputs["Color"], shader.inputs["Base Color"])
    if look.alpha_ref is not None:
        links.new(image.outputs["Alpha"], shader.inputs["Alpha"])
        material.surface_render_method = "DITHERED"
    if look.normal is not None:
        normal_map(material, image_node(material, plan, look.normal, flip), shader)
    return material


def image_node(
    material: bpy.types.Material, plan: BuildPlan, role: str, uv: bpy.types.Node
) -> bpy.types.Node:
    """An image node in `material` showing the scatter pack texture `role`, read at `uv`."""
    assert plan.scatter is not None  # why: only called for the plan's scatter meshes
    node = material.node_tree.nodes.new("ShaderNodeTexImage")
    node.image = packed_image(
        MATERIAL_FORMAT.format(role), plan.scatter.pack.style.textures[role].data
    )
    if role.endswith("Normal"):
        node.image.colorspace_settings.name = "Non-Color"
    material.node_tree.links.new(uv.outputs["Vector"], node.inputs["Vector"])
    return node


def packed_image(name: str, dds: bytes) -> bpy.types.Image:
    """A Blender image from DDS bytes, packed into the file (found by name if made before)."""
    found = bpy.data.images.get(name)
    if found is not None:
        return found
    # why: Blender loads images only from a path; the temporary file goes once packed.
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / f"{name}.dds"
        path.write_bytes(dds)
        image = bpy.data.images.load(str(path))
        image.pack()
    image.name = name
    return image
