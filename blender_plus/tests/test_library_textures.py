"""Library pack textures (T-44; FR-25, NFR-5): scans keep their colour and shrink to size."""

import numpy as np
import pytest

from stb_plus.core import FormatError, decode_dds
from stb_plus.library.textures import build_library_texture, shrink_to
from test_png import encode as encode_rows


def encode(pixels):
    return encode_rows(pixels, [0] * pixels.shape[0])


def test_shrink_to_averages_two_by_two_blocks_until_it_fits():
    pixels = np.zeros((8, 8, 3), dtype=np.uint8)
    pixels[::2, ::2] = 200  # one bright texel in every 2x2 block
    half = shrink_to(pixels, 4)
    assert half.shape == (4, 4, 3)
    assert np.all(half == 50)
    assert shrink_to(pixels, 8) is pixels
    assert shrink_to(pixels, 2).shape == (2, 2, 3)


def test_shrink_to_refuses_odd_sides_and_bad_limits():
    with pytest.raises(ValueError, match="cannot halve"):
        shrink_to(np.zeros((6, 3, 3), dtype=np.uint8), 2)
    with pytest.raises(ValueError, match="at least 1"):
        shrink_to(np.zeros((4, 4, 3), dtype=np.uint8), 0)


def test_build_keeps_colour_reports_brightness_and_shrinks():
    rgb = np.full((16, 16, 3), (90, 120, 60), dtype=np.uint8)
    data, luma = build_library_texture(encode(rgb), "BC1", 8)
    image = decode_dds(data)[0]
    assert image.shape == (8, 8, 4)
    assert np.allclose(image[0, 0, :3], (90, 120, 60), atol=4)
    assert luma == pytest.approx(0.2126 * 90 + 0.7152 * 120 + 0.0722 * 60)


def test_bc3_keeps_alpha_and_bc1_and_grey_sources_are_opaque():
    rgba = np.zeros((8, 8, 4), dtype=np.uint8)
    rgba[:, :, 3] = 0
    rgba[:4, :, 3] = 255
    kept = decode_dds(build_library_texture(encode(rgba), "BC3", 8)[0])[0]
    assert kept[0, 0, 3] == 255
    assert kept[7, 0, 3] == 0
    dropped = decode_dds(build_library_texture(encode(rgba), "BC1", 8)[0])[0]
    assert np.all(dropped[:, :, 3] == 255)
    grey = np.full((8, 8, 1), 77, dtype=np.uint8)
    flat = decode_dds(build_library_texture(encode(grey), "BC3", 8)[0])[0]
    assert np.all(flat[:, :, 3] == 255)
    assert abs(int(flat[0, 0, 0]) - 77) <= 4


def test_build_refuses_a_file_that_is_not_a_png():
    with pytest.raises(FormatError):
        build_library_texture(b"not a png", "BC1", 8)


def test_tint_grades_each_channel_and_clips():
    rgb = np.full((8, 8, 3), (80, 60, 200), dtype=np.uint8)
    image = decode_dds(build_library_texture(encode(rgb), "BC1", 8, (0.5, 1.5, 2.0))[0])[0]
    assert np.allclose(image[0, 0, :3], (40, 90, 255), atol=4)
