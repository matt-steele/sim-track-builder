"""A single-channel float32 OpenEXR writer (the terrain height map, STBG-FR-11).

Scanline images with ZIPS compression (one scanline per block), one `Y` channel of 32-bit
floats: all the `.stbg` terrain needs, written without a library. The layout follows the
OpenEXR file format: magic and version, the attribute list, the line offset table, then one
block (line number, byte count, compressed bytes) per scanline.
"""

from __future__ import annotations

import struct
import zlib

import numpy as np

EXR_MAGIC = b"v/1\x01"
"""First four bytes of an OpenEXR file."""
EXR_VERSION = struct.pack("<I", 2)
"""Version 2, no flags: a single-part scanline file."""
CHANNEL = b"Y\x00"
"""Name of the one channel."""
PIXEL_FLOAT = 2
"""OpenEXR pixel type code for 32-bit float."""
COMPRESSION_ZIPS = 2
"""OpenEXR compression code for zlib, one scanline per block."""
LINE_ORDER_INCREASING = 0
"""OpenEXR line order code: first line first."""
ZLIB_LEVEL = 6
"""zlib compression level."""
PREDICTOR_BIAS = 128
"""Offset the OpenEXR zip predictor adds to each byte difference."""
BYTE_MODULUS = 256
"""Number of values a byte takes (the predictor wraps around)."""
INT_SIZE = 4
"""Bytes in an int32."""
OFFSET_SIZE = 8
"""Bytes in a line offset table entry."""


def _attribute(name: str, kind: str, value: bytes) -> bytes:
    """One header attribute: name, type, byte size and value."""
    return name.encode() + b"\x00" + kind.encode() + b"\x00" + struct.pack("<i", len(value)) + value


def _header(columns: int, rows: int) -> bytes:
    """The attribute list of a `columns` x `rows` image, ending in the header's zero byte."""
    channel = CHANNEL + struct.pack("<iBxxxii", PIXEL_FLOAT, 0, 1, 1)
    window = struct.pack("<iiii", 0, 0, columns - 1, rows - 1)
    attributes = [
        _attribute("channels", "chlist", channel + b"\x00"),
        _attribute("compression", "compression", bytes([COMPRESSION_ZIPS])),
        _attribute("dataWindow", "box2i", window),
        _attribute("displayWindow", "box2i", window),
        _attribute("lineOrder", "lineOrder", bytes([LINE_ORDER_INCREASING])),
        _attribute("pixelAspectRatio", "float", struct.pack("<f", 1.0)),
        _attribute("screenWindowCenter", "v2f", struct.pack("<ff", 0.0, 0.0)),
        _attribute("screenWindowWidth", "float", struct.pack("<f", 1.0)),
    ]
    return b"".join(attributes) + b"\x00"


def compress_line(raw: bytes) -> bytes:
    """One scanline's bytes as OpenEXR's zip does: split even and odd bytes, delta, deflate."""
    data = np.frombuffer(raw, dtype=np.uint8)
    split = np.concatenate([data[0::2], data[1::2]]).astype(np.int16)
    delta = split.copy()
    delta[1:] = (split[1:] - split[:-1] + PREDICTOR_BIAS) % BYTE_MODULUS
    return zlib.compress(delta.astype(np.uint8).tobytes(), ZLIB_LEVEL)


def exr_bytes(heights: np.ndarray) -> bytes:
    """An OpenEXR file of `heights`, a finite (rows, columns) array, as one float channel.

    Raises ValueError for a shape that is not two-dimensional and non-empty, or for a
    value that is not finite.
    """
    # Step 1: check the picture.
    if heights.ndim != 2 or not heights.size:
        raise ValueError(f"need a (rows, columns) array, got shape {heights.shape}")
    if not np.isfinite(heights).all():
        raise ValueError("heights must be finite")
    rows, columns = heights.shape
    head = EXR_MAGIC + EXR_VERSION + _header(columns, rows)
    # Step 2: one compressed block per scanline, each led by its line number and size.
    floats = np.ascontiguousarray(heights, dtype="<f4")
    blocks = []
    for line in range(rows):
        packed = compress_line(floats[line].tobytes())
        blocks.append(struct.pack("<ii", line, len(packed)) + packed)
    # Step 3: the offset table sits between the header and the blocks.
    first = len(head) + rows * OFFSET_SIZE
    offsets = np.cumsum([first, *[len(block) for block in blocks[:-1]]]).astype("<u8")
    return head + offsets.tobytes() + b"".join(blocks)
