"""PNG reader (T-19; FR-9): every filter, both depths, the three colour types, bad files."""

import struct
import zlib

import numpy as np
import pytest

from stb_plus.core import FormatError, read_png
from stb_plus.core.png import SIGNATURE, inflate, paeth


def chunk(kind, body):
    """One PNG chunk with its CRC."""
    return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))


def encode(pixels, filters, depth=8):
    """PNG bytes for `pixels` (h, w, c) with one filter type per row (encoder side)."""
    height, width, channels = pixels.shape
    colour = {1: 0, 3: 2, 4: 6}[channels]
    samples = pixels.astype(">u2") if depth == 16 else pixels.astype(np.uint8)
    rows = samples.reshape(height, -1).view(np.uint8).reshape(height, -1).astype(int)
    bpp = channels * depth // 8
    out, above = b"", np.zeros(rows.shape[1], dtype=int)
    for y, kind in enumerate(filters):
        row = rows[y]
        left = np.concatenate([np.zeros(bpp, dtype=int), row[:-bpp]])
        corner = np.concatenate([np.zeros(bpp, dtype=int), above[:-bpp]])
        predictor = {
            0: np.zeros_like(row),
            1: left,
            2: above,
            3: (left + above) // 2,
            4: np.array([paeth(a, b, c) for a, b, c in zip(left, above, corner, strict=True)]),
        }[kind]
        out += bytes([kind]) + bytes(((row - predictor) % 256).astype(np.uint8))
        above = row
    header = struct.pack(">IIBBBBB", width, height, depth, colour, 0, 0, 0)
    return (
        SIGNATURE
        + chunk(b"IHDR", header)
        + chunk(b"tEXt", b"note\x00skipped")
        + chunk(b"IDAT", zlib.compress(out)[:5])
        + chunk(b"IDAT", zlib.compress(out)[5:])
        + chunk(b"IEND", b"")
    )


def image(height, width, channels, top=255):
    rng = np.random.default_rng(height * width + channels)
    return rng.integers(0, top + 1, size=(height, width, channels))


@pytest.mark.parametrize("channels", [1, 3, 4])
def test_every_filter_decodes_8_bit(channels):
    pixels = image(5, 7, channels)
    decoded = read_png(encode(pixels, [0, 1, 2, 3, 4]))
    assert decoded.dtype == np.uint8
    assert (decoded == pixels).all()


def test_16_bit_samples_round_to_8_bits():
    pixels = image(5, 3, 3, top=65535)
    decoded = read_png(encode(pixels, [4, 3, 1, 2, 0], depth=16))
    expected = (pixels * 255 + 32767) // 65535
    assert (decoded == expected).all()


def test_paeth_picks_the_nearest_neighbour():
    assert paeth(10, 20, 10) == 20
    assert paeth(20, 10, 10) == 20
    assert paeth(10, 10, 20) == 10
    assert paeth(5, 100, 90) == 5
    assert paeth(100, 5, 10) == 100
    assert paeth(50, 60, 100) == 50


def test_bad_files_are_refused():
    good = encode(image(2, 2, 3), [0, 0])
    with pytest.raises(FormatError, match="not a PNG"):
        read_png(b"GIF89a")
    with pytest.raises(FormatError, match="past the end"):
        read_png(good[:45])
    with pytest.raises(FormatError, match="no header"):
        read_png(SIGNATURE + chunk(b"IEND", b""))
    with pytest.raises(FormatError, match="wrong size"):
        read_png(SIGNATURE + chunk(b"IHDR", b"\x00" * 5))
    interlaced = struct.pack(">IIBBBBB", 2, 2, 8, 2, 0, 0, 1)
    with pytest.raises(FormatError, match="unsupported"):
        read_png(SIGNATURE + chunk(b"IHDR", interlaced))
    huge = struct.pack(">IIBBBBB", 1 << 20, 2, 8, 2, 0, 0, 0)
    with pytest.raises(FormatError, match="out of range"):
        read_png(SIGNATURE + chunk(b"IHDR", huge))
    header = chunk(b"IHDR", struct.pack(">IIBBBBB", 2, 2, 8, 2, 0, 0, 0))
    with pytest.raises(FormatError, match="damaged"):
        read_png(SIGNATURE + header + chunk(b"IDAT", b"not zlib"))
    with pytest.raises(FormatError, match="expected"):
        read_png(SIGNATURE + header + chunk(b"IDAT", zlib.compress(b"\x00" * 3)))
    bad_filter = zlib.compress(bytes([9] + [0] * 6) * 2)
    with pytest.raises(FormatError, match="unknown PNG filter"):
        read_png(SIGNATURE + header + chunk(b"IDAT", bad_filter))


def test_an_oversized_stream_is_cut_off_at_the_promised_size():
    # T-34: a stream that inflates past the header's size is refused, without
    # inflating it all (a 2 x 2 RGB image promises 14 bytes; this holds 64 MiB).
    header = chunk(b"IHDR", struct.pack(">IIBBBBB", 2, 2, 8, 2, 0, 0, 0))
    bomb = zlib.compress(b"\x00" * (64 << 20), 9)
    with pytest.raises(FormatError, match="15 bytes, expected 14"):
        read_png(SIGNATURE + header + chunk(b"IDAT", bomb))


def test_a_header_promising_too_many_bytes_is_refused_before_inflating():
    # T-34: 16384 x 16384 16-bit RGBA is 2 GiB, over MAX_IMAGE_BYTES.
    header = chunk(b"IHDR", struct.pack(">IIBBBBB", 16384, 16384, 16, 6, 0, 0, 0))
    with pytest.raises(FormatError, match="would be"):
        read_png(SIGNATURE + header + chunk(b"IDAT", b"never read"))


def test_inflate_stops_at_the_limit_and_refuses_damage():
    data = zlib.compress(b"abcdef" * 100)
    assert inflate(data, 4) == b"abcd"
    with pytest.raises(FormatError, match="damaged"):
        inflate(b"not zlib", 4)
