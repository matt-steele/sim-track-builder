"""The Game collection's textures as images, shared wherever the bytes are the same.

A kn5 texture is an image packed with its exact bytes. When the scene already holds a
packed image with those bytes (the scatter's trees and rocks, say), or an earlier kn5
in the same Game used them, that image serves the texture too: the `.blend` stores the
bytes once. Each image lists every texture it serves under `kn5_textures` (one texture
record each, `stb_plus.scene`); images Game made itself are marked `kn5_game`, so a
rerun removes those and only unlists the scene's (giving back their own fake-user flag).
"""

from __future__ import annotations

from collections import defaultdict
from collections.abc import Iterator

import bpy

from stb_plus.core import Texture
from stb_plus.scene import texture_record

TEXTURES_KEY = "kn5_textures"
"""ID property listing the texture records an image serves."""
OWNED_KEY = "kn5_game"
"""ID property marking an image Game made (removed on a rerun)."""
FAKE_USER_KEY = "kn5_fake_user"
"""ID property keeping a scene image's own fake-user flag, given back on a rerun."""


class ImageShare:
    """Finds a packed image by its bytes: the scene's, then those made for Game so far."""

    def __init__(self) -> None:
        """Indexes every packed image by its byte count (bytes are read only on a match)."""
        self._by_size: dict[int, list[bpy.types.Image]] = defaultdict(list)
        for image in bpy.data.images:
            if image.packed_file is not None:
                self._by_size[image.packed_file.size].append(image)

    def find(self, data: bytes) -> bpy.types.Image | None:
        """The first packed image holding exactly `data`, or None."""
        for image in self._by_size.get(len(data), []):
            if bytes(image.packed_file.data) == data:
                return image
        return None

    def add(self, image: bpy.types.Image) -> None:
        """Makes a newly packed image findable."""
        self._by_size[image.packed_file.size].append(image)


def texture_image(texture: Texture, model: str, index: int, share: ImageShare) -> bpy.types.Image:
    """The image serving texture `index` of kn5 `model`: a shared one, or a new packed one."""
    image = share.find(texture.data)
    if image is None:
        image = bpy.data.images.new(f"{model}: {texture.name}", 1, 1)
        image.pack(data=texture.data, data_len=len(texture.data))
        image[OWNED_KEY] = True
        image[TEXTURES_KEY] = []
        share.add(image)
    elif TEXTURES_KEY not in image:
        image[FAKE_USER_KEY] = image.use_fake_user
    records = [dict(record) for record in image.get(TEXTURES_KEY, [])]
    image[TEXTURES_KEY] = [*records, texture_record(texture, model, index)]
    # why: a texture no material draws with has no user, and Blender saves no orphans.
    image.use_fake_user = True
    return image


def served(model: str) -> Iterator[tuple[int, dict[str, object], bpy.types.Image]]:
    """(index, texture record, image) for every texture of kn5 `model`, in no set order."""
    for image in bpy.data.images:
        for record in image.get(TEXTURES_KEY, []):
            if record["model"] == model:
                yield int(record["index"]), record.to_dict(), image


def clear_images() -> None:
    """Removes the images Game made and unlists Game's textures from the scene's images."""
    for image in [image for image in bpy.data.images if TEXTURES_KEY in image]:
        if image.get(OWNED_KEY):
            bpy.data.images.remove(image)
        else:
            image.use_fake_user = bool(image.get(FAKE_USER_KEY, image.use_fake_user))
            for key in (TEXTURES_KEY, FAKE_USER_KEY):
                if key in image:
                    del image[key]
