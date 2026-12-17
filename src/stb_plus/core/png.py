"""A small PNG reader (no Blender, no Pillow) for turning texture sources into DDS.

Poly Haven and ambientCG ship their CC0 textures as PNG. This reader takes the
common case only: 8- or 16-bit grey, RGB or RGBA, not interlaced. It returns uint8
pixels (16-bit samples are rounded to 8), which is what the DDS encoder wants.
Layout and filters follow the PNG specification (W3C, third edition).
"""

from __future__ import annotations

import struct
import zlib

import numpy as np

from stb_plus.core.binary import FormatError

SIGNATURE = b"\x89PNG\r\n\x1a\n"
"""The eight bytes every PNG file starts with."""
CHANNELS = {0: 1, 2: 3, 6: 4}
"""Channels of each supported colour type: grey, RGB, RGBA."""
BIT_DEPTHS = (8, 16)
"""Supported bits per sample."""
FILTER_NONE, FILTER_SUB, FILTER_UP, FILTER_AVERAGE, FILTER_PAETH = range(5)
"""The five row filter types."""
MAX_SIDE = 16384
"""Largest side accepted, so a crafted header cannot ask for gigabytes."""
MAX_IMAGE_BYTES = 1 << 28
"""Largest filtered image (rows plus filter bytes) accepted: 256 MiB, a 4K 16-bit RGBA."""
CHUNK_HEAD = struct.Struct(">I4s")
"""Each chunk's length and type."""
IHDR = struct.Struct(">IIBBBBB")
"""Width, height, bit depth, colour type, compression, filter method, interlace."""


def read_png(data: bytes) -> np.ndarray:
    """Pixels (height, width, channels) as uint8 from PNG bytes.

    Raises FormatError for a file that is not a PNG, is damaged, or uses a feature
    this reader leaves out (palettes, grey with alpha, interlacing, other depths).
    """
    # Step 1: the header and the joined image data.
    if not data.startswith(SIGNATURE):
        raise FormatError("not a PNG file")
    width, height, depth, channels, compressed = _chunks(data)
    # Step 2: the size the header promises, then inflate no more than that (plus
    # one byte, to tell an oversized stream apart), so a crafted stream cannot
    # balloon in memory before it is checked.
    pixel_bytes = channels * depth // 8
    stride = width * pixel_bytes
    expected = height * (stride + 1)
    if expected > MAX_IMAGE_BYTES:
        raise FormatError(f"PNG image data would be {expected} bytes, over {MAX_IMAGE_BYTES}")
    raw = inflate(compressed, expected + 1)
    if len(raw) != expected:
        raise FormatError(f"PNG image data is {len(raw)} bytes, expected {expected}")
    rows = unfilter(raw, height, stride, pixel_bytes)
    # Step 3: samples to uint8 (16-bit samples are big-endian).
    if depth == 16:
        wide = rows.reshape(height, -1).view(">u2").astype(np.uint32)
        rows = ((wide * 255 + 32767) // 65535).astype(np.uint8)
    return rows.reshape(height, width, channels)


def inflate(compressed: bytes, limit: int) -> bytes:
    """At most `limit` bytes of the zlib stream `compressed`. Raises FormatError if damaged."""
    try:
        return zlib.decompressobj().decompress(compressed, limit)
    except zlib.error as error:
        raise FormatError(f"PNG image data is damaged: {error}") from error


def _chunks(data: bytes) -> tuple[int, int, int, int, bytes]:
    """(width, height, bit depth, channels, joined IDAT bytes), with the header checked."""
    offset, header, parts = len(SIGNATURE), None, []
    while offset + CHUNK_HEAD.size <= len(data):
        length, kind = CHUNK_HEAD.unpack_from(data, offset)
        body = data[offset + CHUNK_HEAD.size : offset + CHUNK_HEAD.size + length]
        if len(body) != length:
            raise FormatError(f"PNG chunk {kind!r} runs past the end of the file")
        if kind == b"IHDR":
            header = _header(body)
        elif kind == b"IDAT":
            parts.append(body)
        elif kind == b"IEND":
            break
        offset += CHUNK_HEAD.size + length + 4  # why: skip the CRC; zlib checks the data
    if header is None or not parts:
        raise FormatError("PNG has no header or no image data")
    return (*header, b"".join(parts))


def _header(body: bytes) -> tuple[int, int, int, int]:
    """(width, height, bit depth, channels) from an IHDR chunk, refusing what isn't read."""
    if len(body) != IHDR.size:
        raise FormatError("PNG header has the wrong size")
    width, height, depth, colour, _, _, interlace = IHDR.unpack(body)
    if colour not in CHANNELS or depth not in BIT_DEPTHS or interlace:
        raise FormatError(f"unsupported PNG: colour {colour}, depth {depth}, interlace {interlace}")
    if not (0 < width <= MAX_SIDE and 0 < height <= MAX_SIDE):
        raise FormatError(f"PNG size {width} x {height} out of range")
    return width, height, depth, CHANNELS[colour]


def unfilter(raw: bytes, height: int, stride: int, pixel_bytes: int) -> np.ndarray:
    """Rows (height, stride) as uint8 with every row's filter undone, top row first."""
    out = np.zeros((height, stride), dtype=np.uint8)
    above = np.zeros(stride, dtype=np.uint8)
    for y in range(height):
        start = y * (stride + 1)
        kind = raw[start]
        line = np.frombuffer(raw, np.uint8, stride, start + 1)
        out[y] = unfilter_row(kind, line, above, pixel_bytes)
        above = out[y]
    return out


def unfilter_row(kind: int, line: np.ndarray, above: np.ndarray, pixel_bytes: int) -> np.ndarray:
    """One row with filter `kind` undone, given the decoded row `above` it."""
    if kind == FILTER_NONE:
        return line
    if kind == FILTER_UP:
        return np.asarray(line + above, dtype=np.uint8)
    if kind == FILTER_SUB:
        # why: Sub adds the byte one pixel left, a running sum per byte lane (mod 256).
        lanes = line.reshape(-1, pixel_bytes).astype(np.uint32)
        return np.asarray(np.cumsum(lanes, axis=0) % 256, dtype=np.uint8).reshape(-1)
    if kind not in (FILTER_AVERAGE, FILTER_PAETH):
        raise FormatError(f"unknown PNG filter {kind}")
    return _sequential_row(kind, line, above, pixel_bytes)


def _sequential_row(kind: int, line: np.ndarray, above: np.ndarray, pixel_bytes: int) -> np.ndarray:
    """Average or Paeth rows, which depend on the byte just decoded to their left."""
    out, up, src = bytearray(len(line)), above.tobytes(), line.tobytes()
    for i, value in enumerate(src):
        left = out[i - pixel_bytes] if i >= pixel_bytes else 0
        if kind == FILTER_AVERAGE:
            out[i] = (value + (left + up[i]) // 2) & 0xFF
            continue
        corner = up[i - pixel_bytes] if i >= pixel_bytes else 0
        out[i] = (value + paeth(left, up[i], corner)) & 0xFF
    return np.frombuffer(bytes(out), dtype=np.uint8)


def paeth(left: int, up: int, corner: int) -> int:
    """The Paeth predictor: whichever neighbour is closest to left + up - corner."""
    estimate = left + up - corner
    to_left, to_up, to_corner = abs(estimate - left), abs(estimate - up), abs(estimate - corner)
    if to_left <= to_up and to_left <= to_corner:
        return left
    return up if to_up <= to_corner else corner
