"""The header of a cloud-optimised GeoTIFF: its first image's layout and map position.

Only what the open elevation and land-cover tiles use is accepted: classic TIFF
(not BigTIFF), one tiled single-band image, uncompressed or deflate, horizontal or
floating-point prediction, on latitude and longitude (WGS84). Everything else is
refused by name. Layout follows TIFF 6.0 and the GeoTIFF 1.1 standard (OGC 19-008).
Every count and offset is checked before it is used, since the file is untrusted.
"""

from __future__ import annotations

import struct
from collections.abc import Callable
from dataclasses import dataclass

import numpy as np

from stb_plus.core import FormatError

CLASSIC_MAGIC = 42
"""Version word of a classic TIFF; BigTIFF's 43 is refused."""
ENTRY_BYTES = 12
"""Size of one IFD entry."""
TYPE_SIZES = {1: 1, 2: 1, 3: 2, 4: 4, 7: 1, 11: 4, 12: 8, 16: 8}
"""Bytes per value of each TIFF field type used here."""
TYPE_CODES = {1: "B", 2: "B", 3: "H", 4: "I", 7: "B", 11: "f", 12: "d", 16: "Q"}
"""struct codes of each TIFF field type used here."""
MAX_ENTRIES = 512
"""Most entries accepted in one IFD."""
MAX_FIELD_BYTES = 1 << 20
"""Largest single field read (offset tables, GeoKeys), bytes."""
MAX_SIDE_PX = 1 << 18
"""Largest image side accepted, pixels (a 1 degree tile at 10 m is 36,000)."""
MAX_TILE_SIDE_PX = 4096
"""Largest tile side accepted, pixels."""
COMPRESSIONS = {1: "none", 8: "deflate", 32946: "deflate"}
"""Compression codes accepted."""
PREDICTORS = (1, 2, 3)
"""None, horizontal differencing, floating-point."""
SAMPLE_TYPES = {(1, 8): "u1", (1, 16): "<u2", (2, 16): "<i2", (3, 32): "<f4"}
"""numpy type of each (SampleFormat, BitsPerSample) pair accepted (little-endian file)."""
KEY_MODEL_TYPE, KEY_RASTER_TYPE, KEY_GEOGRAPHIC = 1024, 1025, 2048
"""GeoKeys read: model type, raster type, geographic coordinate system."""
MODEL_GEOGRAPHIC, RASTER_POINT = 2, 2
"""Model type: latitude and longitude. Raster type: each value sits at its pixel's corner."""
WGS84_CODES = (4326, 4269, 4258)
"""Geographic systems on a WGS84-like datum (WGS84, NAD83, ETRS89): a metre apart at most."""
TAGS = {
    "width": 256,
    "height": 257,
    "bits": 258,
    "compression": 259,
    "samples": 277,
    "planar": 284,
    "predictor": 317,
    "tile_width": 322,
    "tile_height": 323,
    "offsets": 324,
    "byte_counts": 325,
    "sample_format": 339,
    "scale": 33550,
    "tiepoint": 33922,
    "geokeys": 34735,
    "nodata": 42113,
}
"""The TIFF and GeoTIFF tags read."""

ReadAt = Callable[[int, int], bytes]
"""Reads `length` bytes at an offset of the file."""
Layout = tuple[int, int, int, int, np.dtype, str, int, tuple[int, ...], tuple[int, ...]]
"""Width, height, tile width and height, dtype, compression, predictor, offsets, byte counts."""


@dataclass(frozen=True)
class TiffInfo:
    """The first image of a GeoTIFF: pixel layout, tiles and map position.

    Attributes:
        width, height: image size, pixels.
        tile_width, tile_height: tile size, pixels.
        dtype: numpy type of one sample.
        compression: "none" or "deflate".
        predictor: 1 none, 2 horizontal, 3 floating-point.
        offsets, byte_counts: where each tile's bytes are, row by row of tiles.
        origin: longitude and latitude of pixel (0, 0)'s centre, degrees.
        scale: degrees per pixel east and south.
        nodata: the value meaning "no data", if the file names one.

    """

    width: int
    height: int
    tile_width: int
    tile_height: int
    dtype: np.dtype
    compression: str
    predictor: int
    offsets: tuple[int, ...]
    byte_counts: tuple[int, ...]
    origin: tuple[float, float]
    scale: tuple[float, float]
    nodata: float | None

    @property
    def tiles_across(self) -> int:
        """Tiles in one row of tiles."""
        return -(-self.width // self.tile_width)


def read_info(read_at: ReadAt) -> TiffInfo:
    """The first image's TiffInfo, reading the file through `read_at`.

    Raises FormatError for anything that is not a GeoTIFF this reader accepts.
    """
    # Step 1: the header, then every entry of the first IFD.
    header = read_at(0, 8)
    if len(header) < 8 or header[:2] != b"II":
        raise FormatError("not a little-endian TIFF")
    magic, first_ifd = struct.unpack("<HI", header[2:8])
    if magic != CLASSIC_MAGIC:
        raise FormatError(f"TIFF version {magic} is not classic TIFF")
    fields = _fields(read_at, first_ifd)
    # Step 2: pixel layout and tiles, each checked.
    tiles = _tile_layout(fields)
    # Step 3: where the image sits on the map.
    origin, scale = _georef(fields)
    nodata_text = bytes(int(v) for v in fields.get(TAGS["nodata"], ())).rstrip(b"\0").strip()
    nodata = float(nodata_text) if nodata_text else None
    return TiffInfo(*tiles, origin=origin, scale=scale, nodata=nodata)


def _fields(read_at: ReadAt, offset: int) -> dict[int, tuple[float | int, ...]]:
    """Every entry of the IFD at `offset` that this reader knows, as value tuples."""
    count_bytes = read_at(offset, 2)
    if len(count_bytes) < 2:
        raise FormatError("TIFF directory is past the end of the file")
    count = struct.unpack("<H", count_bytes)[0]
    if count > MAX_ENTRIES:
        raise FormatError(f"TIFF directory has {count} entries")
    table = read_at(offset + 2, count * ENTRY_BYTES)
    if len(table) < count * ENTRY_BYTES:
        raise FormatError("TIFF directory is cut short")
    wanted, fields = set(TAGS.values()), {}
    for index in range(count):
        entry = table[index * ENTRY_BYTES : (index + 1) * ENTRY_BYTES]
        tag, kind, n = struct.unpack("<HHI", entry[:8])
        if tag in wanted:
            fields[tag] = _values(read_at, kind, n, entry[8:])
    return fields


def _values(read_at: ReadAt, kind: int, count: int, inline: bytes) -> tuple[float | int, ...]:
    """The `count` values of field type `kind`, stored inline or at the offset given."""
    if kind not in TYPE_SIZES:
        raise FormatError(f"TIFF field type {kind} is not supported")
    size = TYPE_SIZES[kind] * count
    if size > MAX_FIELD_BYTES:
        raise FormatError(f"TIFF field of {size} bytes is too large")
    data = inline[:size] if size <= len(inline) else read_at(struct.unpack("<I", inline)[0], size)
    if len(data) < size:
        raise FormatError("TIFF field is past the end of the file")
    return struct.unpack(f"<{count}{TYPE_CODES[kind]}", data)


def _one(fields: dict[int, tuple[float | int, ...]], name: str, default: int | None = None) -> int:
    """The single integer value of tag `name`, or `default`; FormatError when absent."""
    values = fields.get(TAGS[name])
    if not values:
        if default is None:
            raise FormatError(f"TIFF has no {name}")
        return default
    return int(values[0])


def _tile_layout(fields: dict[int, tuple[float | int, ...]]) -> Layout:
    """Size, tiles, sample type, compression, predictor, offsets and byte counts, checked."""
    width, height = _one(fields, "width"), _one(fields, "height")
    tile_w, tile_h = _one(fields, "tile_width"), _one(fields, "tile_height")
    if not (0 < width <= MAX_SIDE_PX and 0 < height <= MAX_SIDE_PX):
        raise FormatError(f"TIFF image of {width} x {height} pixels is out of range")
    if not (0 < tile_w <= MAX_TILE_SIDE_PX and 0 < tile_h <= MAX_TILE_SIDE_PX):
        raise FormatError(f"TIFF tile of {tile_w} x {tile_h} pixels is out of range")
    if _one(fields, "samples", 1) != 1 or _one(fields, "planar", 1) != 1:
        raise FormatError("TIFF must hold a single band")
    kind = (_one(fields, "sample_format", 1), _one(fields, "bits"))
    compression, predictor = _one(fields, "compression", 1), _one(fields, "predictor", 1)
    if kind not in SAMPLE_TYPES or compression not in COMPRESSIONS or predictor not in PREDICTORS:
        raise FormatError(f"TIFF samples {kind}, compression {compression}, predictor {predictor}")
    offsets = tuple(int(v) for v in fields.get(TAGS["offsets"], ()))
    counts = tuple(int(v) for v in fields.get(TAGS["byte_counts"], ()))
    tiles = -(-width // tile_w) * -(-height // tile_h)
    if len(offsets) != tiles or len(counts) != tiles:
        raise FormatError(f"TIFF lists {len(offsets)} tiles, expected {tiles}")
    dtype = np.dtype(SAMPLE_TYPES[kind])
    return (
        width,
        height,
        tile_w,
        tile_h,
        dtype,
        COMPRESSIONS[compression],
        predictor,
        offsets,
        counts,
    )


def _georef(
    fields: dict[int, tuple[float | int, ...]],
) -> tuple[tuple[float, float], tuple[float, float]]:
    """Longitude and latitude of pixel (0, 0)'s centre, and degrees per pixel east and south."""
    # Step 1: the projection must be latitude and longitude on a WGS84-like datum.
    keys = [int(v) for v in fields.get(TAGS["geokeys"], ())]
    entries = {keys[i]: keys[i + 3] for i in range(4, len(keys) - 3, 4) if keys[i + 1] == 0}
    if entries.get(KEY_MODEL_TYPE) != MODEL_GEOGRAPHIC or (
        entries.get(KEY_GEOGRAPHIC) not in WGS84_CODES
    ):
        raise FormatError("GeoTIFF is not in latitude and longitude on WGS84")
    # Step 2: scale and tie point; a corner-registered value sits on its pixel's corner.
    scale, tie = fields.get(TAGS["scale"], ()), fields.get(TAGS["tiepoint"], ())
    if len(scale) < 2 or len(tie) < 6 or not (float(scale[0]) > 0 and float(scale[1]) > 0):
        raise FormatError("GeoTIFF has no usable pixel scale and tie point")
    sx, sy = float(scale[0]), float(scale[1])
    half = 0.0 if entries.get(KEY_RASTER_TYPE) == RASTER_POINT else 0.5
    lon0 = float(tie[3]) + (half - float(tie[0])) * sx
    lat0 = float(tie[4]) - (half - float(tie[1])) * sy
    return (lon0, lat0), (sx, sy)
