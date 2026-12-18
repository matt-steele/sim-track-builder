"""The road material's graph, baked to its slots, against the textures composed in numpy.

This is the tolerance compare of NFR-23 for the road: the kn5's atlas textures now
come from the node graph, and they must stay what `road_look` composed from the same
AO and wear maps.
"""

from __future__ import annotations

import bpy
import numpy as np

from stb_plus.bake import image_difference
from stb_plus.blender.bake import ATLAS_UV, ao_image
from stb_plus.blender.bake_slots import BakeTarget, bake_slots, slots_node
from stb_plus.blender.materials import ROAD_SHADER, asphalt
from stb_plus.build import RoadLook, WearMaps, default_look
from stb_plus.build.road_look import wear_diffuse

SIDE = 64
AO_SIDE = 32


def _road() -> bpy.types.Object:
    """A 1 m square whose atlas UVs fill the image."""
    mesh = bpy.data.meshes.new("stb_test_road")
    mesh.from_pydata([(0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0)], [], [(0, 1, 2), (0, 2, 3)])
    uvs = [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)]
    mesh.uv_layers.new(name=ATLAS_UV).data.foreach_set("uv", np.asarray(uvs, "f4").ravel())
    obj = bpy.data.objects.new("stb_test_road", mesh)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def _wear() -> WearMaps:
    """Wear maps with a pattern in every channel, and paint over one corner."""
    rows, columns = np.mgrid[0:SIDE, 0:SIDE]
    colour = np.dstack([90 + rows, 100 + columns, 110 + (rows + columns) // 2]).astype(np.uint8)
    normal = np.dstack([118 + rows % 20, 138 - columns % 20, np.full_like(rows, 250)])
    maps = np.dstack([rows * 3, columns * 3, np.zeros_like(rows)]).astype(np.uint8)
    alpha = np.zeros((SIDE, SIDE), dtype=np.uint8)
    alpha[: SIDE // 4, : SIDE // 4] = 217
    return WearMaps(colour, normal.astype(np.uint8), maps, alpha)


def _ao() -> tuple[bpy.types.Image, np.ndarray]:
    """The AO image, open on the left and occluded to 0.6 on the right, and its bytes."""
    grey = np.tile(np.linspace(255, 153, AO_SIDE).round().astype(np.uint8), (AO_SIDE, 1))
    image = ao_image(AO_SIDE)
    rgba = np.ones((AO_SIDE, AO_SIDE, 4), dtype=np.float32)
    rgba[:, :, :3] = grey[:, :, None] / 255.0
    image.pixels.foreach_set(rgba.ravel())
    return image, grey


def test_the_worn_roads_baked_slots_match_the_composed_textures() -> None:
    road, wear = _road(), _wear()
    image, grey = _ao()
    material = asphalt(image, RoadLook(default_look().pack, wear=wear), 4.0)
    road.data.materials.append(material)
    # The slots node sits beside the preview: the material still ends in its own shader.
    assert slots_node(material, ROAD_SHADER).outputs["Shader"].links == ()
    baked = bake_slots(BakeTarget([road], ATLAS_UV, SIDE), ROAD_SHADER)
    # The data slots are the wear maps themselves, the paint is the alpha.
    assert image_difference(baked["txNormal"], wear.normal, 1).bad_share == 0.0
    assert image_difference(baked["txMaps"], wear.maps, 1).bad_share == 0.0
    assert np.abs(baked["txDiffuse"][:, :, 3].astype(int) - wear.alpha).max() <= 1
    # The colour is the wear colour times the AO, as composed today, within 4 levels.
    composed = wear_diffuse(grey, wear.colour)
    difference = image_difference(baked["txDiffuse"][:, :, :3], composed, 4)
    assert difference.bad_share < 0.01, difference
    # Where nothing occludes, it is the wear colour to the level.
    assert np.abs(baked["txDiffuse"][:, 0, :3].astype(int) - wear.colour[:, 0]).max() <= 1


def test_an_unworn_roads_diffuse_is_its_ao() -> None:
    road = _road()
    image, grey = _ao()
    road.data.materials.append(asphalt(image, default_look(), 4.0))
    baked = bake_slots(BakeTarget([road], ATLAS_UV, AO_SIDE), ROAD_SHADER)
    expected = np.repeat(grey[:, :, None], 3, axis=2)
    assert image_difference(baked["txDiffuse"][:, :, :3], expected, 4).bad_share == 0.0
    assert not baked["txDiffuse"][:, :, 3].any()
