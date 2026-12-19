"""A small software renderer for impostor views: orthographic, alpha tested, z buffered.

An impostor view is a plant's cards drawn from one direction with the pack's diffuse
atlas, so a renderer that draws textured triangles with an alpha cut-off is all the
bake needs. Doing it in numpy keeps the bake headless and the same bytes on every
machine (no GPU, no driver): it runs in CI beside the unit tests. Each pixel
keeps the nearest triangle's colour and its normal (world space, facing the camera).
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.scatter import Shape
from stb_plus.species.atlas import view_axes

ALPHA_CUTOFF = 128
"""A texel with alpha below this (of 255) is not drawn: the cards are alpha tested."""
EDGE_EPSILON = -1e-9
"""Barycentric weights above this count as inside a triangle, so shared edges leave no gap."""
FLAT_NORMAL_EPSILON = 1e-12
"""A triangle whose normal is shorter than this has no area and draws nothing."""


@dataclass(frozen=True)
class Camera:
    """An orthographic camera on a plant.

    Attributes:
        direction: unit vector from the plant to the camera.
        centre: the point it looks at, metres.
        radius_m: half the side of the square it frames, metres.
        cell_px: pixels per side of its picture.

    """

    direction: np.ndarray
    centre: np.ndarray
    radius_m: float
    cell_px: int


@dataclass(frozen=True)
class Frame:
    """What `_draw` needs of one view: each vertex's pixel x, y and depth, texture, direction."""

    screen: tuple[np.ndarray, np.ndarray, np.ndarray]
    texture: np.ndarray
    direction: np.ndarray


def render_view(shape: Shape, texture: np.ndarray, camera: Camera) -> tuple[np.ndarray, np.ndarray]:
    """(colour, normal) of `shape` seen by `camera`, each (cell_px, cell_px, 4) uint8.

    `texture` is RGBA uint8 (height, width, 4). Colour is straight RGBA (alpha 0
    where nothing drew); normal is the world normal turned toward the camera,
    packed as 0.5 * n + 0.5 in RGB with the same alpha.
    """
    # Step 1: project every vertex to pixel x, pixel y and depth (bigger is nearer).
    cell_px = camera.cell_px
    right, up = view_axes(camera.direction)
    offset = shape.positions - camera.centre
    pixel_x = (offset @ right / (2.0 * camera.radius_m) + 0.5) * cell_px
    pixel_y = (0.5 - offset @ up / (2.0 * camera.radius_m)) * cell_px
    frame = Frame((pixel_x, pixel_y, offset @ camera.direction), texture, camera.direction)
    # Step 2: draw the triangles, keeping the nearest sample per pixel.
    colour = np.zeros((cell_px, cell_px, 4), dtype=np.uint8)
    normal = np.zeros((cell_px, cell_px, 4), dtype=np.uint8)
    buffer = np.full((cell_px, cell_px), -np.inf)
    for tri in shape.triangles:
        _draw(shape, tri, frame, (colour, normal, buffer))
    return colour, normal


def _draw(
    shape: Shape,
    tri: np.ndarray,
    frame: Frame,
    target: tuple[np.ndarray, np.ndarray, np.ndarray],
) -> None:
    """Draws one triangle into `target` (colour, normal, depth buffers)."""
    colour, normal, buffer = target
    xs, ys, zs = (axis[tri] for axis in frame.screen)
    size = colour.shape[0]
    # Step 1: the pixels whose centres the triangle's bounding box could cover.
    x0, x1 = max(int(np.floor(xs.min())), 0), min(int(np.ceil(xs.max())), size)
    y0, y1 = max(int(np.floor(ys.min())), 0), min(int(np.ceil(ys.max())), size)
    area = (xs[1] - xs[0]) * (ys[2] - ys[0]) - (xs[2] - xs[0]) * (ys[1] - ys[0])
    if x0 >= x1 or y0 >= y1 or abs(area) < FLAT_NORMAL_EPSILON:
        return
    px, py = np.meshgrid(np.arange(x0, x1) + 0.5, np.arange(y0, y1) + 0.5)
    # Step 2: barycentric weights; keep the pixels inside.
    w1 = ((px - xs[0]) * (ys[2] - ys[0]) - (xs[2] - xs[0]) * (py - ys[0])) / area
    w2 = ((xs[1] - xs[0]) * (py - ys[0]) - (px - xs[0]) * (ys[1] - ys[0])) / area
    weights = np.stack([1.0 - w1 - w2, w1, w2])
    inside = np.all(weights >= EDGE_EPSILON, axis=0)
    # Step 3: texture and depth at those pixels; alpha test, then depth test.
    uv = np.tensordot(weights, shape.uvs[tri], axes=(0, 0))
    texel = _sample(frame.texture, uv)
    z = np.tensordot(weights, zs, axes=(0, 0))
    window = buffer[y0:y1, x0:x1]
    drawn = inside & (texel[..., 3] >= ALPHA_CUTOFF) & (z > window)
    # Step 4: write colour, depth and the normal turned toward the camera.
    window[drawn] = z[drawn]
    colour[y0:y1, x0:x1][drawn] = texel[drawn]
    packed = _packed_normal(shape, tri, weights, frame.direction)
    normal[y0:y1, x0:x1][drawn] = packed[drawn]


def _sample(texture: np.ndarray, uv: np.ndarray) -> np.ndarray:
    """Nearest texel at `uv` (..., 2), v down like the shapes' UVs, wrapping."""
    height, width = texture.shape[:2]
    column = np.floor(uv[..., 0] * width).astype(np.int64) % width
    row = np.floor(uv[..., 1] * height).astype(np.int64) % height
    texel: np.ndarray = texture[row, column]
    return texel


def _packed_normal(
    shape: Shape, tri: np.ndarray, weights: np.ndarray, direction: np.ndarray
) -> np.ndarray:
    """The triangle's normal at each pixel as RGBA uint8, facing the camera, alpha 255."""
    # Step 1: the mesh's own normals when it has them, else the face normal.
    if shape.normals is not None:
        vector = np.tensordot(weights, shape.normals[tri], axes=(0, 0))
    else:
        a, b, c = shape.positions[tri]
        face = np.cross(b - a, c - a)
        vector = np.broadcast_to(face, (*weights.shape[1:], 3)).copy()
    vector /= np.maximum(np.linalg.norm(vector, axis=-1, keepdims=True), FLAT_NORMAL_EPSILON)
    # Step 2: a back face shows its other side.
    vector = np.where((vector @ direction)[..., None] < 0.0, -vector, vector)
    packed = np.empty((*weights.shape[1:], 4), dtype=np.uint8)
    packed[..., :3] = np.round((vector * 0.5 + 0.5) * 255.0).astype(np.uint8)
    packed[..., 3] = 255
    return packed
