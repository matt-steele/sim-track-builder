"""DDS textures: the header, the mip chain and a BC1, BC3 and RGBA decoder, no Blender.

AC1 reads textures as DDS files embedded in the kn5. The editor's own exports use
BC1 (`DXT1`) for opaque textures and BC3 (`DXT5`) where the alpha channel matters,
each with a full mip chain down to 1 x 1. This module holds the layout both the
encoder (`stb_plus.core.dds_encode`) and the decoder share, following Microsoft's
"DDS_HEADER" reference. The decoder exists so tests and output checks can read
back what was written; it refuses anything but BC1 and BC3.
"""

from __future__ import annotations

import struct
from dataclasses import dataclass

import numpy as np

from stb_plus.core.binary import FormatError
from stb_plus.core.dds_raw import PIXEL_RGB, RawLayout, decode_raw, raw_layout, raw_level_bytes

MAGIC = b"DDS "
"""The first four bytes of every DDS file."""
HEADER_SIZE = 124
"""Size of the DDS_HEADER after the magic (its `dwSize`)."""
PIXEL_FORMAT_SIZE = 32
"""Size of the DDS_PIXELFORMAT inside the header (its `dwSize`)."""
HEADER = struct.Struct("<4s7I44x2I4s5I4I4x")
"""Magic, size, flags, height, width, linear size, depth, mip count, (reserved), pixel
format size, flags, fourCC, bits per texel, red, green, blue and alpha masks, caps,
caps2, caps3, caps4, (reserved)."""
FLAGS = 0x1 | 0x2 | 0x4 | 0x1000 | 0x20000 | 0x80000
"""CAPS, HEIGHT, WIDTH, PIXELFORMAT, MIPMAPCOUNT and LINEARSIZE: the fields set here."""
PIXEL_FOURCC = 0x4
"""DDPF_FOURCC: the pixel format is named by its fourCC."""
CAPS = 0x8 | 0x1000 | 0x400000
"""DDSCAPS_COMPLEX, DDSCAPS_TEXTURE and DDSCAPS_MIPMAP."""
BLOCK = 4
"""Texels along each side of a compression block."""
BLOCK_BYTES = {b"DXT1": 8, b"DXT5": 16}
"""Bytes per 4 x 4 block of each supported format (BC1, BC3)."""
FOURCC = {"BC1": b"DXT1", "BC3": b"DXT5"}
"""The fourCC written for each format name."""
MAX_SIDE = 16384
"""Largest side accepted (the Direct3D 11 limit), so a crafted header cannot ask for more."""


@dataclass(frozen=True)
class DdsInfo:
    """What a DDS header says: size in texels, mip levels and the fourCC.

    `raw` is the texel layout of an uncompressed texture (its `fourcc` is then empty),
    None for BC1 and BC3.
    """

    width: int
    height: int
    mips: int
    fourcc: bytes
    raw: RawLayout | None = None

    def level_size(self, width: int, height: int) -> int:
        """Bytes one level of `width` x `height` takes in this format."""
        if self.raw is not None:
            return raw_level_bytes(width, height, self.raw)
        return level_bytes(width, height, self.fourcc)


def mip_sizes(width: int, height: int) -> list[tuple[int, int]]:
    """(width, height) of every level from the top down to 1 x 1, halving each side."""
    sizes = [(width, height)]
    while sizes[-1] != (1, 1):
        w, h = sizes[-1]
        sizes.append((max(1, w // 2), max(1, h // 2)))
    return sizes


def level_bytes(width: int, height: int, fourcc: bytes) -> int:
    """Bytes one level takes: whole blocks, so a 2 x 2 or 1 x 1 level is one block."""
    blocks = -(-width // BLOCK) * -(-height // BLOCK)
    return blocks * BLOCK_BYTES[fourcc]


def header(width: int, height: int, mips: int, fourcc: bytes) -> bytes:
    """The magic plus a DDS_HEADER for a compressed texture with `mips` levels."""
    linear = level_bytes(width, height, fourcc)
    return HEADER.pack(
        MAGIC, HEADER_SIZE, FLAGS, height, width, linear, 0, mips,
        PIXEL_FORMAT_SIZE, PIXEL_FOURCC, fourcc, 0, 0, 0, 0, 0, CAPS, 0, 0, 0,
    )  # fmt: skip


def read_info(data: bytes) -> DdsInfo:
    """Reads and checks a DDS header.

    Raises FormatError for anything but BC1, BC3 and uncompressed 8-bit channels.
    """
    # Step 1: enough bytes, the magic and the two fixed sizes.
    if len(data) < HEADER.size:
        raise FormatError(f"DDS needs {HEADER.size} header bytes, file has {len(data)}")
    fields = HEADER.unpack_from(data)
    magic, size, _, height, width, _, _, mips, pf_size, pf_flags, fourcc, bits = fields[:12]
    if magic != MAGIC or size != HEADER_SIZE or pf_size != PIXEL_FORMAT_SIZE:
        raise FormatError("not a DDS file")
    if not (0 < width <= MAX_SIDE and 0 < height <= MAX_SIDE):
        raise FormatError(f"DDS size {width} x {height} out of range")
    # Step 2: uncompressed texels by their masks (the editor's kerb, wall, paint).
    if not pf_flags & PIXEL_FOURCC and pf_flags & PIXEL_RGB:
        raw = raw_layout(pf_flags, bits, fields[12:16])
        return DdsInfo(width, height, max(1, mips), b"", raw)
    # Step 3: otherwise only the block formats this project writes.
    if not pf_flags & PIXEL_FOURCC or fourcc not in BLOCK_BYTES:
        raise FormatError(f"unsupported DDS pixel format {fourcc!r}")
    return DdsInfo(width, height, max(1, mips), fourcc)


def check_dds(data: bytes) -> DdsInfo:
    """The header of a DDS that `decode_dds` would read, without decoding its texels.

    Raises exactly what `decode_dds` raises (FormatError when `read_info` refuses the
    header or the levels run past the end of the file); checks use it to prove a texture
    loads without paying for decoding every level.
    """
    info = read_info(data)
    offset = HEADER.size
    for width, height in mip_sizes(info.width, info.height)[: info.mips]:
        offset += info.level_size(width, height)
        if offset > len(data):
            raise FormatError(f"DDS level {width} x {height} runs past the end of the file")
    return info


def decode_dds(data: bytes) -> list[np.ndarray]:
    """Every mip level as RGBA uint8 arrays (height, width, 4), top level first.

    Raises FormatError when `read_info` refuses the header or the levels run past the
    end of the file.
    """
    info = read_info(data)
    levels, offset = [], HEADER.size
    for width, height in mip_sizes(info.width, info.height)[: info.mips]:
        size = info.level_size(width, height)
        if offset + size > len(data):
            raise FormatError(f"DDS level {width} x {height} runs past the end of the file")
        if info.raw is not None:
            levels.append(decode_raw(data, offset, (width, height), info.raw))
            offset += size
            continue
        raw = np.frombuffer(data, np.uint8, size, offset).reshape(-1, BLOCK_BYTES[info.fourcc])
        if info.fourcc == FOURCC["BC3"]:
            texels = colour_blocks(raw[:, 8:], four_colour=True)
            texels[:, :, 3] = alpha_blocks(raw[:, :8])
        else:
            texels = colour_blocks(raw, four_colour=False)
        levels.append(untile(texels, width, height))
        offset += size
    return levels


def expand_565(colour: np.ndarray) -> np.ndarray:
    """RGB565 values (n,) as float RGB (n, 3) in 0..255, bits replicated as GPUs do."""
    c = colour.astype(np.uint32)
    r, g, b = (c >> 11) & 0x1F, (c >> 5) & 0x3F, c & 0x1F
    rgb = np.stack([(r << 3) | (r >> 2), (g << 2) | (g >> 4), (b << 3) | (b >> 2)], axis=1)
    return rgb.astype(np.float64)


def colour_palette(c0: np.ndarray, c1: np.ndarray, four_colour: bool) -> np.ndarray:
    """The four RGBA entries (n, 4, 4) of BC1 blocks with endpoints `c0`, `c1` (565).

    A BC1 block with c0 <= c1 is the three-colour mode with transparent black as its
    fourth entry; BC3's colour half is always four-colour (`four_colour`).
    """
    a, b = expand_565(c0), expand_565(c1)
    four = np.stack([a, b, (2 * a + b) / 3, (a + 2 * b) / 3], axis=1)
    three = np.stack([a, b, (a + b) / 2, np.zeros_like(a)], axis=1)
    use_four = (c0 > c1) | four_colour
    rgb = np.where(use_four[:, None, None], four, three)
    alpha = np.full((*rgb.shape[:2], 1), 255.0)
    alpha[:, 3, 0] = np.where(use_four, 255.0, 0.0)
    return np.concatenate([rgb, alpha], axis=2)


def colour_blocks(raw: np.ndarray, four_colour: bool) -> np.ndarray:
    """Texels (n, 16, 4) of BC1 colour blocks given as bytes (n, 8)."""
    c0 = raw[:, 0].astype(np.uint16) | (raw[:, 1].astype(np.uint16) << 8)
    c1 = raw[:, 2].astype(np.uint16) | (raw[:, 3].astype(np.uint16) << 8)
    bits = raw[:, 4:8].astype(np.uint32)
    word = bits[:, 0] | (bits[:, 1] << 8) | (bits[:, 2] << 16) | (bits[:, 3] << 24)
    indices = (word[:, None] >> (2 * np.arange(16, dtype=np.uint32))) & 0x3
    palette = colour_palette(c0, c1, four_colour)
    texels = np.take_along_axis(palette, indices[:, :, None].astype(np.intp), axis=1)
    return np.asarray(np.rint(texels), dtype=np.uint8)


def alpha_palette(a0: np.ndarray, a1: np.ndarray) -> np.ndarray:
    """The eight alpha entries (n, 8) of BC3 alpha blocks with endpoints `a0`, `a1`."""
    a, b = a0.astype(np.float64)[:, None], a1.astype(np.float64)[:, None]
    steps = np.arange(1, 7, dtype=np.float64)[None, :]
    eight = np.concatenate([a, b, ((7 - steps) * a + steps * b) / 7], axis=1)
    six_steps = steps[:, :4]
    six = np.concatenate(
        [a, b, ((5 - six_steps) * a + six_steps * b) / 5, np.zeros_like(a), np.full_like(a, 255)],
        axis=1,
    )
    return np.asarray(np.where(a > b, eight, six))


def alpha_blocks(raw: np.ndarray) -> np.ndarray:
    """Alpha (n, 16) as uint8 of BC3 alpha blocks given as bytes (n, 8)."""
    bits = np.zeros(len(raw), dtype=np.uint64)
    for byte in range(6):
        bits |= raw[:, 2 + byte].astype(np.uint64) << np.uint64(8 * byte)
    shifts = (3 * np.arange(16)).astype(np.uint64)
    indices = (bits[:, None] >> shifts) & np.uint64(0x7)
    palette = alpha_palette(raw[:, 0], raw[:, 1])
    alpha = np.take_along_axis(palette, indices.astype(np.intp), axis=1)
    return np.asarray(np.rint(alpha), dtype=np.uint8)


def untile(texels: np.ndarray, width: int, height: int) -> np.ndarray:
    """An image (height, width, 4) from blocks (n, 16, 4) in row-major block order."""
    rows, cols = -(-height // BLOCK), -(-width // BLOCK)
    grid = texels.reshape(rows, cols, BLOCK, BLOCK, 4).transpose(0, 2, 1, 3, 4)
    return np.ascontiguousarray(grid.reshape(rows * BLOCK, cols * BLOCK, 4)[:height, :width])
