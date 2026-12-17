"""Uncompressed DDS levels: the editor's 32-bit RGBA and 24-bit RGB textures (T-75).

The editor writes its kerb, wall and paint textures uncompressed: `DDPF_RGB` with
`DDPF_ALPHAPIXELS`, 32 bits per texel and byte-wide masks (B8G8R8A8 on Cholla r2).
This module reads such a level into RGBA by its masks, so previews and checks see
the editor's real colours instead of failing on them. Only masks that cover whole
bytes are accepted, which covers every 8-bit-per-channel layout.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.core.binary import FormatError

PIXEL_RGB = 0x40
"""DDPF_RGB: the texels are uncompressed and read by their bit masks."""
PIXEL_ALPHA = 0x1
"""DDPF_ALPHAPIXELS: the alpha mask is valid."""
RAW_BITS = (24, 32)
"""Texel sizes in bits accepted for uncompressed levels."""
BITS_PER_BYTE = 8
"""Bits in a byte, for the texel size and mask shifts."""
BYTE_MASK = 0xFF
"""One channel's mask once shifted down."""
OPAQUE = 255
"""Alpha given to texels of a layout without an alpha mask."""


@dataclass(frozen=True)
class RawLayout:
    """How an uncompressed texel is laid out: bytes per texel and each channel's byte.

    `channels` holds the byte index of red, green, blue and alpha within a texel,
    -1 for alpha when the layout has none.
    """

    texel_bytes: int
    channels: tuple[int, int, int, int]


def raw_layout(pf_flags: int, bits: int, masks: tuple[int, int, int, int]) -> RawLayout:
    """The layout of an uncompressed pixel format from its header fields.

    Args:
        pf_flags: the pixel format's flags (must include `PIXEL_RGB`).
        bits: bits per texel (24 or 32).
        masks: red, green, blue and alpha bit masks.

    Raises:
        FormatError: when the texel size is not 24 or 32 bits or a mask is not one
            whole byte inside the texel.

    """
    # Step 1: a texel size this reader handles.
    if bits not in RAW_BITS:
        raise FormatError(f"uncompressed DDS with {bits} bits per texel is not supported")
    texel_bytes = bits // BITS_PER_BYTE
    # Step 2: each channel's byte; alpha only when the flags say its mask is valid.
    used = masks if pf_flags & PIXEL_ALPHA else (*masks[:3], 0)
    channels = tuple(_mask_byte(mask, texel_bytes) for mask in used)
    if -1 in channels[:3]:
        raise FormatError("uncompressed DDS without a red, green or blue mask")
    return RawLayout(texel_bytes, (channels[0], channels[1], channels[2], channels[3]))


def _mask_byte(mask: int, texel_bytes: int) -> int:
    """The byte index `mask` covers (-1 for an empty mask); FormatError if not a whole byte."""
    if mask == 0:
        return -1
    for index in range(texel_bytes):
        if mask == BYTE_MASK << (BITS_PER_BYTE * index):
            return index
    raise FormatError(f"uncompressed DDS mask {mask:#x} is not one whole byte")


def raw_level_bytes(width: int, height: int, layout: RawLayout) -> int:
    """Bytes one uncompressed level takes: every texel, no padding."""
    return width * height * layout.texel_bytes


def decode_raw(data: bytes, offset: int, size: tuple[int, int], layout: RawLayout) -> np.ndarray:
    """One uncompressed level as RGBA uint8 (height, width, 4).

    `size` is (width, height); the level starts at `offset` in `data`, which the
    caller has checked is long enough.
    """
    # Step 1: the level's texels as (height, width, bytes per texel).
    width, height = size
    count = raw_level_bytes(width, height, layout)
    texels = np.frombuffer(data, np.uint8, count, offset).reshape(height, width, -1)
    # Step 2: each channel from its byte; alpha opaque when the layout has none.
    rgba = np.full((height, width, 4), OPAQUE, dtype=np.uint8)
    for channel, index in enumerate(layout.channels):
        if index >= 0:
            rgba[:, :, channel] = texels[:, :, index]
    return rgba
