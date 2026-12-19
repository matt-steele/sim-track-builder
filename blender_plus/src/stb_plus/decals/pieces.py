"""The little pieces a decal atlas is drawn from: pebbles, twigs, flakes and dry blades.

Each piece is a height map in pixels (0 where the piece is absent) on a square patch,
drawn by a function of the same shape `(rng, size) -> (n, n)`: `size` is a `Size` of the
piece's length, its width (twigs and blades) and its peak height. Heights are in pixels, as
the atlas's normal map reads slopes in pixels per pixel.
"""

from __future__ import annotations

import itertools
import math
from collections.abc import Callable
from typing import NamedTuple

import numpy as np


class Size(NamedTuple):
    """A piece's measurements in pixels: its length, its width and its peak height."""

    length: float
    width: float
    height: float


PAD_PX = 2
"""Empty pixels left round a piece's patch."""
EDGE_WOBBLE = (0.08, 0.2)
"""(smallest, largest) share a pebble's outline wobbles by."""
WOBBLE_TURNS = (2, 5)
"""Fewest and most lobes of a pebble's outline."""
ASPECT = (0.55, 1.0)
"""(smallest, largest) width over length of a pebble or flake."""
FLAKE_POWER = 4.0
"""Exponent of a flake's rounded-rectangle outline (2 is an ellipse, higher is squarer)."""
FLAKE_DOME = 0.5
"""How much lower a flake's edge is than its middle, as a share of its height."""
TWIG_BEND = 0.25
"""Most a twig's middle bows away from a straight line, as a share of its length."""
TWIG_POINTS = 6
"""Points a twig's centre line is sampled at."""
BLADE_SPREAD_DEG = 25.0
"""Most a blade leans from the vertical of its tuft, degrees."""
BLADES = (3, 6)
"""Fewest and most blades in a tuft."""


def patch(size_px: float) -> tuple[int, np.ndarray, np.ndarray]:
    """(side, x, y): a square patch fitting `size_px` plus padding, with pixel-centre coordinates.

    The coordinates run from the patch's centre in pixels (x right, y down).
    """
    side = math.ceil(size_px) + 2 * PAD_PX
    axis = np.arange(side) - (side - 1) / 2.0
    y, x = np.meshgrid(axis, axis, indexing="ij")
    return side, x, y


def turned(x: np.ndarray, y: np.ndarray, angle: float) -> tuple[np.ndarray, np.ndarray]:
    """The coordinates `x`, `y` rotated by `angle` radians about the patch's centre."""
    c, s = math.cos(angle), math.sin(angle)
    return c * x + s * y, -s * x + c * y


def pebble(rng: np.random.Generator, size: Size) -> np.ndarray:
    """A rounded stone: an ellipse with a wobbling outline, a dome in height."""
    _, x, y = patch(size.length)
    along, across = turned(x, y, rng.random() * math.tau)
    aspect = rng.uniform(*ASPECT)
    radius2 = (along / (size.length / 2.0)) ** 2 + (across / (size.length * aspect / 2.0)) ** 2
    lobes = int(rng.integers(WOBBLE_TURNS[0], WOBBLE_TURNS[1] + 1))
    wobble = 1.0 + rng.uniform(*EDGE_WOBBLE) * np.sin(
        lobes * np.arctan2(y, x) + rng.random() * math.tau
    )
    return np.asarray(size.height * np.sqrt(np.clip(1.0 - radius2 * wobble, 0.0, 1.0)))


def flake(rng: np.random.Generator, size: Size) -> np.ndarray:
    """A flat plate (bark, shale or a dry leaf): a rounded rectangle, nearly level."""
    _, x, y = patch(size.length)
    along, across = turned(x, y, rng.random() * math.tau)
    aspect = rng.uniform(*ASPECT)
    radius = (np.abs(along) / (size.length / 2.0)) ** FLAKE_POWER
    radius = radius + (np.abs(across) / (size.length * aspect / 2.0)) ** FLAKE_POWER
    inside = radius < 1.0
    return np.where(inside, size.height * (1.0 - FLAKE_DOME * np.clip(radius, 0.0, 1.0)), 0.0)


def distance_to_line(
    x: np.ndarray, y: np.ndarray, points: np.ndarray
) -> tuple[np.ndarray, np.ndarray]:
    """(distance, along) of each pixel to the polyline `points` (k, 2).

    `along` is where the nearest point is on the line, 0 at the first point, 1 at the last.
    """
    best = np.full(x.shape, np.inf)
    along = np.zeros(x.shape)
    lengths = np.linalg.norm(np.diff(points, axis=0), axis=1)
    total = lengths.sum()
    start = 0.0
    for (a, b), length in zip(itertools.pairwise(points), lengths, strict=True):
        edge = b - a
        t = np.clip(((x - a[0]) * edge[0] + (y - a[1]) * edge[1]) / (length**2), 0.0, 1.0)
        d = np.hypot(x - (a[0] + t * edge[0]), y - (a[1] + t * edge[1]))
        closer = d < best
        best = np.where(closer, d, best)
        along = np.where(closer, (start + t * length) / total, along)
        start += length
    return best, along


def twig(rng: np.random.Generator, size: Size) -> np.ndarray:
    """A thin bowed stick: a round profile along a curved centre line."""
    _, x, y = patch(size.length)
    t = np.linspace(-0.5, 0.5, TWIG_POINTS)
    bow = rng.uniform(-TWIG_BEND, TWIG_BEND) * size.length * (1.0 - (2.0 * t) ** 2)
    points = np.stack(turned(t * size.length, bow, -rng.random() * math.tau), axis=1)
    distance, _ = distance_to_line(x, y, points)
    profile = 1.0 - (2.0 * distance / size.width) ** 2
    return np.asarray(size.height * np.sqrt(np.clip(profile, 0.0, 1.0)))


def blade(rng: np.random.Generator, size: Size) -> np.ndarray:
    """A tuft of dry grass: blades fanning from one point, each tapering to a tip."""
    side, x, y = patch(size.length)
    out = np.zeros((side, side))
    base = np.array([0.0, size.length / 2.0])
    for _ in range(int(rng.integers(BLADES[0], BLADES[1] + 1))):
        lean = math.radians(rng.uniform(-BLADE_SPREAD_DEG, BLADE_SPREAD_DEG))
        length = size.length * rng.uniform(0.6, 1.0)
        tip = base + length * np.array([math.sin(lean), -math.cos(lean)])
        distance, along = distance_to_line(x, y, np.stack([base, tip]))
        half = size.width / 2.0 * (1.0 - along)
        out = np.maximum(
            out,
            np.where(distance < half, size.height * (1.0 - distance / np.maximum(half, 1e-6)), 0.0),
        )
    return out


PIECES: dict[str, Callable[[np.random.Generator, Size], np.ndarray]] = {
    "pebble": pebble,
    "flake": flake,
    "twig": twig,
    "blade": blade,
}
"""The piece functions by the name a recipe gives them."""
