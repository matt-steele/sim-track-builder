"""The textured preview loads data textures as Non-Color (TP-86)."""

from __future__ import annotations

import numpy as np

from stb_plus.blender.preview import image_for
from stb_plus.core import encode_dds

SIZE = 4
"""Edge of the test texture in pixels."""


def _data() -> dict[str, bytes]:
    """One tiny DDS texture named `t.dds`."""
    rgba = np.full((SIZE, SIZE, 4), 128, dtype=np.uint8)
    return {"t.dds": encode_dds(rgba)}


def test_colour_textures_load_as_srgb():
    image = image_for("t.dds", _data(), {})
    assert image.colorspace_settings.name == "sRGB"


def test_mask_normal_and_data_textures_load_as_non_color():
    image = image_for("t.dds", _data(), {}, colour=False)
    assert image.colorspace_settings.name == "Non-Color"


def test_a_missing_texture_is_none():
    assert image_for("absent.dds", {}, {}) is None


def test_one_texture_used_as_colour_and_as_data_gets_two_images():
    images: dict = {}
    colour = image_for("t.dds", _data(), images)
    data = image_for("t.dds", _data(), images, colour=False)
    assert colour is not data
    assert colour.colorspace_settings.name == "sRGB"
    assert data.colorspace_settings.name == "Non-Color"
    assert image_for("t.dds", _data(), images) is colour
