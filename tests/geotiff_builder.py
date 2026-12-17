"""Test-only writer of small tiled GeoTIFFs, laid out like a COG (directory first)."""

from __future__ import annotations

import struct
import zlib
from dataclasses import dataclass

import numpy as np

FORMATS = {"u1": (1, 8), "<u2": (1, 16), "<i2": (2, 16), "<f4": (3, 32)}


@dataclass
class Spec:
    """What to write. `origin` is the tie point (top-left corner, or centre if point)."""

    values: np.ndarray
    tile: tuple[int, int] = (4, 4)
    compression: int = 8
    predictor: int = 1
    origin: tuple[float, float] = (-118.0, 35.0)
    scale: tuple[float, float] = (0.25, 0.25)
    point: bool = False
    nodata: str | None = None
    epsg: int = 4326
    model: int = 2
    empty_tiles: tuple[int, ...] = ()


def encode_tile(tile: np.ndarray, spec: Spec) -> bytes:
    """One tile's stored bytes, predictor applied then compressed."""
    if spec.predictor == 3:
        height, width = tile.shape
        size = tile.dtype.itemsize
        big = tile.astype(tile.dtype.newbyteorder(">")).view(np.uint8).reshape(height, width, size)
        rows = big.transpose(0, 2, 1).reshape(height, width * size)
        raw = np.diff(rows, axis=1, prepend=np.zeros((height, 1), np.uint8)).astype(np.uint8)
        data = raw.tobytes()
    elif spec.predictor == 2:
        data = (
            np.diff(tile, axis=1, prepend=np.zeros((tile.shape[0], 1), tile.dtype))
            .astype(tile.dtype)
            .tobytes()
        )
    else:
        data = tile.tobytes()
    return zlib.compress(data) if spec.compression == 8 else data


def tiles_of(spec: Spec) -> list[bytes]:
    """Every tile's bytes, row by row of tiles, padded at the image's edge."""
    th, tw = spec.tile
    height, width = spec.values.shape
    out = []
    for top in range(0, height, th):
        for left in range(0, width, tw):
            tile = np.zeros((th, tw), spec.values.dtype)
            part = spec.values[top : top + th, left : left + tw]
            tile[: part.shape[0], : part.shape[1]] = part
            out.append(encode_tile(tile, spec))
    return out


def geotiff(spec: Spec) -> bytes:
    """The whole file."""
    height, width = spec.values.shape
    sample_format, bits = FORMATS[spec.values.dtype.str.replace("|", "")]
    tiles = tiles_of(spec)
    geokeys = [1, 1, 0, 3, 1024, 0, 1, spec.model, 1025, 0, 1, 2 if spec.point else 1]
    geokeys += [2048, 0, 1, spec.epsg]
    entries = [
        (256, 3, [width]),
        (257, 3, [height]),
        (258, 3, [bits]),
        (259, 3, [spec.compression]),
        (277, 3, [1]),
        (284, 3, [1]),
        (317, 3, [spec.predictor]),
        (322, 3, [spec.tile[1]]),
        (323, 3, [spec.tile[0]]),
        (324, 4, [0] * len(tiles)),
        (325, 4, [0 if i in spec.empty_tiles else len(t) for i, t in enumerate(tiles)]),
        (339, 3, [sample_format]),
        (33550, 12, [spec.scale[0], spec.scale[1], 0.0]),
        (33922, 12, [0.0, 0.0, 0.0, spec.origin[0], spec.origin[1], 0.0]),
        (34735, 3, geokeys),
    ]
    if spec.nodata is not None:
        entries.append((42113, 2, list(spec.nodata.encode() + b"\0")))
    return assemble(entries, tiles)


def assemble(entries, tiles) -> bytes:
    """Header, one IFD, out-of-line field data, then the tiles."""
    codes = {2: "B", 3: "H", 4: "I", 12: "d"}
    ifd_size = 2 + 12 * len(entries) + 4
    data_at = 8 + ifd_size
    extra = b""
    # Field data first so tile offsets are known; offsets table is patched after.
    blobs = []
    for tag, kind, values in entries:
        blob = struct.pack(f"<{len(values)}{codes[kind]}", *values)
        blobs.append((tag, kind, len(values), blob))
    sizes = sum(len(b) for *_, b in blobs if len(b) > 4)
    tile_at = data_at + sizes
    offsets, at = [], tile_at
    for tile in tiles:
        offsets.append(at)
        at += len(tile)
    ifd = struct.pack("<H", len(entries))
    for tag, kind, count, stored in blobs:
        blob = struct.pack(f"<{count}I", *offsets) if tag == 324 else stored
        if len(blob) <= 4:
            ifd += struct.pack("<HHI", tag, kind, count) + blob.ljust(4, b"\0")
        else:
            ifd += struct.pack("<HHII", tag, kind, count, data_at + len(extra))
            extra += blob
    ifd += struct.pack("<I", 0)
    return b"II" + struct.pack("<HI", 42, 8) + ifd + extra + b"".join(tiles)
