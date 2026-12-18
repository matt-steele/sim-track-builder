"""Uncompressed DDS: the editor's kerb, wall and paint textures (T-75, FR-2, NFR-12)."""

import numpy as np
import pytest

from stb_plus.core import FormatError, check_dds, decode_dds, read_info
from stb_plus.core.dds import CAPS, FLAGS, HEADER, HEADER_SIZE, MAGIC, PIXEL_FORMAT_SIZE, mip_sizes
from stb_plus.core.dds_raw import (
    PIXEL_ALPHA,
    PIXEL_RGB,
    RawLayout,
    decode_raw,
    raw_layout,
    raw_level_bytes,
)
from test_dds import editor_textures

BGRA = (0xFF0000, 0xFF00, 0xFF, 0xFF000000)
"""The editor's masks: red, green, blue, alpha (B8G8R8A8 in memory)."""


def raw_dds(image, bits=32, masks=BGRA, flags=PIXEL_RGB | PIXEL_ALPHA):
    """A one-level uncompressed DDS of `image` (h, w, 4) stored by `masks`."""
    height, width = image.shape[:2]
    texel = bits // 8
    out = np.zeros((height, width, texel), np.uint8)
    for channel, mask in enumerate(masks):
        if mask:
            out[:, :, (mask.bit_length() - 1) // 8] = image[:, :, channel]
    head = HEADER.pack(
        MAGIC, HEADER_SIZE, FLAGS, height, width, 0, 0, 1,
        PIXEL_FORMAT_SIZE, flags, b"\0\0\0\0", bits, *masks, CAPS, 0, 0, 0,
    )  # fmt: skip
    return head + out.tobytes()


def image(height=4, width=8):
    rng = np.random.default_rng(5)
    return rng.integers(0, 256, (height, width, 4), dtype=np.uint8)


def test_the_editors_uncompressed_textures_decode_with_their_colours():
    textures = editor_textures()
    kerb = decode_dds(textures["kerb.dds"])
    assert kerb[0].shape == (512, 512, 4)
    assert kerb[-1].shape == (1, 1, 4)
    # Red and white kerb: red dominates the mean; yellow paint is yellow.
    red, green, blue = kerb[0].reshape(-1, 4).mean(axis=0)[:3]
    assert red > green + 50
    assert red > blue + 50
    yellow = decode_dds(textures["paint_yellow.dds"])[0].reshape(-1, 4).mean(axis=0)
    assert yellow[0] > 200
    assert yellow[1] > 150
    assert yellow[2] < 60
    for name in ("wall_concrete.dds", "wall_armco.dds", "paint_white.dds"):
        assert check_dds(textures[name]).raw == RawLayout(4, (2, 1, 0, 3)), name


def test_a_32_bit_texture_comes_back_exactly():
    picture = image()
    assert np.array_equal(decode_dds(raw_dds(picture))[0], picture)


def test_rgb_without_alpha_is_opaque():
    picture = image()
    data = raw_dds(picture, bits=24, masks=(0xFF, 0xFF00, 0xFF0000, 0), flags=PIXEL_RGB)
    level = decode_dds(data)[0]
    assert np.array_equal(level[:, :, :3], picture[:, :, :3])
    assert (level[:, :, 3] == 255).all()


def test_an_alpha_mask_without_its_flag_is_ignored():
    assert raw_layout(PIXEL_RGB, 32, BGRA).channels == (2, 1, 0, -1)


def test_layouts_this_reader_cannot_follow_are_refused():
    with pytest.raises(FormatError, match="16 bits"):
        raw_layout(PIXEL_RGB, 16, (0xF800, 0x7E0, 0x1F, 0))
    with pytest.raises(FormatError, match="whole byte"):
        raw_layout(PIXEL_RGB, 32, (0x3FF00000, 0xFFC00, 0x3FF, 0))
    with pytest.raises(FormatError, match="red, green or blue"):
        raw_layout(PIXEL_RGB, 32, (0, 0xFF00, 0xFF, 0))


def test_a_cut_short_uncompressed_file_is_refused_by_check_and_decode():
    data = raw_dds(image())
    for cut in (data[:-1], data[: HEADER.size]):
        with pytest.raises(FormatError, match="past the end"):
            decode_dds(cut)
        with pytest.raises(FormatError, match="past the end"):
            check_dds(cut)


def test_level_bytes_and_decode_raw_follow_the_layout():
    layout = RawLayout(3, (0, 1, 2, -1))
    assert raw_level_bytes(4, 2, layout) == 24
    level = decode_raw(bytes(range(24)), 0, (4, 2), layout)
    assert level[1, 3].tolist() == [21, 22, 23, 255]
    assert read_info(raw_dds(image())).fourcc == b""
    assert mip_sizes(8, 4)[1] == (4, 2)
