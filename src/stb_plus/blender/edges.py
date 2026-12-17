"""The kerbs and barriers in the `.blend`: one object per edge mesh, in its own collection.

Thin on purpose: the meshes come ready from `stb_plus.build.edge_objects`. Materials
are stand-ins for the `.blend` only (the kn5 uses the editor's own): the kerb shows
red and white blocks from its v coordinate, as the editor's texture does, and each
wall material is a flat colour.
"""

from __future__ import annotations

import bpy

from stb_plus.blender.materials import flat
from stb_plus.blender.objects import collection, mesh_object
from stb_plus.build import BuildPlan, edge_objects

COLLECTION = "STB edges"
"""Collection holding the kerbs and barriers."""
KERB_COLOURS = ((0.55, 0.05, 0.04, 1.0), (0.85, 0.85, 0.85, 1.0))
"""Kerb red and white."""
KERB_MATERIAL = "kerb"
"""The editor's kerb material name, which the kerb meshes carry."""
COLOURS = {
    "wall_concrete": (0.62, 0.62, 0.6, 1.0),
    "wall_armco": (0.7, 0.72, 0.74, 1.0),
    "wall_tyrewall": (0.04, 0.04, 0.04, 1.0),
    "wall_catchfence": (0.45, 0.46, 0.47, 1.0),
}
"""Flat stand-in colours for the editor's wall materials."""
DEFAULT_COLOUR = (0.5, 0.5, 0.5, 1.0)
"""Colour for any other material name."""
SEE_THROUGH = {"wall_catchfence": 0.35}
"""Stand-ins drawn partly transparent (the editor's texture is a mesh net), by alpha."""


def add_edges(plan: BuildPlan) -> list[bpy.types.Object]:
    """Creates every edge object of the plan, each with its stand-in material."""
    target = collection(COLLECTION)
    objects = []
    for data in edge_objects(plan):
        obj = mesh_object(data, target)
        obj.data.materials.append(material_for(data.tags["stb_material"]))
        objects.append(obj)
    return objects


def missing(plan: BuildPlan) -> list[str]:
    """Edge objects of the plan that the open file does not have."""
    return [
        f"edge mesh {data.name} missing"
        for data in edge_objects(plan)
        if bpy.data.objects.get(data.name) is None
    ]


def material_for(name: str) -> bpy.types.Material:
    """The `.blend` stand-in for the editor material `name`."""
    if name == KERB_MATERIAL:
        return kerb_material()
    material = flat(f"stb_edge_{name}", COLOURS.get(name, DEFAULT_COLOUR))
    if name in SEE_THROUGH:
        material.node_tree.nodes["Principled BSDF"].inputs["Alpha"].default_value = SEE_THROUGH[
            name
        ]
    return material


def kerb_material() -> bpy.types.Material:
    """Red and white blocks: white where the fraction of v is at least a half."""
    found = bpy.data.materials.get("stb_edge_kerb")
    if found is not None:
        return found
    material = bpy.data.materials.new("stb_edge_kerb")
    material.use_nodes = True
    nodes, links = material.node_tree.nodes, material.node_tree.links
    # v -> fraction -> step at 0.5 -> mix red and white.
    coords = nodes.new("ShaderNodeTexCoord")
    split = nodes.new("ShaderNodeSeparateXYZ")
    links.new(coords.outputs["UV"], split.inputs["Vector"])
    fraction = nodes.new("ShaderNodeMath")
    fraction.operation = "FRACT"
    links.new(split.outputs["Y"], fraction.inputs[0])
    step = nodes.new("ShaderNodeMath")
    step.operation = "GREATER_THAN"
    step.inputs[1].default_value = 0.5
    links.new(fraction.outputs["Value"], step.inputs[0])
    mix = nodes.new("ShaderNodeMix")
    mix.data_type = "RGBA"
    mix.inputs["A"].default_value = KERB_COLOURS[0]
    mix.inputs["B"].default_value = KERB_COLOURS[1]
    links.new(step.outputs["Value"], mix.inputs["Factor"])
    links.new(mix.outputs["Result"], nodes["Principled BSDF"].inputs["Base Color"])
    return material
