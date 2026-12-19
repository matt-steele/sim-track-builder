"""The road material's graph, baked to its slots, against the textures composed in numpy.

This is the tolerance compare of NFR-23 for the road: the kn5's atlas textures come
from the layered material's node graph (T-119), and they must stay what
`surface.compose` and `road_look` compose in numpy from the same masks and AO.
"""

from __future__ import annotations

import bpy
import numpy as np
import pytest

from stb_plus.bake import image_difference
from stb_plus.blender.bake import AO_NODE, ATLAS_UV, ao_image, detached_outputs
from stb_plus.blender.bake_slots import BakeTarget, bake_slots, slots_node
from stb_plus.blender.materials import ROAD_SHADER, asphalt
from stb_plus.blender.road_layers import MASK_IMAGE
from stb_plus.blender.road_nodes import read_contract
from stb_plus.build import RoadLook, default_look
from stb_plus.build.road_look import wear_diffuse
from stb_plus.surface import (
    RoadLayers,
    WearMaps,
    blank_layers,
    compose,
    group_contracts,
    group_problems,
)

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


def _layers() -> RoadLayers:
    """Wear masks with a pattern in every field, and paint over one corner."""
    rng = np.random.default_rng(7)
    layers = blank_layers(SIDE, 0.06)
    rows, columns = np.mgrid[0:SIDE, 0:SIDE]
    # Smooth ramps for the continuous fields, so the relief has slopes to bake.
    layers.images["wear"][..., 0] = (rows * 3).astype(np.uint8)
    layers.images["wear"][..., 3] = (columns * 2).astype(np.uint8)
    layers.images["surface"][..., 2] = (
        128 + 40 * np.sin(rows / 5.0) * np.cos(columns / 7.0)
    ).astype(np.uint8)
    layers.images["surface"][..., 0] = (110 + columns // 2).astype(np.uint8)
    # Speckle for the rest, so every channel's wiring is seen.
    for image, channel in (
        ("wear", 1),
        ("wear", 2),
        ("repair", 0),
        ("repair", 1),
        ("repair", 2),
        ("repair", 3),
        ("surface", 1),
    ):
        layers.images[image][..., channel] = rng.integers(0, 120, (SIDE, SIDE), dtype=np.uint8)
    layers.images["surface"][: SIDE // 4, : SIDE // 4, 3] = 255
    return layers


def _ao() -> tuple[bpy.types.Image, np.ndarray]:
    """The AO image, open on the left and occluded to 0.6 on the right, and its bytes."""
    grey = np.tile(np.linspace(255, 153, AO_SIDE).round().astype(np.uint8), (AO_SIDE, 1))
    image = ao_image(AO_SIDE)
    rgba = np.ones((AO_SIDE, AO_SIDE, 4), dtype=np.float32)
    rgba[:, :, :3] = grey[:, :, None] / 255.0
    image.pixels.foreach_set(rgba.ravel())
    return image, grey


def test_the_layered_roads_baked_slots_match_the_numpy_composition() -> None:
    # T-119, FR-35, NFR-23: the layered material bakes to what `compose` makes of the masks.
    road, layers = _road(), _layers()
    wear = compose(layers)
    image, grey = _ao()
    material = asphalt(image, RoadLook(default_look().pack, wear=wear), 4.0)
    road.data.materials.append(material)
    # The slots node sits beside the preview: the material still ends in its own shader.
    assert slots_node(material, ROAD_SHADER).outputs["Shader"].links == ()
    baked = bake_slots(BakeTarget([road], ATLAS_UV, SIDE), ROAD_SHADER)
    # Maps, paint and relief: the same bytes within a level.
    assert image_difference(baked["txMaps"], wear.maps, 1).bad_share == 0.0
    assert np.abs(baked["txDiffuse"][:, :, 3].astype(int) - wear.alpha).max() <= 1
    normal = image_difference(baked["txNormal"], wear.normal, 1)
    assert normal.bad_share == 0.0, normal
    # The colour is the layered colour times the AO, within a level or two of rounding.
    composed = wear_diffuse(grey, wear.colour)
    difference = image_difference(baked["txDiffuse"][:, :, :3], composed, 2)
    assert difference.bad_share == 0.0, difference
    assert difference.mean < 0.6, difference


def test_the_road_groups_keep_their_contracts() -> None:
    # NFR-22: every group the layered road builds has the inputs and outputs it declares.
    road, layers = _road(), _layers()
    image, _ = _ao()
    road.data.materials.append(
        asphalt(image, RoadLook(default_look().pack, wear=compose(layers)), 4.0)
    )
    for name, contract in group_contracts().items():
        assert group_problems(contract, read_contract(bpy.data.node_groups[name])) == [], name
    # The mask images are data, channel packed, and hold the masks to the byte.
    for name, pixels in layers.images.items():
        image = bpy.data.images[MASK_IMAGE.format(name)]
        assert image.alpha_mode == "CHANNEL_PACKED"
        held = np.empty(SIDE * SIDE * 4, dtype=np.float32)
        image.pixels.foreach_get(held)
        assert np.array_equal(np.rint(held * 255).astype(np.uint8).reshape(SIDE, SIDE, 4), pixels)


def test_wear_maps_without_their_masks_are_refused() -> None:
    image, _ = _ao()
    blank = np.zeros((4, 4, 3), dtype=np.uint8)
    wear = WearMaps(blank, blank, blank, blank[:, :, 0])
    with pytest.raises(ValueError, match="no masks"):
        asphalt(image, RoadLook(default_look().pack, wear=wear), 4.0)


def test_an_unworn_roads_diffuse_is_its_ao() -> None:
    road = _road()
    image, grey = _ao()
    road.data.materials.append(asphalt(image, default_look(), 4.0))
    baked = bake_slots(BakeTarget([road], ATLAS_UV, AO_SIDE), ROAD_SHADER)
    expected = np.repeat(grey[:, :, None], 3, axis=2)
    assert image_difference(baked["txDiffuse"][:, :, :3], expected, 4).bad_share == 0.0
    assert not baked["txDiffuse"][:, :, 3].any()


def test_the_ao_node_is_unlinked_for_the_bake_and_linked_back_after() -> None:
    # The bake writes the image the AO node reads; linked, Blender logs a "Circular
    # dependency" per chunk. Unlinked for the bake, every link comes back as it was.
    road = _road()
    image, _ = _ao()
    road.data.materials.append(asphalt(image, default_look(), 4.0))
    tree = road.active_material.node_tree
    node = tree.nodes[AO_NODE]

    def links() -> list[tuple[str, str]]:
        return sorted(
            (link.to_node.name, link.to_socket.identifier) for link in node.outputs[0].links
        )

    before = links()
    assert before
    with detached_outputs([node, node]):
        assert links() == []
    assert links() == before
    with pytest.raises(RuntimeError), detached_outputs([node]):
        raise RuntimeError("the bake failed")
    assert links() == before
