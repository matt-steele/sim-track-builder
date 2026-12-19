"""Trackside props from the editor's Decor list: Blender places strictly by the list (T-273).

The contract's `decor` array says where every item stands (centre, turn, size); the editor is
the only source of truth. This module turns each item that has library art into a
`PlacedProp`: the library model of its kind, turned to the item's heading and set so the
model's plan box is centred on the item. Kinds with no library art stay as the editor drew
them (buildings, walls, signs, banners, tyre stacks and custom meshes: signs are the editor's
own textured faces, which Blender may only weather). A placed prop's drawn boxes are named in
`PlacedProp.meshes` so the build can hide them.
"""

from __future__ import annotations

import math
from collections.abc import Mapping
from dataclasses import replace
from typing import Any

import numpy as np

from stb_plus.library import Model, build_gantry, build_model
from stb_plus.props.decor_footprint import footprint_points
from stb_plus.props.fit import Footprint
from stb_plus.props.placed import GANTRY_RULE, UNIT_SCALE, PlacedProp, Placement

KIND_MODELS = {
    "grandstand": "grandstand",
    GANTRY_RULE: "start_gantry",
    "marshalPost": "marshal_post",
    "cone": "cone",
    "lightPole": "light_pole",
}
"""The library model each decor kind is drawn with; other kinds stay as the editor drew them."""
STRETCHED_KINDS = frozenset({"grandstand"})
"""Kinds whose model is stretched to the item's size; the rest keep the model's own."""
GANTRY_LEG_M = 0.6
"""Width of each of the start gantry's two legs, metres."""
MIN_EXTENT_M = 1e-6
"""Smallest model extent a stretch divides by, metres."""


def model_name(item: Mapping[str, Any]) -> str | None:
    """The library model that draws `item`, or None when it stays as the editor drew it."""
    return KIND_MODELS.get(str(item["kind"]))


def built_model(item: Mapping[str, Any], name: str) -> Model:
    """The high variant of `name` for `item` (the gantry is built to the item's width)."""
    if item["kind"] == GANTRY_RULE:
        return build_gantry(float(item["widthM"]))
    return build_model(name)


def stretch_of(
    item: Mapping[str, Any], low: np.ndarray, high: np.ndarray
) -> tuple[float, float, float]:
    """The (x, y, z) stretch fitting a model with bounds `low`..`high` to `item`'s size."""
    if item["kind"] not in STRETCHED_KINDS:
        return UNIT_SCALE
    size = np.maximum(high - low, MIN_EXTENT_M)
    wanted = (float(item["widthM"]), float(item["heightM"]), float(item["depthM"]))
    return (
        float(wanted[0] / size[0]),
        float(wanted[1] / size[1]),
        float(wanted[2] / size[2]),
    )


def prop_of(item: Mapping[str, Any], name: str, variant: int, s: float) -> PlacedProp:
    """`item` as a placed prop: stretched to fit, turned to its heading, its box centred on it."""
    # Step 1: the model's bounds, and the stretch that fits them to the item.
    low, high = built_model(item, name).bounds()
    scale = stretch_of(item, low, high)
    low, high = low * scale, high * scale
    # Step 2: the editor turns clockwise seen from above, which is minus the model's yaw.
    yaw = -math.radians(float(item["rotationDeg"]))
    centre = np.array([(low[0] + high[0]) / 2.0, (low[2] + high[2]) / 2.0])
    c, sn = math.cos(yaw), math.sin(yaw)
    # Step 3: the model origin that lands the box centre on the item centre, base on the ground.
    x0, y0, z0 = (float(v) for v in item["position"])
    shift_x = centre[0] * c + centre[1] * sn
    shift_z = -centre[0] * sn + centre[1] * c
    origin = np.array([x0 - shift_x, y0 - low[1], z0 - shift_z])
    feet = feet_of(item, low, high)
    span = float(item["widthM"]) if item["kind"] == GANTRY_RULE else 0.0
    meshes = tuple(str(m) for m in item.get("meshes", ()))
    return PlacedProp(
        str(item["kind"]), name, origin, yaw, s, span, variant, 0.0, feet, scale, meshes
    )


def feet_of(item: Mapping[str, Any], low: np.ndarray, high: np.ndarray) -> tuple[Footprint, ...]:
    """The plan rectangles a model with bounds `low`..`high` stands on: a gantry's two legs."""
    box = Footprint(float(low[0]), float(high[0]), float(low[2]), float(high[2]))
    if item["kind"] != GANTRY_RULE:
        return (box,)
    return (
        replace(box, max_x=box.min_x + GANTRY_LEG_M),
        replace(box, min_x=box.max_x - GANTRY_LEG_M),
    )


def nearest_s(point: np.ndarray, s: np.ndarray, edges: np.ndarray) -> float:
    """Centreline distance of the road row nearest plan `point` (x, z); 0 for an empty road."""
    if not len(s):
        return 0.0
    middle = edges.mean(axis=1)
    return float(s[int(np.argmin(np.linalg.norm(middle - point, axis=1)))])


def decor_placement(document: Mapping[str, Any], s: np.ndarray, edges: np.ndarray) -> Placement:
    """Every decor item with library art as a placed prop, in list order; the rest counted.

    `s` and `edges` describe the built road (per row its distance and right and left edge
    points in plan, (n, 2, 2)); they only give each prop its chunk along the track.
    """
    placement = Placement()
    seen: dict[str, int] = {}
    points = []
    for item in document.get("decor", []):
        # Step 1: kinds without library art stay as the editor drew them.
        kind = str(item["kind"])
        name = model_name(item)
        if name is None:
            placement.skipped[kind] = placement.skipped.get(kind, 0) + 1
            continue
        # Step 2: the n-th item of a kind is variant n (a marshal post shows variant + 1).
        variant = seen.get(kind, 0)
        seen[kind] = variant + 1
        where = np.array([item["position"][0], item["position"][2]], dtype=np.float64)
        placement.props.append(prop_of(item, name, variant, nearest_s(where, s, edges)))
        points.append(footprint_points(item))
    if points:
        placement.occupied = np.concatenate(points)
    return placement
