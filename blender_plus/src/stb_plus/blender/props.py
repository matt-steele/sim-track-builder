"""The trackside props in the `.blend`: one object per merged mesh, near and far apart.

Thin on purpose: the meshes come ready from `stb_plus.build.props_objects` and
draw with the same diffuse textures the kn5 carries (`stb_plus.build.props_look`),
packed into the `.blend`. The near (high-detail) meshes go in "STB props"; the far
`_lod1` meshes, which the kn5 swaps in by distance, go in "STB props far", hidden
in the viewport and in renders so the two never show on top of each other.
"""

from __future__ import annotations

import bpy

from stb_plus.blender.objects import collection, mesh_object
from stb_plus.blender.scatter import packed_image
from stb_plus.build import BuildPlan, PropsLook, blended, props_look, props_objects
from stb_plus.library import LOW_SUFFIX

NEAR_COLLECTION = "STB props"
"""Collection holding the high-detail props meshes."""
FAR_COLLECTION = "STB props far"
"""Collection holding the far (`_lod1`) props meshes, hidden."""
MATERIAL_FORMAT = "stb_props_{}"
"""`.blend` material name per catalogue material id."""
ROUGHNESS = 0.7
"""Painted metal, concrete and plastic: fairly matte."""


def add_props(plan: BuildPlan) -> list[bpy.types.Object]:
    """Creates every props object of the plan, each with its catalogue material's diffuse."""
    objects = props_objects(plan)
    if not objects or plan.props is None:
        return []
    look = props_look(plan.props)
    near, far = collection(NEAR_COLLECTION), collection(FAR_COLLECTION)
    far.hide_viewport = True
    far.hide_render = True
    created = []
    for data in objects:
        target = far if data.tags["stb_group"].endswith(LOW_SUFFIX) else near
        obj = mesh_object(data, target)
        obj.data.materials.append(material_for(look, data.tags["stb_material"]))
        obj.data.shade_flat()
        created.append(obj)
    return created


def missing(plan: BuildPlan) -> list[str]:
    """Props objects of the plan that the open file does not have."""
    return [
        f"props mesh {data.name} missing"
        for data in props_objects(plan)
        if bpy.data.objects.get(data.name) is None
    ]


def material_for(look: PropsLook, material_id: str) -> bpy.types.Material:
    """The material drawing catalogue material `material_id`'s diffuse, made once."""
    name = MATERIAL_FORMAT.format(material_id)
    found = bpy.data.materials.get(name)
    if found is not None:
        return found
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    nodes, links = material.node_tree.nodes, material.node_tree.links
    image = nodes.new("ShaderNodeTexImage")
    image.image = packed_image(name, look.diffuse(material_id))
    # UVs with v flipped: DDS rows run top down, Blender's v runs bottom up, so signs
    # read the right way up and atlas cells (T-61) come from the right row.
    coords = nodes.new("ShaderNodeTexCoord")
    flip = nodes.new("ShaderNodeMapping")
    flip.inputs["Location"].default_value = (0.0, 1.0, 0.0)
    flip.inputs["Scale"].default_value = (1.0, -1.0, 1.0)
    links.new(coords.outputs["UV"], flip.inputs["Vector"])
    links.new(flip.outputs["Vector"], image.inputs["Vector"])
    shader = nodes["Principled BSDF"]
    shader.inputs["Roughness"].default_value = ROUGHNESS
    links.new(image.outputs["Color"], shader.inputs["Base Color"])
    if blended(look.material(material_id)):
        # A contact shadow blends by its alpha, as the kn5's ksPerPixelAlpha does.
        links.new(image.outputs["Alpha"], shader.inputs["Alpha"])
        material.surface_render_method = "BLENDED"
    return material
