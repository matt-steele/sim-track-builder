"""Making the photoreal scatter assets from CC0 scans, in Blender (an offline chore).

Not part of a track build: `scripts/blender/build_scatter_assets.py` runs it once per
pack change, and its outputs are committed to the scatter pack. Two jobs:

- Rocks: each scanned rock is decimated to a track-friendly triangle count (UVs
  kept), and its diffuse colour and its detail (the scan's own normal map plus the
  shape the decimation took away) are baked from the full scan onto the low mesh
  with Cycles, selected to active. The low mesh is written as OBJ in the kn5 frame.
- Plants: each scanned plant is rendered orthographically from the side at a few
  turns, and from above, into one square image per view with a transparent
  background. Lit only by a white sky, the pictures carry the plant's colour and its
  own shading in its depths, and AC's sun lights the cards on top. The same views
  rendered showing the scan's normals give the cards' normal map
  (`scatter_card_normals`).

Everything a run needs (assets, objects, sizes, turns) comes from the pack's
`build` recipe; the pure parts (card planes, atlas cells, OBJ text) live in
`stb_plus.scatter`.
"""

from __future__ import annotations

import json
import math
from pathlib import Path
from typing import Any

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector

from stb_plus.blender.bake_normals import bake_high_to_low
from stb_plus.blender.bake_slots import BakeTarget
from stb_plus.blender.scatter_card_normals import NORMAL_SUFFIX, normal_settings, show_normals
from stb_plus.scatter import Shape, view_axes, write_obj

BAKE_CAGE_SHARE = 0.03
"""How far from the low surface a bake looks for the scan, as a share of the rock's size."""
BAKE_RAY_SHARE = 0.08
"""Longest ray of the colour bake, as a share of the rock's size."""
BAKE_MARGIN_PX = 16
"""Texels each island of the colour bake is grown by."""
FRAME_SHARE = 1.04
"""A card picture's side as a share of the plant's larger extent, so leaves stay inside."""
CAMERA_DISTANCE_M = 50.0
"""How far the orthographic camera stands back from the plant."""
WELD_M = 1e-5
"""Corners closer than this are welded before decimating (glTF splits them at UV seams)."""


def kn5_vector(blender: Vector) -> np.ndarray:
    """A Blender vector in the kn5 frame: (x, y, z) -> (x, z, -y)."""
    return np.array([blender.x, blender.z, -blender.y])


def blender_vector(kn5: np.ndarray) -> Vector:
    """A kn5 vector in Blender's frame: (x, y, z) -> (x, -z, y)."""
    return Vector((float(kn5[0]), float(-kn5[2]), float(kn5[1])))


def import_scan(path: Path, names: list[str]) -> list[bpy.types.Object]:
    """Imports a glTF scan into an empty scene and keeps only the objects `names`.

    Each kept object has its transforms applied. Raises ValueError for a name the
    file does not have.
    """
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(path))
    meshes = {obj.name: obj for obj in bpy.context.scene.objects if obj.type == "MESH"}
    missing = sorted(set(names) - set(meshes))
    if missing:
        raise ValueError(f"{path.name} has no objects {missing}")
    for name, obj in meshes.items():
        if name not in names:
            bpy.data.objects.remove(obj)
    kept = [meshes[name] for name in names]
    for obj in kept:
        bpy.ops.object.select_all(action="DESELECT")
        obj.select_set(True)
        bpy.context.view_layer.objects.active = obj
        bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    return kept


def stand_on_origin(objects: list[bpy.types.Object], offsets: list[tuple[float, float]]) -> None:
    """Moves each object's plan centre to its offset (kn5 x, z), the lowest base to height 0."""
    lowest = min(min((o.matrix_world @ Vector(c)).z for c in o.bound_box) for o in objects)
    for obj, (x, z) in zip(objects, offsets, strict=True):
        corners = [obj.matrix_world @ Vector(c) for c in obj.bound_box]
        centre = sum(corners, Vector()) / len(corners)
        obj.location -= Vector((centre.x - x, centre.y + z, lowest))
        bpy.ops.object.select_all(action="DESELECT")
        obj.select_set(True)
        bpy.context.view_layer.objects.active = obj
        bpy.ops.object.transform_apply(location=True)


def triangle_count(obj: bpy.types.Object) -> int:
    """Triangles of `obj`'s mesh once its faces are split into triangles."""
    return sum(len(face.vertices) - 2 for face in obj.data.polygons)


def decimated(high: bpy.types.Object, triangles: int) -> bpy.types.Object:
    """A copy of `high` collapsed to about `triangles` triangles, UVs kept."""
    low = high.copy()
    low.data = high.data.copy()
    low.name = f"{high.name}_low"
    bpy.context.scene.collection.objects.link(low)
    # why: a scan whose corners are split at every UV seam is a heap of loose patches
    # that the collapse cannot shrink (Boulder 01 stopped at 26k of 900); weld them first.
    mesh = bmesh.new()
    mesh.from_mesh(low.data)
    bmesh.ops.remove_doubles(mesh, verts=list(mesh.verts), dist=WELD_M)
    mesh.to_mesh(low.data)
    mesh.free()
    modifier = low.modifiers.new("decimate", "DECIMATE")
    modifier.ratio = min(1.0, triangles / max(1, triangle_count(high)))
    modifier.use_collapse_triangulate = True
    bpy.context.view_layer.objects.active = low
    bpy.ops.object.modifier_apply(modifier=modifier.name)
    return low


def bake_colour(high: bpy.types.Object, low: bpy.types.Object, side: int) -> np.ndarray:
    """Bakes `high`'s diffuse colour onto `low`; uint8 (side, side, 3).

    Rows come top row first (the kn5's v = 0), as the atlas wants them.
    """
    image = bpy.data.images.new(f"bake_{low.name}_colour", side, side, alpha=False)
    material = bpy.data.materials.new(f"bake_{low.name}_colour")
    material.use_nodes = True
    node = material.node_tree.nodes.new("ShaderNodeTexImage")
    node.image = image
    material.node_tree.nodes.active = node
    low.data.materials.clear()
    low.data.materials.append(material)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = 1
    bpy.ops.object.select_all(action="DESELECT")
    high.select_set(True)
    low.select_set(True)
    bpy.context.view_layer.objects.active = low
    size = max(low.dimensions)
    bpy.ops.object.bake(
        type="DIFFUSE",
        pass_filter={"COLOR"},
        use_selected_to_active=True,
        cage_extrusion=size * BAKE_CAGE_SHARE,
        max_ray_distance=size * BAKE_RAY_SHARE,
        margin=BAKE_MARGIN_PX,
    )
    pixels = np.array(image.pixels[:], dtype=np.float32).reshape(side, side, 4)[::-1, :, :3]
    return np.asarray(np.clip(np.rint(pixels * 255.0), 0, 255).astype(np.uint8))


def bake_detail(high: bpy.types.Object, low: bpy.types.Object, side: int) -> np.ndarray:
    """Bakes `high`'s surface onto `low` as a tangent-space normal map; uint8 (S, S, 3).

    S is the power of two at or above `side` (within the loader's largest side).

    The build's own high-to-low bake (`bake_normals`), reaching `BAKE_CAGE_SHARE` of
    the rock's size from the low surface. Rows come top row first, as the atlas wants
    them: the OBJ's UVs are written flipped (`low_shape`), so the bake's rows are too.
    Flipping v also turns the v axis round, so green is turned round with it: the map
    keeps the build's convention (green leans towards +v of the kn5's UVs, as the road's
    and every `bake_stage` map do).
    """
    reach_m = max(low.dimensions) * BAKE_CAGE_SHARE
    # why: the build's bake makes power-of-two maps (`capped_side`); the one at or above
    # `side` keeps every texel of detail, and the pack step fits it to the atlas cell.
    target = BakeTarget([low], low.data.uv_layers[0].name, 1 << (side - 1).bit_length())
    normal = bake_high_to_low([high], target, reach_m).normal[::-1].copy()
    # why: a texel's green measures the lean along v; v' = 1 - v leans the other way.
    normal[:, :, 1] = 255 - normal[:, :, 1]
    return normal


def low_shape(low: bpy.types.Object) -> Shape:
    """`low`'s triangles with their corner normals and first UV layer, in the kn5 frame."""
    mesh = low.data
    mesh.calc_loop_triangles()
    loops = np.array([t.loops[:] for t in mesh.loop_triangles], dtype=np.int64)
    points = np.array([v.co[:] for v in mesh.vertices])
    corner = np.array([loop.vertex_index for loop in mesh.loops])
    normals = np.array([n.vector[:] for n in mesh.corner_normals])
    uvs = np.array([d.uv[:] for d in mesh.uv_layers[0].data])
    to_kn5 = np.array([[1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]])
    flat = loops.ravel()
    return Shape(
        points[corner[flat]] @ to_kn5,
        np.arange(len(flat)).reshape(-1, 3),
        uvs[flat] * np.array([1.0, -1.0]) + np.array([0.0, 1.0]),
        normals[flat] @ to_kn5,
    )


def make_rock(scan: Path, model: dict[str, Any], side: int, out: Path) -> None:
    """Decimates and bakes one rock of the recipe; writes `<name>.obj` and its two maps.

    The maps are raw uint8 arrays (`.npy`) the pack step lays into the atlas.
    """
    (high,) = import_scan(scan, [model["object"]])
    stand_on_origin([high], [(0.0, 0.0)])
    low = decimated(high, int(model["triangles"]))
    name = model["name"]
    np.save(out / f"{name}_diffuse.npy", bake_colour(high, low, side))
    np.save(out / f"{name}_normal.npy", bake_detail(high, low, side))
    (out / f"{name}.obj").write_text(write_obj(low_shape(low)), encoding="utf-8")
    print(f"rock {name}: {triangle_count(low)} triangles")


def card_camera(
    frame: tuple[float, float], turn_deg: float | None, height_m: float
) -> bpy.types.Object:
    """An orthographic camera framing (width, height) metres.

    A side view turned `turn_deg` has the plant's base on the bottom edge; None is the
    view from straight above.
    """
    size_m, frame_height_m = frame
    scene = bpy.context.scene
    camera = bpy.data.objects.new("card_camera", bpy.data.cameras.new("card_camera"))
    scene.collection.objects.link(camera)
    scene.camera = camera
    camera.data.type = "ORTHO"
    # why: ortho_scale spans the picture's larger side by default; a tall cell (trees)
    # must still be `size_m` wide, so the scale is pinned to the width.
    camera.data.sensor_fit = "HORIZONTAL"
    camera.data.ortho_scale = size_m
    right, toward = view_axes(turn_deg or 0.0)
    if turn_deg is None:
        up, back = -toward, np.array([0.0, 1.0, 0.0])
        centre = np.array([0.0, height_m + CAMERA_DISTANCE_M, 0.0])
    else:
        up, back = np.array([0.0, 1.0, 0.0]), toward
        centre = toward * CAMERA_DISTANCE_M + np.array([0.0, frame_height_m / 2.0, 0.0])
    axes = [blender_vector(v) for v in (right, up, back)]
    rotation = Matrix((axes[0], axes[1], axes[2])).transposed()
    camera.matrix_world = Matrix.Translation(blender_vector(centre)) @ rotation.to_4x4()
    return camera


def sky_only(scene: bpy.types.Scene, pixels: tuple[int, int], samples: int) -> None:
    """Cycles on the CPU, a white sky as the only light, a transparent film, no tone map."""
    world = bpy.data.worlds.new("card_sky")
    scene.world = world
    world.use_nodes = True
    background = world.node_tree.nodes["Background"]
    background.inputs[0].default_value = (1.0, 1.0, 1.0, 1.0)
    background.inputs[1].default_value = 1.0
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = samples
    scene.cycles.use_denoising = True
    scene.render.film_transparent = True
    scene.view_settings.view_transform = "Standard"
    scene.render.resolution_x, scene.render.resolution_y = pixels
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.image_settings.color_depth = "8"


def plant_extent(objects: list[bpy.types.Object]) -> tuple[float, float]:
    """(largest distance of any vertex from the plant's axis, height), metres."""
    radius, height = 0.0, 0.0
    for obj in objects:
        points = np.array([obj.matrix_world @ v.co for v in obj.data.vertices])
        radius = max(radius, float(np.linalg.norm(points[:, 0:2], axis=1).max()))
        height = max(height, float(points[:, 2].max()))
    return radius, height


def make_card(scan: Path, model: dict[str, Any], recipe: dict[str, Any], out: Path) -> None:
    """Renders one plant of the recipe from each side turn and from above.

    Writes `<name>_<view>.png` per view, and `<name>_<view>_normal.png` (the view's
    normal map) when the recipe names a `normal` role, and `<name>.json` with the
    plant's size and the picture's width and height in metres, for the pack step to
    build its card. A picture is `cellPx` (width, height) pixels; a low plant can use
    a wide cell.
    """
    parts = model["parts"]
    objects = import_scan(scan, [p["object"] for p in parts])
    for obj, part in zip(objects, parts, strict=True):
        obj.rotation_euler.z = math.radians(part.get("turnDeg", 0.0))
        bpy.ops.object.select_all(action="DESELECT")
        obj.select_set(True)
        bpy.context.view_layer.objects.active = obj
        bpy.ops.object.transform_apply(rotation=True)
    stand_on_origin(objects, [tuple(p.get("offset", (0.0, 0.0))) for p in parts])
    radius, height = plant_extent(objects)
    width_px, height_px = recipe["cellPx"]
    aspect = height_px / width_px
    size = max(2.0 * radius, height / aspect) * FRAME_SHARE
    scene = bpy.context.scene
    sky_only(scene, (int(width_px), int(height_px)), int(recipe["samples"]))
    views: list[float | None] = [*recipe["turnsDeg"], *([None] if recipe.get("top") else [])]
    # why: a recipe naming a normal role renders the views again, showing normals.
    for suffix in ("", *([NORMAL_SUFFIX] if recipe.get("normal") else [])):
        if suffix:
            show_normals(objects)
            normal_settings(scene)
        for index, turn in enumerate(views):
            card_camera((size, size * aspect), turn, height)
            scene.render.filepath = str(out / f"{model['name']}_{index}{suffix}.png")
            bpy.ops.render.render(write_still=True)
    info = {
        "sizeM": size,
        "frameHeightM": size * aspect,
        "heightM": height,
        "radiusM": radius,
        "views": len(views),
    }
    (out / f"{model['name']}.json").write_text(json.dumps(info), encoding="utf-8")
    print(f"card {model['name']}: {len(views)} views, {size:.2f} m")
