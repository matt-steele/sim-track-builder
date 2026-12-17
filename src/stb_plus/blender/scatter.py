"""The scatter in the `.blend`: one object per merged mesh, in its own collection.

Thin on purpose: the meshes come ready from `stb_plus.build.scatter_objects`.
Each draws with its pack texture (the same DDS the kn5 carries), packed into the
`.blend` so the file stands alone.
"""

from __future__ import annotations

import tempfile
from pathlib import Path

import bpy

from stb_plus.blender.objects import collection, mesh_object
from stb_plus.build import BuildPlan, scatter_objects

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
    for data in scatter_objects(plan):
        obj = mesh_object(data, target)
        obj.data.materials.append(material_for(plan, data.tags["stb_texture"]))
        obj.data.shade_flat()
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
    """The material drawing the scatter pack's texture `role`, made once."""
    name = MATERIAL_FORMAT.format(role)
    found = bpy.data.materials.get(name)
    if found is not None:
        return found
    assert plan.scatter is not None  # why: only called for the plan's scatter meshes
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    nodes, links = material.node_tree.nodes, material.node_tree.links
    image = nodes.new("ShaderNodeTexImage")
    image.image = _packed_image(name, plan.scatter.pack.style.textures[role].data)
    shader = nodes["Principled BSDF"]
    shader.inputs["Roughness"].default_value = ROUGHNESS
    links.new(image.outputs["Color"], shader.inputs["Base Color"])
    return material


def _packed_image(name: str, dds: bytes) -> bpy.types.Image:
    """A Blender image from DDS bytes, packed into the file."""
    # why: Blender loads images only from a path; the temporary file goes once packed.
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / f"{name}.dds"
        path.write_bytes(dds)
        image = bpy.data.images.load(str(path))
        image.pack()
    image.name = name
    return image
