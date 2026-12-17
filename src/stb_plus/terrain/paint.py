"""Texture frames on the plan, and the plain land-cover layer mask.

The ground draws with AC's stock multilayer shader, which samples a macro colour
and a mask at the mesh UVs and mixes four tiled detail textures by the mask's red,
green, blue and alpha. A `MacroFrame` is the plan square a set of UVs maps onto:
the editor's ground's own (fitted from the physics ground's UVs) or the terrain's
(`look.terrain_frame`). `layer_mask` is land cover alone, red (the near layer) at
the border fading into the land-cover layers (`cover.LAYERS`) over `EDITOR_FADE_M`;
the horizon's coarse colour map uses it. The ground's own mask, with its noise
patches, is `ground.GroundField.mask`.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.terrain.cover import LAYERS, LandCoverMap, layer_index
from stb_plus.terrain.heights import smoothstep

MASK_PX = 1024
"""Side of the layer mask, texels."""
EDITOR_FADE_M = 80.0
"""Distance beyond the border over which the editor's ground layer gives way, metres."""
BLUR_PASSES = 2
"""Box-blur passes over the land-cover layers (each 3 texels wide), for soft class edges."""
FIT_TOLERANCE = 1e-4
"""Largest UV residual of a straight-line fit for the editor's UVs to count as a frame."""


@dataclass(frozen=True)
class MacroFrame:
    """A square on the plan mapped onto UV 0..1: u = (x - x0) / size, v = (z - z0) / size.

    Attributes:
        x0: kn5 x at u = 0, metres.
        z0: kn5 z at v = 0, metres.
        size_m: side of the square, metres.

    """

    x0: float
    z0: float
    size_m: float

    def uv(self, x: np.ndarray, z: np.ndarray) -> np.ndarray:
        """(n, 2) UVs of kn5 points (x, z)."""
        u = (np.asarray(x, dtype=np.float64) - self.x0) / self.size_m
        v = (np.asarray(z, dtype=np.float64) - self.z0) / self.size_m
        return np.stack([u.ravel(), v.ravel()], axis=1)

    def texel_axes(self, side: int) -> tuple[np.ndarray, np.ndarray]:
        """kn5 x of each column and z of each row of a `side` square image's texel centres."""
        steps = (np.arange(side) + 0.5) / side * self.size_m
        return self.x0 + steps, self.z0 + steps

    def texel_centres(self, side: int) -> tuple[np.ndarray, np.ndarray]:
        """kn5 (x, z) of every texel centre of a `side` square image, row 0 at v = 0."""
        steps = (np.arange(side) + 0.5) / side * self.size_m
        z, x = np.meshgrid(self.z0 + steps, self.x0 + steps, indexing="ij")
        return x, z


def fit_frame(positions: np.ndarray, uvs: np.ndarray) -> MacroFrame | None:
    """The frame the editor laid its ground UVs out on, or None if they fit no square.

    `positions` are kn5 points and `uvs` their UVs; the editor maps u to x and v to z
    at one scale, which this recovers exactly.
    """
    if len(positions) < 3:
        return None
    ones = np.ones(len(positions))
    (su, ou), *_ = np.linalg.lstsq(np.c_[positions[:, 0], ones], uvs[:, 0], rcond=None)
    (sv, ov), *_ = np.linalg.lstsq(np.c_[positions[:, 2], ones], uvs[:, 1], rcond=None)
    worst = max(
        np.abs(su * positions[:, 0] + ou - uvs[:, 0]).max(),
        np.abs(sv * positions[:, 2] + ov - uvs[:, 1]).max(),
    )
    if su <= 0.0 or worst > FIT_TOLERANCE or abs(su - sv) > FIT_TOLERANCE * abs(su):
        return None
    return MacroFrame(float(-ou / su), float(-ov / sv), float(1.0 / su))


def square_frame(points_xz: np.ndarray) -> MacroFrame:
    """A frame just holding `points_xz` (kn5 x, z), for a ground with no UV frame of its own."""
    low, high = points_xz.min(axis=0), points_xz.max(axis=0)
    return MacroFrame(float(low[0]), float(low[1]), float(max(high - low)) or 1.0)


def outside_distance(hull: np.ndarray, x: np.ndarray, z: np.ndarray) -> np.ndarray:
    """Plan distance from kn5 points (x, z) to an anticlockwise convex hull; 0 inside."""
    e, n = np.ravel(x), -np.ravel(z)
    best = np.full(e.shape, np.inf)
    inside = np.ones(e.shape, dtype=bool)
    for a, b in zip(hull, np.roll(hull, -1, axis=0), strict=True):
        edge = b - a
        t = np.clip(((e - a[0]) * edge[0] + (n - a[1]) * edge[1]) / float(edge @ edge), 0.0, 1.0)
        best = np.minimum(best, np.hypot(e - a[0] - t * edge[0], n - a[1] - t * edge[1]))
        inside &= edge[0] * (n - a[1]) - edge[1] * (e - a[0]) >= 0.0
    return np.asarray(np.where(inside, 0.0, best).reshape(np.shape(x)))


def box_blur(image: np.ndarray) -> np.ndarray:
    """One 3 x 3 box blur of a (rows, cols, ...) image, edges repeated."""
    out = np.asarray(image, dtype=np.float64)
    for axis in (0, 1):
        padded = np.concatenate([out.take([0], axis), out, out.take([-1], axis)], axis=axis)
        count = out.shape[axis]
        parts = [padded.take(range(k, k + count), axis) for k in range(3)]
        out = (parts[0] + parts[1] + parts[2]) / 3.0
    return np.asarray(out)


def layer_mask(frame: MacroFrame, hull: np.ndarray, cover: LandCoverMap, side: int) -> np.ndarray:
    """uint8 (side, side, 4) RGBA weights of the layers, row 0 at v = 0.

    Land cover alone, with no patches: the horizon's coarse colour map uses it, where
    patches tens of metres across would only alias.

    Red is the editor's layer, 1 at the border and gone `EDITOR_FADE_M` out; green,
    blue and alpha share the rest by land cover, blurred for soft edges. The four
    channels of a texel sum to 255 within rounding.
    """
    # Step 1: one-hot land layers, blurred.
    x, z = frame.texel_centres(side)
    layers = np.eye(len(LAYERS))[layer_index(cover.classes_at(x, z), cover.unknown_layer)]
    for _ in range(BLUR_PASSES):
        layers = box_blur(layers)
    # Step 2: the editor's layer over them, by distance from the border.
    editor = 1.0 - smoothstep(outside_distance(hull, x, z) / EDITOR_FADE_M)
    weights = layers * (1.0 - editor)[..., None]
    weights[..., LAYERS.index("editor")] += editor
    return np.asarray(np.clip(np.rint(weights * 255.0), 0, 255).astype(np.uint8))
