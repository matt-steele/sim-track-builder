"""Wear masks (T-119, FR-35): the layered road material's twelve fields in three images."""

import numpy as np
import pytest

from stb_plus.build.wear_masks import (
    MASK_IMAGES,
    RANGES,
    RoadLayers,
    blank_layers,
    decode,
    encode,
    encode_image,
    field_range,
    mask_channel,
)


def test_every_field_has_one_channel_and_the_images_hold_four():
    names = [name for fields in MASK_IMAGES.values() for name in fields]
    assert len(names) == len(set(names)) == 12
    assert all(len(fields) == 4 for fields in MASK_IMAGES.values())
    assert mask_channel("rubber") == ("wear", 0)
    assert mask_channel("painted") == ("surface", 3)
    with pytest.raises(KeyError, match="no wear mask"):
        mask_channel("puddles")


def test_ranged_fields_round_trip_within_a_step():
    for name, (low, high) in RANGES.items():
        values = np.linspace(low, high, 101)
        back = decode(encode(values, name), name)
        assert np.abs(back - values).max() <= (high - low) / 255 / 2 + 1e-6
    assert field_range("dust") == (0.0, 1.0)
    # Values outside a range are clipped, not wrapped.
    assert encode(np.array([-0.5, 1.5]), "rubber").tolist() == [0, 255]


def test_encode_image_fills_missing_fields_with_their_neutral_value():
    texels = encode_image({"rubber": np.ones((2, 3))}, "wear")
    assert texels.shape == (2, 3, 4)
    assert texels.dtype == np.uint8
    assert np.all(texels[..., 0] == 255)
    assert not texels[..., 1:].any()
    surface = encode_image({"painted": np.zeros((1, 1))}, "surface")
    assert decode(surface[..., 0], "tone")[0, 0] == pytest.approx(1.0, abs=0.003)
    assert decode(surface[..., 2], "relief")[0, 0] == pytest.approx(0.0, abs=0.004)


def test_blank_layers_are_a_road_with_no_wear():
    layers = blank_layers(8, 0.05)
    assert isinstance(layers, RoadLayers)
    assert layers.side == 8
    assert layers.texel_m == 0.05
    assert not layers.field("rubber").any()
    assert np.allclose(layers.field("tone"), 1.0, atol=0.003)
    assert layers.field("dust", slice(0, 2)).shape == (2, 8)
    # Each image is its own array, so filling one strip leaves the others blank.
    layers.images["wear"][0, 0, 0] = 255
    assert layers.field("rubber")[0, 0] == 1.0
    assert layers.field("rubber")[1, 0] == 0.0
