"""DDS encoder and decoder (T-18; FR-9, FR-13): layout, quality and refusal of bad input.

The layout is checked against the editor's own DDS files in the Cholla r2 export:
same header fields and file size for the same format and size. Quality is checked by
decoding what was encoded.
"""

import struct
import zipfile
from pathlib import Path

import numpy as np
import pytest

from stb_plus.core import FormatError, check_dds, decode_dds, encode_dds, read_kn5
from stb_plus.core.dds import (
    HEADER,
    alpha_blocks,
    colour_blocks,
    level_bytes,
    mip_sizes,
    read_info,
)
from stb_plus.core.dds_encode import (
    alpha_bytes,
    colour_bytes,
    downsample,
    keep_coverage,
    spread_colour_bytes,
    tile,
    to_565,
)

CHOLLA = (
    Path(__file__).resolve().parents[1]
    / "contract"
    / "fixtures"
    / "cholla_ridge_r2"
    / "cholla_ridge_ac.zip"
)


def editor_textures():
    """{name: bytes} of the textures in the Cholla r2 export's kn5."""
    with zipfile.ZipFile(CHOLLA) as archive:
        name = next(n for n in archive.namelist() if n.endswith(".kn5"))
        kn5 = read_kn5(archive.read(name))
    return {t.name: t.data for t in kn5.textures}


def gradient(height, width, channels=3):
    """A smooth test image: one tinted diagonal ramp (as photos mostly vary in
    brightness), plus a falling alpha ramp when `channels` is 4."""
    y, x = np.mgrid[0:height, 0:width]
    ramp = (x / max(1, width - 1) + y / max(1, height - 1)) / 2
    tint = np.array([0.9, 0.8, 0.6])
    layers = [20 + 220 * ramp[:, :, None] * tint]
    if channels == 4:
        layers.append(255 - 255 * ramp[:, :, None])
    return np.rint(np.concatenate(layers, axis=2)).astype(np.uint8)


def test_mip_sizes_halve_down_to_one():
    assert mip_sizes(8, 2) == [(8, 2), (4, 1), (2, 1), (1, 1)]
    assert mip_sizes(1, 1) == [(1, 1)]


def test_header_and_size_match_the_editors_textures():
    textures = editor_textures()
    for name, fmt in (("road.dds", "BC1"), ("runoff.dds", "BC3")):
        reference = textures[name]
        info = read_info(reference)
        ours = encode_dds(gradient(info.height, info.width), fmt)
        assert len(ours) == len(reference), name
        mine, theirs = HEADER.unpack_from(ours), HEADER.unpack_from(reference)
        # Size, height, width, linear size, mips, pixel format size and flags, fourCC.
        for field in (1, 3, 4, 5, 7, 8, 9, 10):
            assert mine[field] == theirs[field], (name, field)


def test_decoder_reads_every_editor_block_texture():
    for name, data in editor_textures().items():
        if data[84:88] not in (b"DXT1", b"DXT5"):
            continue
        levels = decode_dds(data)
        info = read_info(data)
        assert levels[0].shape == (info.height, info.width, 4), name
        assert levels[-1].shape == (1, 1, 4), name


def test_encoding_a_gradient_stays_close():
    image = gradient(64, 32, 4)
    for fmt, channels in (("BC1", 3), ("BC3", 4)):
        levels = decode_dds(encode_dds(image[:, :, :channels], fmt))
        error = np.abs(levels[0][:, :, :channels].astype(int) - image[:, :, :channels])
        assert error.mean() < 2.0, fmt
        assert error.max() <= 12, fmt
        assert len(levels) == 7  # 64x32 down to 1x1
    assert (decode_dds(encode_dds(image[:, :, :3], "BC1"))[0][:, :, 3] == 255).all()


def test_flat_colours_and_alpha_come_back_exactly():
    # 565-exact colour and any alpha: flat fills must not drift (dev bible: masks, maps).
    image = np.zeros((8, 8, 4), dtype=np.uint8)
    image[:] = (255, 0, 0, 0)
    levels = decode_dds(encode_dds(image, "BC3"))
    for level in levels:
        assert (level == (255, 0, 0, 0)).all()
    grey = np.full((4, 4, 3), 128, dtype=np.uint8)
    back = decode_dds(encode_dds(grey))[0][:, :, :3].astype(int)
    assert np.abs(back - 128).max() <= 4  # RGB565 rounding


def test_mips_average_the_level_above():
    image = np.zeros((4, 4, 3), dtype=np.uint8)
    image[:, 2:] = 200
    level = downsample(image.astype(float), 2, 2)
    assert level[:, :, 0].tolist() == [[0.0, 200.0], [0.0, 200.0]]
    assert downsample(np.ones((1, 4, 4)), 2, 1).shape == (1, 2, 4)


def test_tile_pads_small_levels_by_repeating_edges():
    image = np.arange(2 * 2 * 1, dtype=np.uint8).reshape(2, 2, 1)
    blocks = tile(image)
    assert blocks.shape == (1, 16, 1)
    assert (
        blocks[0, :, 0].reshape(4, 4).tolist() == [[0, 1, 1, 1], [2, 3, 3, 3]] + [[2, 3, 3, 3]] * 2
    )


def test_colour_blocks_round_trip_and_use_four_colour_mode():
    blocks = np.zeros((2, 16, 3))
    blocks[0, :8] = (255, 255, 255)
    blocks[1] = (10, 200, 30)
    raw = colour_bytes(blocks)
    c0, c1 = raw[:, 0] | (raw[:, 1].astype(int) << 8), raw[:, 2] | (raw[:, 3].astype(int) << 8)
    assert c0[0] > c1[0]
    assert c0[1] == c1[1]
    texels = colour_blocks(raw, four_colour=False)
    assert (texels[0, :8, :3] == 255).all()
    assert (texels[0, 8:, :3] == 0).all()
    assert np.abs(texels[1, :, :3].astype(int) - (10, 200, 30)).max() <= 4
    assert to_565(np.array([[255.0, 255.0, 255.0]]))[0] == 0xFFFF


def test_three_colour_bc1_blocks_decode_with_transparent_black():
    # c0 <= c1 selects the three-colour mode; index 3 is transparent black.
    raw = np.array([[0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]], dtype=np.uint8)
    texels = colour_blocks(raw, four_colour=False)
    assert (texels[0] == 0).all()
    raw[0, 4:] = 0x55  # index 1: the second endpoint, white
    assert (colour_blocks(raw, four_colour=False)[0] == 255).all()


def test_alpha_blocks_round_trip_both_modes():
    alpha = np.array([np.linspace(0, 255, 16), np.full(16, 77)]).astype(np.uint8)
    raw = alpha_bytes(alpha)
    assert raw[0, 0] > raw[0, 1]
    back = alpha_blocks(raw)
    assert np.abs(back.astype(int) - alpha).max() <= 19
    assert (back[1] == 77).all()
    # The six-level mode (a0 <= a1) holds 0 and 255 at indices 6 and 7.
    six = np.array([[10, 20, 0b00111110, 0, 0, 0, 0, 0]], dtype=np.uint8)
    assert alpha_blocks(six)[0, :2].tolist() == [0, 255]


def test_encoder_refuses_bad_input():
    with pytest.raises(ValueError, match="format"):
        encode_dds(np.zeros((4, 4, 3), np.uint8), "BC7")
    with pytest.raises(ValueError, match="uint8"):
        encode_dds(np.zeros((4, 4, 3)), "BC1")
    with pytest.raises(ValueError, match="powers of two"):
        encode_dds(np.zeros((12, 4, 3), np.uint8))


def test_decoder_refuses_bad_files():
    good = encode_dds(gradient(8, 8))
    with pytest.raises(FormatError, match="header"):
        decode_dds(good[:20])
    with pytest.raises(FormatError, match="not a DDS"):
        decode_dds(b"XXXX" + good[4:])
    with pytest.raises(FormatError, match="pixel format"):
        decode_dds(good[:84] + b"DXT3" + good[88:])
    huge = good[:12] + struct.pack("<I", 1 << 20) + good[16:]
    with pytest.raises(FormatError, match="out of range"):
        decode_dds(huge)
    with pytest.raises(FormatError, match="past the end"):
        decode_dds(good[: HEADER.size + level_bytes(8, 8, b"DXT1") - 1])


def test_batches_do_not_change_the_output(monkeypatch):
    image = gradient(32, 32, 4)
    whole = encode_dds(image, "BC3")
    monkeypatch.setattr("stb_plus.core.dds_encode.BATCH_BLOCKS", 7)
    assert encode_dds(image, "BC3") == whole


def test_alpha_tested_mips_keep_the_top_levels_coverage():
    # Scattered leaves on a quarter of the texels: plain averaging drops them under 0.5.
    image = np.zeros((64, 64, 4), dtype=np.uint8)
    image[np.random.default_rng(3).random((64, 64)) < 0.25] = 255
    plain = decode_dds(encode_dds(image, "BC3"))
    kept = decode_dds(encode_dds(image, "BC3", alpha_ref=0.5))
    assert np.mean(plain[3][:, :, 3] > 127) == 0.0
    assert np.mean(kept[3][:, :, 3] > 127) == pytest.approx(0.25, abs=0.1)
    assert np.mean(kept[0][:, :, 3] > 127) == pytest.approx(0.25, abs=0.02)
    level = np.zeros((2, 2, 4))
    np.testing.assert_array_equal(keep_coverage(level, 0.5, 0.5), level)
    np.testing.assert_array_equal(keep_coverage(level, 1.0, 0.5), level)


def test_check_dds_refuses_exactly_what_the_decoder_refuses():
    # T-72: the output checks prove a texture loads without decoding it; every
    # truncated prefix must fail (or pass) both ways alike.
    good = encode_dds(gradient(16, 8, 4), "BC3")
    assert check_dds(good) == read_info(good)
    for end in range(0, len(good), 7):
        try:
            decode_dds(good[:end])
        except FormatError as error:
            with pytest.raises(FormatError, match=str(error)[:20]):
                check_dds(good[:end])
        else:
            check_dds(good[:end])


def test_flat_blocks_skip_the_axis_search_with_the_same_bytes():
    # T-72: a block of one colour takes the short path; its bytes equal the search's.
    rng = np.random.default_rng(4)
    flat = np.repeat(rng.integers(0, 256, (50, 1, 3)), 16, axis=1).astype(np.float64)
    noisy = rng.integers(0, 256, (50, 16, 3)).astype(np.float64)
    mixed = np.concatenate([flat, noisy])[rng.permutation(100)]
    assert colour_bytes(mixed).tobytes() == spread_colour_bytes(mixed).tobytes()
    assert colour_bytes(flat)[:, 4:].max() == 0


def test_dropped_levels_are_the_full_files_lower_levels():
    # T-71: dropping the top level keeps every lower level byte for byte.
    image = gradient(32, 16, 4)
    full, half = encode_dds(image, "BC3"), encode_dds(image, "BC3", drop_levels=1)
    info = read_info(half)
    assert (info.width, info.height, info.mips) == (8, 16, read_info(full).mips - 1)
    top = HEADER.size + level_bytes(16, 32, b"DXT5")
    assert half[HEADER.size :] == full[top:]
    with pytest.raises(ValueError, match="cannot drop"):
        encode_dds(image, "BC1", drop_levels=-1)
    with pytest.raises(ValueError, match="cannot drop"):
        encode_dds(image, "BC1", drop_levels=read_info(full).mips)
