"""Own-work hoarding designs: fictional, wordless sponsor panels drawn from simple shapes (T-61).

Real circuits line corners with many different boards, so one repeated panel reads
as fake (docs/reference/TRACKSIDE.md section 8). Each design is a ground colour and
a few anti-aliased shapes (discs, rings, rounded boxes, slanted bands, chevrons,
waves, stripes) measured in panel heights, so it draws at any size. No letters, no
real brand, mark or colour scheme: shapes are generic and the palettes are mixed.
Each design is weathered with its own seed and sun-faded by its own amount, so no
two boards age alike. Every design is drawn into one atlas cell; a placed hoarding
picks its cell, so variety costs no extra material or draw call.
"""

from __future__ import annotations

from collections.abc import Callable

import numpy as np

Colour = tuple[int, int, int]
"""An sRGB colour, 0 to 255 per channel."""
Shape = tuple[str, tuple[float, ...], Colour]
"""A shape: its kind (a `SHAPES` key), its parameters in panel heights, its colour."""
Design = tuple[Colour, float, tuple[Shape, ...]]
"""A design: ground colour, sun fade (0 none to 1 fully faded) and shapes drawn in order."""

FADE_TOWARDS = np.array([214.0, 208.0, 196.0])
"""Colour sun-faded paint drifts to: a pale, warm grey."""

NAVY, WHITE, YELLOW = (24, 52, 104), (238, 236, 228), (236, 182, 36)
RED, CHARCOAL, TEAL = (176, 34, 38), (44, 46, 50), (18, 112, 108)
BLACK, ORANGE, PURPLE = (22, 22, 24), (226, 104, 30), (84, 44, 112)
GREEN, SKY = (52, 126, 58), (96, 150, 196)

DESIGNS: tuple[Design, ...] = (
    (NAVY, 0.05, (
        ("band", (1.0, 0.6, 0.24), WHITE),
        ("box", (2.26, 0.55, 0.18, 0.25, 0.0), YELLOW),
        ("box", (2.74, 0.6, 0.18, 0.2, 0.0), WHITE),
        ("box", (3.22, 0.65, 0.18, 0.15, 0.0), YELLOW),
    )),
    (RED, 0.12, (
        ("box", (0.7, 0.5, 0.3, 0.3, 0.08), WHITE),
        ("box", (0.78, 0.42, 0.13, 0.13, 0.03), CHARCOAL),
        ("box", (2.4, 0.5, 1.2, 0.12, 0.06), CHARCOAL),
    )),
    (TEAL, 0.08, (
        ("chevron", (1.1, 0.5, 0.3, 0.1), WHITE),
        ("chevron", (1.5, 0.5, 0.3, 0.1), WHITE),
        ("chevron", (1.9, 0.5, 0.3, 0.1), YELLOW),
        ("box", (3.1, 0.5, 0.6, 0.06, 0.03), WHITE),
    )),
    (BLACK, 0.03, (
        ("stripes", (0.0, 1.2, 0.3, 1.0, 0.1), YELLOW),
        ("box", (2.7, 0.5, 0.95, 0.28, 0.14), WHITE),
        ("box", (2.7, 0.5, 0.75, 0.1, 0.05), BLACK),
    )),
    (WHITE, 0.15, (
        ("wave", (0.5, 0.12, 2.4, 0.18), ORANGE),
        ("wave", (0.5, 0.12, 2.4, 0.05), NAVY),
        ("disc", (3.55, 0.5, 0.22), NAVY),
    )),
    (PURPLE, 0.1, (
        ("band", (2.6, -0.9, 1.4), ORANGE),
        ("box", (0.9, 0.34, 0.6, 0.06, 0.03), WHITE),
        ("box", (0.75, 0.5, 0.45, 0.06, 0.03), WHITE),
        ("box", (0.6, 0.66, 0.3, 0.06, 0.03), WHITE),
    )),
    (YELLOW, 0.2, (
        ("ring", (3.3, 0.5, 0.3, 0.12), BLACK),
        ("box", (1.5, 0.5, 1.1, 0.16, 0.0), BLACK),
        ("box", (1.5, 0.5, 1.0, 0.05, 0.0), YELLOW),
    )),
    (SKY, 0.06, (
        ("box", (0.75, 0.5, 0.45, 0.32, 0.12), GREEN),
        ("disc", (0.75, 0.5, 0.14), WHITE),
        ("box", (2.5, 0.5, 1.1, 0.2, 0.2), WHITE),
        ("box", (2.5, 0.5, 0.85, 0.05, 0.0), SKY),
    )),
)  # fmt: skip
"""The hoarding designs, one atlas cell each."""

Params = tuple[float, ...]
"""A shape's parameters, in panel heights."""
Field = Callable[[np.ndarray, np.ndarray, Params], np.ndarray]
"""A signed distance in panel heights (negative inside) at (u, v) for some parameters."""


def _disc(u: np.ndarray, v: np.ndarray, p: Params) -> np.ndarray:
    """Signed distance to a disc (cx, cy, radius)."""
    cx, cy, r = p
    return np.asarray(np.hypot(u - cx, v - cy) - r)


def _ring(u: np.ndarray, v: np.ndarray, p: Params) -> np.ndarray:
    """Signed distance to a ring (cx, cy, middle radius, width)."""
    cx, cy, r, w = p
    return np.asarray(np.abs(np.hypot(u - cx, v - cy) - r) - w / 2.0)


def _box(u: np.ndarray, v: np.ndarray, p: Params) -> np.ndarray:
    """Signed distance to a box (cx, cy, half width, half height, corner radius)."""
    cx, cy, hw, hh, r = p
    qx, qy = np.abs(u - cx) - hw + r, np.abs(v - cy) - hh + r
    outside = np.hypot(np.maximum(qx, 0.0), np.maximum(qy, 0.0))
    return np.asarray(outside + np.minimum(np.maximum(qx, qy), 0.0) - r)


def _band(u: np.ndarray, v: np.ndarray, p: Params) -> np.ndarray:
    """Signed distance to a band (cx, slope, width) through (cx, 0.5), leaning per height."""
    cx, slope, w = p
    return np.asarray(np.abs(u - cx + (v - 0.5) * slope) / np.hypot(1.0, slope) - w / 2.0)


def _chevron(u: np.ndarray, v: np.ndarray, p: Params) -> np.ndarray:
    """Signed distance to a ">" (point cx, cy; arm height; stroke width)."""
    cx, cy, h, w = p
    arms = np.abs(u - cx + np.abs(v - cy)) / np.sqrt(2.0) - w / 2.0
    return np.asarray(np.maximum(arms, np.abs(v - cy) - h))


def _wave(u: np.ndarray, v: np.ndarray, p: Params) -> np.ndarray:
    """Distance (roughly) to a sine band (middle height, amplitude, frequency, width)."""
    cy, amp, freq, w = p
    return np.asarray(np.abs(v - cy - amp * np.sin(freq * u)) - w / 2.0)


def _stripes(u: np.ndarray, v: np.ndarray, p: Params) -> np.ndarray:
    """Slanted stripes from x0 to x1, `period` apart, each `w` wide, leaning `slope`."""
    x0, x1, period, slope, w = p
    phase = np.mod(u + v * slope, period) - period / 2.0
    span = np.abs(u - (x0 + x1) / 2.0) - (x1 - x0) / 2.0
    return np.asarray(np.maximum(np.abs(phase) - w / 2.0, span))


SHAPES: dict[str, Field] = {
    "disc": _disc,
    "ring": _ring,
    "box": _box,
    "band": _band,
    "chevron": _chevron,
    "wave": _wave,
    "stripes": _stripes,
}
"""Every shape kind a design may use."""


def design_panel(design: Design, size: tuple[int, int]) -> np.ndarray:
    """One design drawn at `size` (width, height) as float RGB (h, w, 3), sun-fade applied."""
    width, height = size
    ground, fade, shapes = design
    rows, cols = np.mgrid[0:height, 0:width] + 0.5
    u, v = cols / height, rows / height
    image = np.empty((height, width, 3))
    image[:] = ground
    # Step 1: each shape blended over what is below by its anti-aliased coverage.
    for kind, params, colour in shapes:
        distance = SHAPES[kind](u, v, params) * height
        cover = np.clip(0.5 - distance, 0.0, 1.0)[:, :, None]
        image = image * (1.0 - cover) + np.array(colour, dtype=np.float64) * cover
    # Step 2: sun fade pulls the whole panel towards a pale, warm grey.
    return np.asarray(image * (1.0 - fade) + FADE_TOWARDS * fade)
