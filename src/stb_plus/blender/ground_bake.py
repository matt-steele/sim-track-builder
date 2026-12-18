"""Baking one terrain layer from real geometry, in Blender (an offline chore).

Not part of a track build: `scripts/blender/build_ground_layers.py` runs it once per
terrain pack change, and its outputs are committed to the pack. For each layer the
scan's relief becomes a ground mesh coloured by the scan, the recipe's stones,
sticks, flakes and clumps are laid on it (`stb_plus.litter`), and three bakes land
on a flat tile: the diffuse colour, the ambient occlusion (darkening the colour in
the cavities between pieces, no light direction) and the tangent-space normal (the
build's own high-to-low bake). Every bake is Cycles selected to active, from a cage
above the tallest piece, so the result wraps exactly as the layout does.
"""

from __future__ import annotations

from pathlib import Path

import bpy
import numpy as np

from stb_plus.blender.bake_normals import bake_high_to_low
from stb_plus.blender.bake_scene import baking, select_only
from stb_plus.blender.bake_slots import BakeTarget, filled_bytes
from stb_plus.litter import (
    LitterRecipe,
    dx_normal,
    encode_png,
    ground_mesh,
    litter_mesh,
    with_cavity,
)
from stb_plus.litter.ground import ground_relief

COLOUR_SAMPLES, AO_SAMPLES = 4, 32
"""Cycles samples per texel of the colour and the occlusion bakes."""
REACH_SHARE = 1.15
"""The bake's reach as a share of the tallest point's height over the tile."""
MIN_REACH_M = 0.002
"""Shortest reach, for a ground with no pieces and no relief."""
UV = "UVMap"
"""Name of every UV layer made here."""
COLOUR_ATTRIBUTE = "litter_colour"
"""Name of the pieces' colour per corner."""


def mesh_object(
    name: str, corners: np.ndarray, faces: np.ndarray, uvs: np.ndarray | None
) -> bpy.types.Object:
    """A new object in the scene from `corners` (n, 3) and `faces` (m, 3), with corner UVs."""
    mesh = bpy.data.meshes.new(name)
    mesh.vertices.add(len(corners))
    mesh.vertices.foreach_set("co", corners.astype(np.float32).ravel())
    mesh.loops.add(faces.size)
    mesh.loops.foreach_set("vertex_index", faces.astype(np.int32).ravel())
    mesh.polygons.add(len(faces))
    mesh.polygons.foreach_set("loop_start", np.arange(0, faces.size, 3, dtype=np.int32))
    mesh.polygons.foreach_set("loop_total", np.full(len(faces), 3, dtype=np.int32))
    if uvs is not None:
        layer = mesh.uv_layers.new(name=UV)
        layer.data.foreach_set("uv", uvs[faces.ravel()].astype(np.float32).ravel())
    mesh.update()
    mesh.validate()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def soil_material(scan: Path) -> bpy.types.Material:
    """A material showing the scan's colour by the mesh's UVs (it wraps once per UV unit)."""
    material = bpy.data.materials.new("litter_soil")
    material.use_nodes = True
    nodes = material.node_tree.nodes
    texture = nodes.new("ShaderNodeTexImage")
    texture.image = bpy.data.images.load(str(scan))
    texture.extension = "REPEAT"
    shader = nodes["Principled BSDF"]
    material.node_tree.links.new(texture.outputs["Color"], shader.inputs["Base Color"])
    return material


def pieces_material() -> bpy.types.Material:
    """A material showing each corner's colour (`COLOUR_ATTRIBUTE`)."""
    material = bpy.data.materials.new("litter_pieces")
    material.use_nodes = True
    nodes = material.node_tree.nodes
    attribute = nodes.new("ShaderNodeAttribute")
    attribute.attribute_name = COLOUR_ATTRIBUTE
    shader = nodes["Principled BSDF"]
    material.node_tree.links.new(attribute.outputs["Color"], shader.inputs["Base Color"])
    return material


def high_objects(
    recipe: LitterRecipe, heights: np.ndarray, scan: Path
) -> tuple[list[bpy.types.Object], float]:
    """The ground (scan colour on its relief) and the pieces on it, and their top, metres.

    The top is the largest height above or depth below the tile, which the bakes reach.
    """
    relief = ground_relief(heights, recipe)
    corners, faces, uvs = ground_mesh(relief)
    ground = mesh_object("litter_ground", corners, faces, uvs * recipe.scan_repeat)
    ground.data.materials.append(soil_material(scan))
    litter = litter_mesh(recipe, relief)
    top = float(np.abs(corners[:, 2]).max())
    if not len(litter.faces):
        return [ground], top
    pieces = mesh_object("litter_pieces", litter.corners, litter.faces, None)
    # why: pebbles and stalks are rounded; their facets would bake as hard creases.
    pieces.data.polygons.foreach_set("use_smooth", np.ones(len(litter.faces), dtype=bool))
    colour = pieces.data.color_attributes.new(COLOUR_ATTRIBUTE, "BYTE_COLOR", "POINT")
    rgba = np.ones((len(litter.colours), 4), dtype=np.float32)
    rgba[:, :3] = litter.colours / 255.0
    colour.data.foreach_set("color_srgb", rgba.ravel())
    pieces.data.materials.append(pieces_material())
    return [ground, pieces], max(top, float(np.abs(litter.corners[:, 2]).max()))


def tile_plane(tile_m: float) -> bpy.types.Object:
    """The flat tile the bakes land on, its UVs filling the image once."""
    corners = np.array(
        [[0, 0, 0], [tile_m, 0, 0], [tile_m, tile_m, 0], [0, tile_m, 0]], dtype=np.float64
    )
    faces = np.array([[0, 1, 2], [0, 2, 3]])
    return mesh_object("litter_tile", corners, faces, corners[:, :2] / tile_m)


def bake_pass(
    meshes: tuple[list[bpy.types.Object], bpy.types.Object], kind: str, side: int, reach: float
) -> np.ndarray:
    """Bakes `kind` (DIFFUSE colour or AO) of the (high, low) `meshes`; uint8 (side, side, 3)."""
    high, low = meshes
    image = bpy.data.images.new(f"litter_{kind}", side, side, alpha=True)
    if kind == "AO":
        image.colorspace_settings.name = "Non-Color"
    material = bpy.data.materials.new(f"litter_{kind}")
    material.use_nodes = True
    node = material.node_tree.nodes.new("ShaderNodeTexImage")
    node.image = image
    material.node_tree.nodes.active = node
    low.data.materials.clear()
    low.data.materials.append(material)
    with baking(COLOUR_SAMPLES if kind == "DIFFUSE" else AO_SAMPLES):
        select_only([low, *high], low)
        bpy.ops.object.bake(
            type=kind,
            pass_filter={"COLOR"},
            use_selected_to_active=True,
            cage_extrusion=reach,
            max_ray_distance=2.0 * reach,
            margin=0,
        )
    low.data.materials.clear()
    return filled_bytes(image)


def scan_heights(path: Path) -> np.ndarray:
    """The first channel of the height map at `path`, 0..1, bottom row first (as the UVs)."""
    image = bpy.data.images.load(str(path))
    image.colorspace_settings.name = "Non-Color"
    width, height = image.size
    pixels = np.empty(width * height * image.channels, dtype=np.float32)
    image.pixels.foreach_get(pixels)
    bpy.data.images.remove(image)
    return pixels.reshape(height, width, -1)[:, :, 0].astype(np.float64)


def bake_layer(recipe: LitterRecipe, heights: np.ndarray, scan: Path, out: Path) -> None:
    """Bakes `recipe` on a scan (`heights`, and its colour file `scan`) into `out`.

    `heights` are grey 0..1, bottom row first, as `scan_heights` reads them.

    Writes `<out>_colour.png` (cavity shaded) and `<out>_normal.png` (the build's
    convention), both top row first.
    """
    # Step 1: a clean scene with the ground, the pieces and the tile.
    for obj in list(bpy.data.objects):
        bpy.data.objects.remove(obj)
    # why: the last layer's meshes, materials and images would pile up layer by layer.
    bpy.data.orphans_purge(do_recursive=True)
    if bpy.context.scene.world is None:
        bpy.context.scene.world = bpy.data.worlds.new("litter_world")
    bpy.context.scene.world.light_settings.distance = recipe.ao_m
    high, top = high_objects(recipe, heights, scan)
    low = tile_plane(recipe.tile_m)
    reach = max(top * REACH_SHARE, MIN_REACH_M)
    # Step 2: the three bakes, then the finished pictures.
    colour = bake_pass((high, low), "DIFFUSE", recipe.side_px, reach)
    occlusion = bake_pass((high, low), "AO", recipe.side_px, reach)[:, :, 0] / 255.0
    normal = bake_high_to_low(high, BakeTarget([low], UV, recipe.side_px), reach).normal
    shaded = with_cavity(colour[::-1], occlusion[::-1], recipe.cavity)
    Path(f"{out}_colour.png").write_bytes(encode_png(np.ascontiguousarray(shaded)))
    Path(f"{out}_normal.png").write_bytes(encode_png(dx_normal(normal)))
