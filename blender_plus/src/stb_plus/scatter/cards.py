"""Foliage cards: plants drawn as a few crossed, alpha-tested planes from an atlas.

A scanned plant has hundreds of thousands of triangles; a track holds thousands of
plants. So each plant is rendered (in Blender, from its CC0 scan) from a few
directions into cells of an atlas, and drawn as one upright plane per side view,
turned about its axis, plus an optional level plane for the view from above. Every
plane is drawn from both sides (AC culls back faces) by its four corners shared
between the two windings, so a plane costs four vertices and two triangles a side.

Normals point away from a point below the plant's base, not off the plane: a card's
flat normal would light it as a sheet and turn its back side black, while a rounded
normal lights the plant like the dome of foliage it stands for (the usual trick for
crossed-plane vegetation, wind-free as AC1 vanilla needs).
"""

from __future__ import annotations

import math
from dataclasses import dataclass

import numpy as np

from stb_plus.scatter.shapes import Shape

CORNERS = np.array([[0, 0], [1, 0], [1, 1], [0, 1]], dtype=np.float64)
"""A plane's corners as (across, up) shares: bottom left, bottom right, top right, top left."""
SIDES = np.array([[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]], dtype=np.int64)
"""A plane's two triangles in each winding, over its four corners."""
NORMAL_DEPTH = 0.5
"""How far below the base, as a share of the plant's height, its normals point away from."""

LEVEL_PLANE_NORMAL_Y = 0.9
"""A triangle whose geometric normal has |y| at or above this lies level (a top plane)."""

Rect = tuple[float, float, float, float]
"""An atlas rectangle (u0, v0, u1, v1), v down (Direct3D): v0 is its top row."""


@dataclass(frozen=True)
class CardView:
    """One plane of a card and the atlas cell it shows.

    Attributes:
        turn_deg: turn of the plane about +y from the x axis, degrees (side views).
        width_m: the plane's width, metres.
        height_m: a side plane's height from the base, metres; a top plane's depth.
        rect: atlas cell (u0, v0, u1, v1); a side view's base is its bottom row (v1).
        lift_m: None for an upright side plane; else the level top plane's height, metres.

    """

    turn_deg: float
    width_m: float
    height_m: float
    rect: Rect
    lift_m: float | None = None


def view_axes(turn_deg: float) -> tuple[np.ndarray, np.ndarray]:
    """(right, toward camera) unit vectors in the kn5 frame for a side view turned `turn_deg`.

    The camera that renders the view looks along minus "toward camera", with the
    image's right edge along "right"; the plane's corners follow the same axes, so the
    rendered picture lands on the plane the way round it was taken.
    """
    turn = math.radians(turn_deg)
    right = np.array([math.cos(turn), 0.0, math.sin(turn)])
    toward = np.cross(right, np.array([0.0, 1.0, 0.0]))
    return right, toward


def atlas_rect(index: int, columns: int, rows: int) -> Rect:
    """Cell `index` of a `columns` x `rows` atlas, filled row by row from the top left."""
    if not 0 <= index < columns * rows:
        raise ValueError(f"cell {index} is outside a {columns} x {rows} atlas")
    column, row = index % columns, index // columns
    return (column / columns, row / rows, (column + 1) / columns, (row + 1) / rows)


def fit_uvs(uvs: np.ndarray, rect: Rect, inset: float) -> np.ndarray:
    """UVs in 0..1 squeezed into `rect`, leaving `inset` (a share of the cell) at each side.

    The inset is a gutter of the cell's own edge texels, so mip levels do not pull in
    the neighbouring cell. Raises ValueError for UVs outside 0..1 (a tiling texture
    cannot share an atlas).
    """
    if len(uvs) and (uvs.min() < 0.0 or uvs.max() > 1.0):
        raise ValueError("UVs reach outside 0..1, so they cannot go in an atlas cell")
    u0, v0, u1, v1 = rect
    du, dv = (u1 - u0) * inset, (v1 - v0) * inset
    low = np.array([u0 + du, v0 + dv])
    span = np.array([u1 - u0 - 2.0 * du, v1 - v0 - 2.0 * dv])
    return np.asarray(low + uvs * span)


def card_shape(views: list[CardView]) -> Shape:
    """One plant as its card planes, each drawn from both sides, base at y = 0."""
    if not views:
        raise ValueError("a card needs at least one view")
    positions, uvs, triangles = [], [], []
    for index, view in enumerate(views):
        corners, rect_uvs = _plane(view)
        positions.append(corners)
        uvs.append(rect_uvs)
        triangles.append(SIDES + index * len(CORNERS))
    points = np.concatenate(positions)
    height = max(v.height_m for v in views)
    away = points - np.array([0.0, -NORMAL_DEPTH * height, 0.0])
    normals = away / np.linalg.norm(away, axis=1, keepdims=True)
    return Shape(points, np.concatenate(triangles), np.concatenate(uvs), normals)


def _plane(view: CardView) -> tuple[np.ndarray, np.ndarray]:
    """(corners (4, 3), uvs (4, 2)) of one plane, corners in CORNERS order."""
    u0, v0, u1, v1 = view.rect
    across = CORNERS[:, 0] - 0.5
    uvs = np.c_[u0 + CORNERS[:, 0] * (u1 - u0), v1 - CORNERS[:, 1] * (v1 - v0)]
    right, toward = view_axes(view.turn_deg)
    if view.lift_m is None:
        corners = right * (across * view.width_m)[:, None]
        corners[:, 1] = CORNERS[:, 1] * view.height_m
        return corners, uvs
    # A level plane seen from above: image right along `right`, image up along -toward.
    up_image = -toward
    corners = (
        right * (across * view.width_m)[:, None]
        + up_image * ((CORNERS[:, 1] - 0.5) * view.height_m)[:, None]
    )
    corners[:, 1] = view.lift_m
    return corners, uvs


def drop_level_planes(shape: Shape) -> Shape:
    """`shape` without its level triangles (the top planes), unused vertices removed.

    Why: a level plane is a thin sliver seen from a driver's eye height, and its
    alpha-tested edge shows as a horizontal streak through a tree band and as dashes
    against the sky. Trees are seen from the ground, so they go without the plane.
    Returns `shape` itself when it has no level triangle; raises ValueError when
    every triangle is level, which would leave nothing to draw.
    """
    triangles = shape.triangles
    corners = shape.positions[triangles]
    normal = np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])
    length = np.linalg.norm(normal, axis=1)
    # Zero-area triangles have no normal; they are not level, so they stay.
    level = np.abs(normal[:, 1]) >= LEVEL_PLANE_NORMAL_Y * np.maximum(length, np.finfo(float).tiny)
    level &= length > 0.0
    if not level.any():
        return shape
    kept = triangles[~level]
    if not len(kept):
        raise ValueError("every triangle is level, so no plane would remain")
    used, inverse = np.unique(kept, return_inverse=True)
    return Shape(
        shape.positions[used],
        inverse.reshape(-1, 3).astype(np.int64),
        shape.uvs[used],
        None if shape.normals is None else shape.normals[used],
    )
