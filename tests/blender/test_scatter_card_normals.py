"""Plant cards' normal pictures hold the build's tangent-space convention (Matt's bake rule).

Four small squares before an orthographic camera: one facing it, one leaning right,
one leaning down, one turned away and leaning left (its back faces the camera). The
rendered colours must read red along the picture's right, green down the picture
(+v of the kn5's UVs), blue towards the camera; a back face shows the side seen.
A cut-out square (alpha 0) leaves the picture transparent.
"""

from __future__ import annotations

import math
from pathlib import Path

import bpy
import numpy as np

from stb_plus.blender.scatter_card_normals import normal_settings, show_normals

WIDTH, HEIGHT = 80, 16
TILT = math.radians(30.0)
LEAN = 0.5 * math.sin(TILT)
"""How far from 0.5 a 30 degree lean moves its channel."""
TOLERANCE = 0.02


def _square(name: str, x: float, turn: tuple[float, float, float]) -> bpy.types.Object:
    """A 0.8 m square at `x`, facing -y (the camera) before `turn`, with a principled material."""
    mesh = bpy.data.meshes.new(name)
    corners = [(-0.4, 0, -0.4), (0.4, 0, -0.4), (0.4, 0, 0.4), (-0.4, 0, 0.4)]
    mesh.from_pydata(corners, [], [(0, 1, 2, 3)])
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    obj.location, obj.rotation_euler = (x, 0.0, 0.0), turn
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    mesh.materials.append(material)
    return obj


def _cut_out(obj: bpy.types.Object) -> None:
    """Links a zero alpha into the square's principled shader, as a leaf texture's would be."""
    tree = obj.data.materials[0].node_tree
    value = tree.nodes.new("ShaderNodeValue")
    value.outputs[0].default_value = 0.0
    tree.links.new(value.outputs[0], tree.nodes["Principled BSDF"].inputs["Alpha"])


def _flat_normal_map(obj: bpy.types.Object) -> None:
    """Links a flat normal map into the square's principled shader, as a scan's would be."""
    tree = obj.data.materials[0].node_tree
    node = tree.nodes.new("ShaderNodeNormalMap")
    node.inputs["Color"].default_value = (0.5, 0.5, 1.0, 1.0)
    tree.links.new(node.outputs["Normal"], tree.nodes["Principled BSDF"].inputs["Normal"])


def _scene(objects: list[bpy.types.Object]) -> bpy.types.Scene:
    """An orthographic camera looking along +y at the squares, Cycles, a transparent film.

    Anything else in the scene (the start-up file's cube) is taken out first.
    """
    scene = bpy.context.scene
    for other in [o for o in scene.objects if o not in objects]:
        bpy.data.objects.remove(other)
    camera = bpy.data.objects.new("stb_test_card_camera", bpy.data.cameras.new("card"))
    scene.collection.objects.link(camera)
    scene.camera = camera
    camera.data.type, camera.data.ortho_scale = "ORTHO", 5.0
    camera.location, camera.rotation_euler = (0.0, -10.0, 0.0), (math.radians(90.0), 0.0, 0.0)
    scene.world = bpy.data.worlds.new("stb_test_card_sky")
    scene.world.use_nodes = True
    scene.render.engine, scene.cycles.device, scene.cycles.samples = "CYCLES", "CPU", 4
    scene.render.film_transparent = True
    scene.render.resolution_x, scene.render.resolution_y = WIDTH, HEIGHT
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    show_normals(objects)
    normal_settings(scene)
    return scene


def test_card_normal_pictures_read_right_down_and_out(tmp_path: Path) -> None:
    squares = [
        _square("stb_test_facing", -2.0, (0.0, 0.0, 0.0)),
        _square("stb_test_right", -1.0, (0.0, 0.0, TILT)),
        _square("stb_test_down", 0.0, (TILT, 0.0, 0.0)),
        _square("stb_test_back", 1.0, (0.0, 0.0, math.pi - TILT)),
        _square("stb_test_cut", 2.0, (0.0, 0.0, 0.0)),
    ]
    _cut_out(squares[-1])
    _flat_normal_map(squares[0])
    # A bare object is left alone.
    bare = bpy.data.objects.new("stb_test_bare", bpy.data.meshes.new("stb_test_bare"))
    scene = _scene([*squares, bare])
    scene.render.filepath = str(tmp_path / "normals.png")
    bpy.ops.render.render(write_still=True)
    image = bpy.data.images.load(str(tmp_path / "normals.png"))
    pixels = np.array(image.pixels[:]).reshape(HEIGHT, WIDTH, 4)
    facing, right, down, back, cut = (pixels[HEIGHT // 2, x] for x in (8, 24, 40, 56, 72))
    out = 0.5 + 0.5 * math.cos(TILT)
    assert np.allclose(facing, (0.5, 0.5, 1.0, 1.0), atol=TOLERANCE)
    assert np.allclose(right, (0.5 + LEAN, 0.5, out, 1.0), atol=TOLERANCE)
    # Leaning down (towards -z) is leaning along +v of the kn5's UVs: green up.
    assert np.allclose(down, (0.5, 0.5 + LEAN, out, 1.0), atol=TOLERANCE)
    # The back of a square leaning right (its front away) leans left as seen.
    assert np.allclose(back, (0.5 - LEAN, 0.5, out, 1.0), atol=TOLERANCE)
    assert cut[3] < TOLERANCE
    assert scene.view_settings.view_transform == "Raw"
    assert not scene.cycles.use_denoising
