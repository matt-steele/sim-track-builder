"""Finishing a layer bake: cavity shade, the build's normal convention and PNG bytes.

Blender hands its bakes back bottom row first, in its own (OpenGL) normal convention.
The pack wants pictures top row first and normal maps whose green leans towards the
image's bottom, as the build's other maps and the scans' DirectX maps do. The baked
occlusion darkens the colour only where pieces cover each other or the ground: a
direction-free cavity shade, so AC's sun still lights the ground live.
"""

from __future__ import annotations

import struct
import zlib

import numpy as np

OPAQUE = 255
"""Largest 8-bit sample."""
SIGNATURE = b"\x89PNG\r\n\x1a\n"
"""The eight bytes every PNG file starts with."""
RGB_8BIT = (8, 2, 0, 0, 0)
"""PNG header fields: 8 bits, RGB, deflate, adaptive filters, no interlace."""


def with_cavity(colour: np.ndarray, occlusion: np.ndarray, strength: float) -> np.ndarray:
    """uint8 RGB `colour` darkened by `strength` of the cover in `occlusion` (1 = open)."""
    shade = 1.0 - strength * (1.0 - np.clip(occlusion, 0.0, 1.0))
    out = np.rint(colour.astype(np.float64) * shade[:, :, None])
    return np.asarray(np.clip(out, 0, OPAQUE), dtype=np.uint8)


def dx_normal(blender_rows: np.ndarray) -> np.ndarray:
    """A Blender tangent-space bake (bottom row first) top row first, green leaning down.

    Blender's green leans towards +v, up the image; turning the rows over keeps the
    picture the same way up as the colour bake, and the green is turned round so it
    leans towards the image's bottom, the build's convention.
    """
    out = np.ascontiguousarray(blender_rows[::-1, :, :3]).copy()
    out[:, :, 1] = OPAQUE - out[:, :, 1]
    return out


def encode_png(rgb: np.ndarray) -> bytes:
    """PNG bytes of uint8 RGB `rgb` (rows, cols, 3), top row first."""
    rows, cols = rgb.shape[:2]
    # why: filter type 0 on every row keeps the writer trivial; deflate does the rest.
    raw = np.concatenate([np.zeros((rows, 1), np.uint8), rgb.reshape(rows, cols * 3)], 1)
    body = zlib.compress(raw.tobytes(), 6)

    def chunk(kind: bytes, data: bytes) -> bytes:
        """One PNG chunk: length, type, data and CRC."""
        return (
            struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
        )

    header = struct.pack(">IIBBBBB", cols, rows, *RGB_8BIT)
    return SIGNATURE + chunk(b"IHDR", header) + chunk(b"IDAT", body) + chunk(b"IEND", b"")
