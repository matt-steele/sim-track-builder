"""The road's wear layers as masks: twelve fields packed in three RGBA images (FR-35).

The road surface is a layered material. Each layer (rubber, dust, cracks, paint, ...)
is a mask over the road atlas, and a recipe (`compose.LayerRecipe`) says what a
layer does to the colour, the gloss and the relief. The masks are what the Blender
road material samples and what `compose.compose` reads, so the bake and the
export without Blender draw from the same bytes.

Images (uint8, first row v = 0; channels red, green, blue, alpha), by `MASK_IMAGES`:

- `wear`: rubber, marbles, tyre marks, dust;
- `repair`: open cracks, sealant, lane joints and seams, patches;
- `surface`: tone, paint grime, relief, paint left.

Fields in [0, 1] are stored as they are; tone (a colour multiplier near 1), grime and
relief (fractal noise in [-1, 1]) are stored over their `RANGES`.
"""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any

import numpy as np

MASK_IMAGES = {
    "wear": ("rubber", "marbles", "marks", "dust"),
    "repair": ("crack", "sealant", "joint", "patch"),
    "surface": ("tone", "grime", "relief", "painted"),
}
"""The mask images by name, and the field each channel holds (red, green, blue, alpha)."""
RANGES = {"tone": (0.6, 1.4), "grime": (-1.0, 1.0), "relief": (-1.0, 1.0)}
"""Fields stored over a range other than [0, 1]: the values bytes 0 and 255 stand for."""
NEUTRAL_FIELDS = {"tone": 1.0}
"""Field values of a road with no wear where they are not 0."""
CHANNELS = 4
"""Channels of every mask image."""
BYTE = 255.0
"""The largest byte value."""


@dataclass(frozen=True)
class RoadLayers:
    """The wear masks over the road atlas: uint8 (side, side, 4) images by `MASK_IMAGES` name.

    `texel_m` is the size of one texel on the road, metres (the relief's slopes need it).
    `source` says what drove the rubber (`racingLine`, `aiLine` or `curvature`; empty
    for masks made otherwise) and `report` what `wear_check` found in them.
    """

    images: dict[str, np.ndarray]
    texel_m: float
    source: str = ""
    report: dict[str, Any] = field(default_factory=dict)

    @property
    def side(self) -> int:
        """Texels along each side of the masks."""
        return int(self.images["wear"].shape[0])

    def field(self, name: str, rows: slice = slice(None)) -> np.ndarray:
        """The field `name` decoded to float32, over the image `rows` (all by default)."""
        image, channel = mask_channel(name)
        return decode(self.images[image][rows, :, channel], name)


def mask_channel(name: str) -> tuple[str, int]:
    """(image name, channel index) holding the field `name`. Raises KeyError for no such field."""
    for image, fields in MASK_IMAGES.items():
        if name in fields:
            return image, fields.index(name)
    raise KeyError(f"no wear mask holds {name!r}")


def field_range(name: str) -> tuple[float, float]:
    """The values bytes 0 and 255 stand for in the field `name`."""
    return RANGES.get(name, (0.0, 1.0))


def encode(values: np.ndarray, name: str) -> np.ndarray:
    """The field `name`'s `values` as rounded uint8 over its range (clipped first)."""
    low, high = field_range(name)
    unit = np.clip((np.asarray(values, dtype=np.float64) - low) / (high - low), 0.0, 1.0)
    return np.asarray(np.rint(unit * BYTE), dtype=np.uint8)


def decode(values: np.ndarray, name: str) -> np.ndarray:
    """The field `name` from its uint8 `values`, as float32."""
    low, high = field_range(name)
    return np.asarray(values, dtype=np.float32) / np.float32(BYTE) * (high - low) + low


def encode_image(fields: dict[str, np.ndarray], image: str) -> np.ndarray:
    """The mask `image`'s texels (rows, cols, 4) from `fields`, all of one shape.

    A field missing from `fields` takes its neutral value.
    """
    names = MASK_IMAGES[image]
    shape = np.broadcast_shapes(*(np.shape(v) for v in fields.values()))
    out = np.empty((*shape, CHANNELS), dtype=np.uint8)
    for channel, name in enumerate(names):
        values = fields.get(name, NEUTRAL_FIELDS.get(name, 0.0))
        out[..., channel] = encode(np.broadcast_to(values, shape), name)
    return out


def blank_layers(side: int, texel_m: float) -> RoadLayers:
    """Masks of `side` texels holding a road with no wear (every field neutral)."""
    images = {}
    for image in MASK_IMAGES:
        texel = encode_image({}, image)
        images[image] = np.broadcast_to(texel, (side, side, CHANNELS)).copy()
    return RoadLayers(images, texel_m)
