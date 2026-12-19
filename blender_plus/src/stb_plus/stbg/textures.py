"""kn5 textures as the PNG files a handoff holds.

A kn5 packs DDS files; the handoff ships PNG (the spec's texture format until `.stex`,
STBG-2). Only the top mip level is kept: the runtime builds its own chain. A texture
with no transparency is written as RGB to keep the file small.
"""

from __future__ import annotations

import hashlib

import numpy as np

from stb_plus.core import FormatError, Texture, decode_dds
from stb_plus.stbg.constants import TEXTURE_DIR
from stb_plus.stbg.names import safe_name, unique
from stb_plus.visual import encode_png

OPAQUE = 255
"""Alpha value of a fully opaque pixel."""


def texture_png(texture: Texture) -> bytes:
    """The PNG of a texture's top mip level.

    Raises ValueError when the texture is not a DDS this tool decodes.
    """
    try:
        top = decode_dds(texture.data)[0]
    except FormatError as error:
        raise ValueError(f"texture {texture.name!r} cannot be decoded: {error}") from error
    pixels = np.asarray(top, dtype=np.uint8)
    if bool(np.all(pixels[..., 3] == OPAQUE)):
        pixels = pixels[..., :3]
    return encode_png(pixels)


class TextureFiles:
    """The `textures/` files of a handoff, one per distinct picture."""

    def __init__(self) -> None:
        """An empty set of files."""
        self.files: dict[str, bytes] = {}
        self._by_digest: dict[str, str] = {}

    def add(self, texture: Texture) -> str:
        """The handoff path of `texture`, encoding it the first time its bytes are seen.

        Two textures with the same bytes share one file; two with the same name but
        different bytes get different names.
        """
        digest = hashlib.sha256(texture.data).hexdigest()
        known = self._by_digest.get(digest)
        if known is not None:
            return known
        path = f"{TEXTURE_DIR}/{unique(safe_name(texture.name), self._stems())}.png"
        self.files[path] = texture_png(texture)
        self._by_digest[digest] = path
        return path

    def _stems(self) -> set[str]:
        """The file stems already taken."""
        return {path.removeprefix(f"{TEXTURE_DIR}/").removesuffix(".png") for path in self.files}
