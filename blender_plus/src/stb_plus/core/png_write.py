"""A small PNG writer (no Pillow) for the visual check's actual and diff pictures.

Writes 8-bit grey, RGB or RGBA, filter type 0 on every row, one IDAT chunk. That is all a
test picture needs; `stb_plus.core.read_png` reads the result back.
"""

from __future__ import annotations

import struct
import zlib

import numpy as np

SIGNATURE = b"\x89PNG\r\n\x1a\n"
"""The eight bytes every PNG file starts with."""
COLOUR_TYPES = {1: 0, 3: 2, 4: 6}
"""PNG colour type by channel count: grey, RGB, RGBA."""
BIT_DEPTH = 8
"""Bits per sample written."""
COMPRESSION_LEVEL = 6
"""zlib level: the default trade of size against time."""


def encode_png(pixels: np.ndarray) -> bytes:
    """The PNG file for `pixels`, uint8, shaped (height, width) for grey or (height, width, 3 or 4).

    Raises ValueError for any other shape or type.
    """
    # Step 1: check the input; a wrong shape must fail loudly, not write a bad file.
    if pixels.ndim == 2:
        pixels = pixels[:, :, np.newaxis]
    if pixels.dtype != np.uint8 or pixels.ndim != 3 or pixels.shape[2] not in COLOUR_TYPES:
        raise ValueError(
            f"need uint8 (h, w) or (h, w, 3|4) pixels, got {pixels.dtype} {pixels.shape}"
        )
    height, width, channels = pixels.shape
    # Step 2: each row gets a leading filter byte of 0 (no filter), then deflate.
    rows = np.concatenate([np.zeros((height, 1), np.uint8), pixels.reshape(height, -1)], axis=1)
    header = struct.pack(">IIBBBBB", width, height, BIT_DEPTH, COLOUR_TYPES[channels], 0, 0, 0)
    body = zlib.compress(rows.tobytes(), COMPRESSION_LEVEL)
    return SIGNATURE + _chunk(b"IHDR", header) + _chunk(b"IDAT", body) + _chunk(b"IEND", b"")


def _chunk(kind: bytes, data: bytes) -> bytes:
    """One PNG chunk: length, type, data and the CRC of type plus data."""
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
