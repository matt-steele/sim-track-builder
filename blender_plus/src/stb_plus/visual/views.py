"""What the visual check draws: the cameras for a track and the flat colour of each object.

The pictures must come out the same on every run, so nothing here depends on
lighting, textures or sampling: each object gets one flat colour from its role tags
(road, kerb material, physics surface, scatter kind), and the cameras come from the
document's centreline alone. Positions are in Blender space (x east, y north, z up).
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
from typing import Any

import numpy as np

from stb_plus.build import to_blender

Colour = tuple[float, float, float]
"""Linear RGB, 0 to 1."""

PICTURE_SIZE = (640, 360)
"""Width and height of every picture, pixels."""
AERIAL_MARGIN = 1.08
"""Aerial frame size over the centreline's extent, so the road clears the border."""
AERIAL_HEIGHT_M = 2000.0
"""Height of the aerial camera above the highest centreline point."""
CHASE_FRACTIONS = (0.15, 0.55)
"""Where the chase cameras sit, as fractions of the centreline's length."""
CHASE_BACK_M, CHASE_UP_M, CHASE_AHEAD_M = 14.0, 4.0, 30.0
"""Chase camera: distance behind the sample, height above it, and look-ahead distance."""
CHASE_LENS_MM = 24.0
"""Chase camera focal length (35 mm equivalent): wide, like a driver's view."""
CONTROL_PREFIX = "control_"
"""Name prefix of the deliberately wrong picture, which the check must reject."""
CONTROL_HIDDEN_ROLES = ("road", "edge")
"""Roles hidden in the control picture: the road and its kerbs and barriers vanish."""
HIDDEN_SURFACES = ("ROAD", "KERB", "WALL", "RUNOFF", "GRAVEL", "SAND")
"""Physics surfaces left out of every picture: the road, kerbs, barriers and run-off
copies cover them, and two surfaces in one place would flicker between runs (z-fighting)."""
HIDDEN_MATERIALS = ("prop_contact_shadow",)
"""Materials left out of every picture: contact shadows are shading, like the bakes and
textures the flat colours leave out, and would only add dark blobs to the base pictures."""
BACKGROUND: Colour = (0.55, 0.7, 0.9)
"""World colour behind everything."""
FALLBACK: Colour = (1.0, 0.0, 1.0)
"""Colour of an object no rule matches: loud, so an untagged object shows."""
ROLE_COLOURS: Mapping[str, Colour] = {
    "road": (0.12, 0.12, 0.13),
    "visual": (0.2, 0.45, 0.2),
    "terrain": (0.62, 0.52, 0.36),
    "horizon": (0.5, 0.45, 0.4),
    "props": (0.95, 0.6, 0.1),
}
"""Colour by `stb_role`, for roles with one colour."""
EDGE_COLOURS: Mapping[str, Colour] = {
    "polish_kerb": (0.8, 0.1, 0.1),
    "polish_concrete": (0.65, 0.65, 0.6),
    "polish_steel": (0.45, 0.5, 0.55),
    "polish_tyres": (0.05, 0.05, 0.05),
    "polish_urethane": (0.1, 0.1, 0.11),
    "polish_crash": (0.6, 0.6, 0.62),
    "polish_crash_ad": (0.2, 0.3, 0.6),
    "polish_standoff": (0.7, 0.13, 0.11),
    "polish_fence": (0.75, 0.75, 0.8),
}
"""Kerb and barrier colour by `stb_material`."""
SURFACE_COLOURS: Mapping[str, Colour] = {
    "GRASS": (0.55, 0.5, 0.3),
    "GRAVEL": (0.7, 0.65, 0.5),
    "SAND": (0.85, 0.75, 0.5),
    "RUNOFF": (0.35, 0.35, 0.37),
    "PIT": (0.25, 0.25, 0.3),
    "ROAD": (0.2, 0.2, 0.22),
    "KERB": (0.6, 0.2, 0.2),
    "WALL": (0.5, 0.5, 0.5),
}
"""Physics passthrough colour by `stb_surface`."""
RUNOFF_COLOURS: Mapping[str, Colour] = {
    "RUNOFF": (0.42, 0.42, 0.45),
    "GRAVEL": (0.8, 0.75, 0.6),
    "SAND": (0.95, 0.85, 0.6),
    "SERVICE": (0.3, 0.28, 0.26),
    "ROAD": (0.24, 0.24, 0.27),
}
"""Run-off copy colour by `stb_surface` (lighter than the physics they cover); the service
roads, which cover no physics, are a warm dark grey; the lane copies (pit lane, joining
roads) a little lighter than the road physics."""
SCATTER_COLOURS: Mapping[str, Colour] = {
    "grass": (0.6, 0.6, 0.2),
    "shrub": (0.25, 0.4, 0.15),
    "rock": (0.45, 0.3, 0.2),
    "boulder": (0.35, 0.25, 0.2),
    "tree": (0.3, 0.35, 0.15),
}
"""Scatter colour by `stb_kind`."""
TAGGED_COLOURS: Mapping[str, tuple[str, Mapping[str, Colour]]] = {
    "edge": ("stb_material", EDGE_COLOURS),
    "physics": ("stb_surface", SURFACE_COLOURS),
    "runoff": ("stb_surface", RUNOFF_COLOURS),
    "scatter": ("stb_kind", SCATTER_COLOURS),
}
"""For roles coloured by a second tag: the tag's name and its colours."""


@dataclass(frozen=True)
class View:
    """One camera: where it is, what it looks at, and its lens.

    `ortho_m` is the frame width in metres for an orthographic camera, or None for a
    perspective one with focal length `lens_mm`.
    """

    name: str
    eye: tuple[float, float, float]
    target: tuple[float, float, float]
    lens_mm: float = CHASE_LENS_MM
    ortho_m: float | None = None


def drawn(tags: Mapping[str, Any]) -> bool:
    """Whether an object with these `stb_*` tags is drawn (covered physics and shadows are not)."""
    if tags.get("stb_material") in HIDDEN_MATERIALS:
        return False
    return not (tags.get("stb_role") == "physics" and tags.get("stb_surface") in HIDDEN_SURFACES)


def colour_for(tags: Mapping[str, Any]) -> Colour:
    """The flat colour of an object with these `stb_*` tags."""
    role = str(tags.get("stb_role", ""))
    if role in ROLE_COLOURS:
        return ROLE_COLOURS[role]
    if role in TAGGED_COLOURS:
        key, colours = TAGGED_COLOURS[role]
        return colours.get(str(tags.get(key, "")), FALLBACK)
    return FALLBACK


def views_for(
    document: Mapping[str, Any], fractions: tuple[float, ...] = CHASE_FRACTIONS
) -> list[View]:
    """The aerial and chase cameras for a document's centreline, aerial first.

    `fractions` place the chase views along the lap (shares of its length); the
    visual check uses the default.
    """
    samples = document["centreline"]["samples"]
    points = to_blender(np.array([sample["p"] for sample in samples], dtype=np.float64))
    forwards = to_blender(np.array([sample["forward"] for sample in samples], dtype=np.float64))
    s = np.array([sample["s"] for sample in samples], dtype=np.float64)
    views = [_aerial(points)]
    for number, fraction in enumerate(fractions, start=1):
        index = int(np.searchsorted(s, fraction * s[-1]))
        views.append(_chase(f"chase_{number}", points[index], forwards[index]))
    return views


def _aerial(points: np.ndarray) -> View:
    """A top-down orthographic view framing every point."""
    low, high = points.min(axis=0), points.max(axis=0)
    centre = (low + high) / 2.0
    width, depth = high[0] - low[0], high[1] - low[1]
    aspect = PICTURE_SIZE[0] / PICTURE_SIZE[1]
    # why: the frame width must also fit the depth, scaled by the picture's aspect.
    frame = max(width, depth * aspect) * AERIAL_MARGIN
    eye = (float(centre[0]), float(centre[1]), float(high[2] + AERIAL_HEIGHT_M))
    target = (float(centre[0]), float(centre[1]), float(low[2]))
    return View("aerial", eye, target, ortho_m=float(frame))


def _chase(name: str, point: np.ndarray, forward: np.ndarray) -> View:
    """A perspective view from behind and above `point`, looking along `forward`."""
    ahead = forward / np.linalg.norm(forward)
    up = np.array([0.0, 0.0, 1.0])
    eye = point - ahead * CHASE_BACK_M + up * CHASE_UP_M
    target = point + ahead * CHASE_AHEAD_M
    return View(name, _triple(eye), _triple(target))


def _triple(vector: np.ndarray) -> tuple[float, float, float]:
    """A 3-vector as a tuple of plain floats."""
    return (float(vector[0]), float(vector[1]), float(vector[2]))
