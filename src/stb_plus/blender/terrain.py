"""The terrain in the `.blend`, drawn like the kn5's multilayer material, and its horizon.

Thin on purpose: the mesh, UVs, mask and material come ready from
`stb_plus.build.terrain_objects` and the plan's terrain paint. The Blender material
rebuilds what AC's multilayer shader does: the four detail layers tiled in world
metres, mixed by the mask's channels at the UVs, times the macro colour and
`magicMult`, with the detail normal map at the UVs. The editor's ground, restyled in
the kn5, gets the same material over its own mask and macro. The textures are
decoded and packed into the `.blend`, so the preview shows the same pixels the game
will. The horizon band shows its one colour map at its UVs, as AC's `ksPerPixel` does.
"""

from __future__ import annotations

import bpy
import numpy as np

from stb_plus.blender.objects import collection, mesh_object
from stb_plus.build import BuildPlan, terrain_objects
from stb_plus.core import Material, TrackPackage, decode_dds

COLLECTION = "STB terrain"
"""Collection holding the terrain."""
LAYER_SAMPLERS = ("txDetailR", "txDetailG", "txDetailB", "txDetailA")
"""Detail samplers in mask channel order."""
LAYER_MULTIPLIERS = ("multR", "multG", "multB", "multA")
"""Each layer's repeats per metre."""
HORIZON_ROLE = "horizon"
"""`stb_role` tag of the horizon band's object."""
RELIEF_NORMAL = "relief_nm"
"""Name of the baked relief normal map's image (`stb_terrain_relief_nm`) and its node's label."""
ROUGHNESS = 0.95
"""Bare ground is almost fully rough."""


def add_terrain(plan: BuildPlan, package: TrackPackage) -> list[bpy.types.Object]:
    """Creates the plan's terrain object with its material; none without terrain.

    The editor's ground (physics objects drawn with the editor's ground material)
    takes the restyled material too, as the kn5 draws it.
    """
    if plan.terrain is None:
        return []
    target = collection(COLLECTION)
    paint = plan.terrain.paint
    images = _images(plan, package)
    objects = []
    for data in terrain_objects(plan):
        obj = mesh_object(data, target)
        if data.tags.get("stb_role") == HORIZON_ROLE:
            obj.data.materials.append(horizon_material(plan))
        else:
            material = terrain_material(paint.material, images, "stb_terrain")
            if paint.relief_normal is not None:
                _relief_normal(material, _image(RELIEF_NORMAL, paint.relief_normal))
            obj.data.materials.append(material)
        objects.append(obj)
    if paint.editor is not None:
        editor = terrain_material(paint.editor.material, images, "stb_editor_ground")
        for obj in bpy.data.objects:
            if obj.get("stb_role") == "physics" and obj.get("stb_material") == editor_name(plan):
                obj.data.materials.clear()
                obj.data.materials.append(editor)
    return objects


def editor_name(plan: BuildPlan) -> str:
    """Name of the editor's ground material in the plan's paint; empty without one."""
    editor = plan.terrain.paint.editor if plan.terrain is not None else None
    return editor.material.name if editor is not None else ""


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
    names = set(paint.material.samplers.values())
    if paint.editor is not None:
        data |= {t.name: t.data for t in paint.editor.textures}
        names |= set(paint.editor.material.samplers.values())
    images = {}
    for name in sorted(names):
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


def terrain_material(
    source: Material, images: dict[str, bpy.types.Image], name: str
) -> bpy.types.Material:
    """AC's multilayer maths as a Blender material named `name`.

    Detail layers tiled in metres, mixed by the mask, times the macro colour and
    `magicMult`, with the detail normal map at the UVs.
    """
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    tree = material.node_tree
    nodes, links = tree.nodes, tree.links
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
        tiling = (uv.outputs["Object"], source.properties.get(multiplier, 1.0))
        layer = _scaled(tree, images[source.samplers[sampler]], tiling)
        scaled = _vector_math(nodes, "SCALE")
        links.new(layer.outputs["Color"], scaled.inputs[0])
        links.new(weight, scaled.inputs["Scale"])
        if total is not None:
            summed = _vector_math(nodes, "ADD")
            links.new(total, summed.inputs[0])
            links.new(scaled.outputs["Vector"], summed.inputs[1])
            total = summed.outputs["Vector"]
        else:
            total = scaled.outputs["Vector"]
    tint = _vector_math(nodes, "MULTIPLY")
    links.new(total, tint.inputs[0])
    links.new(macro.outputs["Color"], tint.inputs[1])
    lifted = _vector_math(nodes, "SCALE")
    lifted.inputs["Scale"].default_value = source.properties.get("magicMult", 1.0)
    links.new(tint.outputs["Vector"], lifted.inputs[0])
    links.new(lifted.outputs["Vector"], shader.inputs["Base Color"])
    _detail_normal(tree, source, images, shader)
    return material


def _vector_math(nodes: bpy.types.Nodes, operation: str) -> bpy.types.Node:
    """A vector maths node doing `operation`."""
    node = nodes.new("ShaderNodeVectorMath")
    node.operation = operation
    return node


def _scaled(
    tree: bpy.types.NodeTree, image: bpy.types.Image, tiling: tuple[bpy.types.NodeSocket, float]
) -> bpy.types.Node:
    """An sRGB image node sampled at `tiling`'s coordinates times its scale."""
    nodes, links = tree.nodes, tree.links
    coords, scale = tiling
    tiling_node = _vector_math(nodes, "SCALE")
    tiling_node.inputs["Scale"].default_value = scale
    links.new(coords, tiling_node.inputs[0])
    node = _texture(nodes, image, "sRGB")
    links.new(tiling_node.outputs["Vector"], node.inputs["Vector"])
    return node


def _detail_normal(
    tree: bpy.types.NodeTree,
    source: Material,
    images: dict[str, bpy.types.Image],
    shader: bpy.types.Node,
) -> None:
    """The detail normal map at the UVs times `detailNMMult` into `shader`'s normal."""
    name = source.samplers.get("txDetailNM")
    if name is None:
        return
    nodes, links = tree.nodes, tree.links
    uv = nodes.new("ShaderNodeTexCoord")
    tiling = _vector_math(nodes, "SCALE")
    tiling.inputs["Scale"].default_value = source.properties.get("detailNMMult", 1.0)
    links.new(uv.outputs["UV"], tiling.inputs[0])
    texture = _texture(nodes, images[name], "Non-Color")
    links.new(tiling.outputs["Vector"], texture.inputs["Vector"])
    normal = nodes.new("ShaderNodeNormalMap")
    links.new(texture.outputs["Color"], normal.inputs["Color"])
    links.new(normal.outputs["Normal"], shader.inputs["Normal"])


def _relief_normal(material: bpy.types.Material, image: bpy.types.Image) -> None:
    """Adds the baked relief normal map `image`, at the UVs, to `material`'s normal.

    With a detail normal already linked, the two are summed about the surface's own
    normal (detail + relief - surface, normalised), so each bends the other's result.
    """
    nodes, links = material.node_tree.nodes, material.node_tree.links
    target = next(n for n in nodes if n.type == "BSDF_PRINCIPLED").inputs["Normal"]
    # Step 1: the baked map as a tangent-space normal at the terrain's UVs.
    uv = nodes.new("ShaderNodeTexCoord")
    texture = _texture(nodes, image, "Non-Color")
    texture.label = RELIEF_NORMAL
    links.new(uv.outputs["UV"], texture.inputs["Vector"])
    relief = nodes.new("ShaderNodeNormalMap")
    links.new(texture.outputs["Color"], relief.inputs["Color"])
    if not target.is_linked:
        links.new(relief.outputs["Normal"], target)
        return
    # Step 2: summed with the detail normal about the surface normal.
    total, less, unit = (_vector_math(nodes, op) for op in ("ADD", "SUBTRACT", "NORMALIZE"))
    links.new(target.links[0].from_socket, total.inputs[0])
    links.new(relief.outputs["Normal"], total.inputs[1])
    links.new(total.outputs["Vector"], less.inputs[0])
    links.new(nodes.new("ShaderNodeNewGeometry").outputs["Normal"], less.inputs[1])
    links.new(less.outputs["Vector"], unit.inputs[0])
    links.new(unit.outputs["Vector"], target)


def _texture(nodes: bpy.types.Nodes, image: bpy.types.Image, space: str) -> bpy.types.Node:
    """An image texture node over `image`, read in colour space `space`."""
    node = nodes.new("ShaderNodeTexImage")
    node.image = image
    image.colorspace_settings.name = space
    return node
