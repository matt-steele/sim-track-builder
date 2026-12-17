"""Reading parts of a cloud-optimised GeoTIFF over the network, a few tiles at a time.

A COG keeps its directories at the front and its image in tiles, so the header is
one ranged read and each window costs only the tiles it crosses. Tiles are inflated
under a size limit and their predictor undone (TIFF 6.0 section 14; Adobe's
floating-point predictor, Technical Note 3).
"""

from __future__ import annotations

import zlib
from dataclasses import dataclass

import numpy as np

from stb_plus.core import FormatError
from stb_plus.ingest.fetch import Fetcher, FetchError
from stb_plus.ingest.tiff import TiffInfo, read_info

HEADER_BYTES = 64 * 1024
"""First read of every file; holds a COG's directories and offset tables."""
MAX_TILE_BYTES = 32 * 1024 * 1024
"""Largest compressed tile accepted."""
MAX_WINDOW_PX = 16 * 1024 * 1024
"""Most pixels in one window, so a crafted request cannot ask for gigabytes."""
PREDICTOR_HORIZONTAL, PREDICTOR_FLOAT = 2, 3
"""Predictor codes undone after inflating."""


@dataclass(frozen=True)
class Cog:
    """One remote GeoTIFF: where it is and what its header says.

    Attributes:
        fetcher: the network door used for every read.
        url: the file's address.
        info: its first image's layout and map position.

    """

    fetcher: Fetcher
    url: str
    info: TiffInfo

    def window(self, rows: tuple[int, int], cols: tuple[int, int]) -> np.ndarray:
        """Pixels of rows `rows[0]` to `rows[1]` (exclusive) and the same for `cols`.

        Fetches each tile the window crosses once. Raises FormatError for a window
        outside the image or over MAX_WINDOW_PX, and for damaged tiles.
        """
        # Step 1: check the window against the image.
        info = self.info
        (r0, r1), (c0, c1) = rows, cols
        if not (0 <= r0 < r1 <= info.height and 0 <= c0 < c1 <= info.width):
            raise FormatError(f"window {rows} x {cols} is outside the image")
        if (r1 - r0) * (c1 - c0) > MAX_WINDOW_PX:
            raise FormatError(f"window of {(r1 - r0) * (c1 - c0)} pixels is too large")
        # Step 2: copy the overlap of every tile crossed.
        out = np.empty((r1 - r0, c1 - c0), dtype=info.dtype)
        th, tw = info.tile_height, info.tile_width
        for tile_row in range(r0 // th, (r1 - 1) // th + 1):
            for tile_col in range(c0 // tw, (c1 - 1) // tw + 1):
                tile = self.tile(tile_row, tile_col)
                top, left = tile_row * th, tile_col * tw
                ys = slice(max(r0, top), min(r1, top + th))
                xs = slice(max(c0, left), min(c1, left + tw))
                out[ys.start - r0 : ys.stop - r0, xs.start - c0 : xs.stop - c0] = tile[
                    ys.start - top : ys.stop - top, xs.start - left : xs.stop - left
                ]
        return out

    def tile(self, tile_row: int, tile_col: int) -> np.ndarray:
        """The decoded tile at (`tile_row`, `tile_col`), shaped (tile_height, tile_width)."""
        info = self.info
        index = tile_row * info.tiles_across + tile_col
        offset, size = info.offsets[index], info.byte_counts[index]
        if size == 0:
            # why: GDAL leaves an all-empty tile out of the file; it reads as "no data".
            fill = 0 if info.nodata is None else info.nodata
            return np.full((info.tile_height, info.tile_width), fill, dtype=info.dtype)
        if size > MAX_TILE_BYTES:
            raise FormatError(f"tile of {size} bytes is too large")
        data = self.fetcher.read(self.url, offset, size)
        if data is None or len(data) != size:
            raise FetchError(f"{self.url}: tile {index} could not be read in full")
        return decode_tile(data, info)


def open_cog(fetcher: Fetcher, url: str) -> Cog | None:
    """The GeoTIFF at `url`, or None when there is no such file (an ocean tile, say).

    Raises FormatError when the file is not a GeoTIFF this reader accepts.
    """
    head = fetcher.read(url, 0, HEADER_BYTES)
    if head is None:
        return None

    def read_at(offset: int, length: int) -> bytes:
        """Bytes from the first read when they are in it, otherwise a new ranged read."""
        if offset + length <= len(head):
            return head[offset : offset + length]
        return (fetcher.read(url, offset, length) or b"") if length > 0 else b""

    return Cog(fetcher, url, read_info(read_at))


def decode_tile(data: bytes, info: TiffInfo) -> np.ndarray:
    """A tile's samples from its stored bytes: inflated, size-checked, predictor undone."""
    # Step 1: inflate, never past the size the tile must have.
    expected = info.tile_width * info.tile_height * info.dtype.itemsize
    raw = data
    if info.compression == "deflate":
        inflater = zlib.decompressobj()
        try:
            raw = inflater.decompress(data, expected + 1)
        except zlib.error as error:
            raise FormatError(f"tile data is damaged: {error}") from error
    if len(raw) != expected:
        raise FormatError(f"tile holds {len(raw)} bytes, expected {expected}")
    # Step 2: undo the predictor, row by row.
    shape = (info.tile_height, info.tile_width)
    if info.predictor == PREDICTOR_FLOAT:
        return undo_float_predictor(raw, shape, info.dtype)
    samples = np.frombuffer(raw, dtype=info.dtype).reshape(shape)
    if info.predictor == PREDICTOR_HORIZONTAL:
        # Each sample was stored as the difference from its left neighbour, wrapping.
        samples = np.cumsum(samples, axis=1, dtype=info.dtype)
    return samples


def undo_float_predictor(raw: bytes, shape: tuple[int, int], dtype: np.dtype) -> np.ndarray:
    """Samples from bytes stored with the floating-point predictor.

    Each row was split into byte planes (most significant first) and the planes
    differenced byte by byte across the whole row; undo both.
    """
    height, width = shape
    size = dtype.itemsize
    rows = np.frombuffer(raw, dtype=np.uint8).reshape(height, width * size)
    planes = np.cumsum(rows, axis=1, dtype=np.uint8).reshape(height, size, width)
    big_endian = np.ascontiguousarray(planes.transpose(0, 2, 1))
    return big_endian.view(dtype.newbyteorder(">")).reshape(shape).astype(dtype)
