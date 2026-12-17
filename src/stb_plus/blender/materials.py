"""Tier 1 materials: procedural asphalt for the road, flat colours for the rest.

Procedural, so no texture files and no licensing question; baked AO darkens the road
through its colour attribute. Real layered materials from CC0 packs come in Tier 1
follow-ups.
"""

from __future__ import annotations

import bpy

from stb_plus.blender.bake import AO_ATTRIBUTE

ASPHALT = {"base": (0.06, 0.06, 0.065, 1.0), "light": (0.13, 0.13, 0.135, 1.0)}
"""Asphalt colours: the dark binder and the lighter aggregate."""
ASPHALT_NOISE_SCALE = 180.0
"""Noise scale on the road UVs (metres / 4 per unit): fine aggregate grain."""
ASPHALT_ROUGHNESS = 0.85
ASPHALT_BUMP = 0.15
SURFACE_COLOURS = {
    "ROAD": (0.08, 0.08, 0.085, 1.0),
    "PIT": (0.1, 0.1, 0.105, 1.0),
    "KERB": (0.6, 0.12, 0.1, 1.0),
    "GRASS": (0.22, 0.26, 0.12, 1.0),
    "RUNOFF": (0.16, 0.16, 0.16, 1.0),
    "GRAVEL": (0.45, 0.4, 0.33, 1.0),
    "SAND": (0.62, 0.53, 0.38, 1.0),
    "WALL": (0.55, 0.55, 0.55, 1.0),
}
"""Flat colours for physics surfaces shown as context."""
DEFAULT_COLOUR = (0.5, 0.5, 0.5, 1.0)


def asphalt() -> bpy.types.Material:
    """The road material: noise between two greys, bump from the same noise, times AO."""
    material = bpy.data.materials.new("stb_asphalt")
    material.use_nodes = True
    nodes, links = material.node_tree.nodes, material.node_tree.links
    shader = nodes["Principled BSDF"]
    shader.inputs["Roughness"].default_value = ASPHALT_ROUGHNESS
    # Grain: noise on the UVs drives a two-colour ramp and the bump.
    coords = nodes.new("ShaderNodeTexCoord")
    noise = nodes.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = ASPHALT_NOISE_SCALE
    links.new(coords.outputs["UV"], noise.inputs["Vector"])
    ramp = nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].color = ASPHALT["base"]
    ramp.color_ramp.elements[1].color = ASPHALT["light"]
    links.new(noise.outputs["Fac"], ramp.inputs["Fac"])
    # Baked AO multiplies the colour.
    ao = nodes.new("ShaderNodeVertexColor")
    ao.layer_name = AO_ATTRIBUTE
    mix = nodes.new("ShaderNodeMix")
    mix.data_type = "RGBA"
    mix.blend_type = "MULTIPLY"
    mix.inputs["Factor"].default_value = 1.0
    links.new(ramp.outputs["Color"], mix.inputs["A"])
    links.new(ao.outputs["Color"], mix.inputs["B"])
    links.new(mix.outputs["Result"], shader.inputs["Base Color"])
    bump = nodes.new("ShaderNodeBump")
    bump.inputs["Strength"].default_value = ASPHALT_BUMP
    links.new(noise.outputs["Fac"], bump.inputs["Height"])
    links.new(bump.outputs["Normal"], shader.inputs["Normal"])
    return material


def flat(name: str, colour: tuple[float, float, float, float]) -> bpy.types.Material:
    """A plain material of one colour (reused if it exists)."""
    material = bpy.data.materials.get(name) or bpy.data.materials.new(name)
    material.use_nodes = True
    material.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = colour
    material.diffuse_color = colour
    return material


def surface_material(surface: str) -> bpy.types.Material:
    """The flat context material for a physics surface key."""
    return flat(f"stb_surface_{surface.lower()}", SURFACE_COLOURS.get(surface, DEFAULT_COLOUR))
