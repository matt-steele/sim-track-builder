"""PNG writer for the visual check (T-68; NFR-21): round trip through the core reader."""

import numpy as np
import pytest

from stb_plus.core import read_png
from stb_plus.visual import encode_png
from stb_plus.visual.png_write import _chunk


@pytest.mark.parametrize("channels", [3, 4])
def test_encode_png_round_trips(channels):
    """What the writer encodes, the core reader decodes to the same pixels."""
    rng = np.random.default_rng(7)
    pixels = rng.integers(0, 256, (5, 7, channels), dtype=np.uint8)
    assert np.array_equal(read_png(encode_png(pixels)), pixels)


@pytest.mark.parametrize(
    "pixels",
    [np.zeros((2, 2, 3), np.float32), np.zeros((2, 2), np.uint8), np.zeros((2, 2, 2), np.uint8)],
)
def test_encode_png_rejects_other_shapes(pixels):
    """Float pixels, grey and two-channel arrays are refused, not written wrong."""
    with pytest.raises(ValueError, match="uint8"):
        encode_png(pixels)


def test_chunk_layout():
    """A chunk is length, type, data and a CRC: 12 bytes plus the data."""
    chunk = _chunk(b"IEND", b"")
    assert chunk[:8] == b"\x00\x00\x00\x00IEND"
    assert len(chunk) == 12
