"""The horizon: a coarse band of ground from the terrain's edge out to the skyline.

The terrain (`build_terrain`) is detailed out to about a kilometre past the editor's
ground; beyond it the sky would show under the horizon. The horizon carries on from
the terrain's outermost ring, sharing its vertices, with rings growing out to
`HORIZON_REACH_M` on the real heights (shifted as the terrain's far heights are, so
the two meet exactly) and one colour map: each texel the land-cover layers' mean
colours mixed by the same mask as the terrain, under AC's stock `ksPerPixel`. From
that far away only colour shows, so no detail layers are needed.
"""

from __future__ import annotations

import numpy as np

from stb_plus.core import Material, StylePack, decode_dds
from stb_plus.terrain.build import TerrainBuild, ring_distances
from stb_plus.terrain.cover import LAYERS
from stb_plus.terrain.field import GridField
from stb_plus.terrain.paint import MacroFrame, layer_mask, square_frame
from stb_plus.terrain.rings import Ring, grown_ring, perimeter, zipper

HORIZON_REACH_M = 8000.0
"""How far the horizon reaches beyond the editor's ground, metres."""
HORIZON_GROWTH = 1.4
"""Each horizon ring's step outwards is this many times the one before."""
HORIZON_SPACING_M = 400.0
"""Spacing of vertices along a horizon ring, metres."""
HORIZON_PX = 512
"""Side of the horizon's colour map, texels."""
HORIZON_MATERIAL = "polish_horizon"
"""Name of the horizon material added to the kn5."""
HORIZON_TEXTURE = "polish_horizon.dds"
"""Embedded name of the horizon's colour map."""
HORIZON_SHADER = "ksPerPixel"
"""Stock AC1 shader: one diffuse texture, lit."""
HORIZON_PROPERTIES = {"ksAmbient": 0.6, "ksDiffuse": 0.6, "ksSpecular": 0.0,
                      "ksSpecularEXP": 1.0, "ksEmissive": 0.0, "ksAlphaRef": 0.0}  # fmt: skip
"""Shader settings: the editor's ground lighting, no shine."""


def build_horizon(
    terrain: TerrainBuild, far: GridField | None, reach_m: float = HORIZON_REACH_M
) -> TerrainBuild:
    """The horizon band round `terrain`, on the real heights `far` (flat without them).

    Its first vertices are the terrain's outermost ring, unchanged (`border_count` of
    them). Raises ValueError when the terrain has no outer ring or already reaches
    `reach_m`.
    """
    # Step 1: rings from the terrain's outer ring out to the reach.
    inner = terrain.outer
    if inner is None or inner.distance_m >= reach_m:
        raise ValueError("the terrain has no outer ring inside the horizon's reach")
    total = float(perimeter(terrain.hull)[-1])
    first = inner.distance_m * (HORIZON_GROWTH - 1.0)
    rings: list[Ring] = [inner]
    for offset, _ in ring_distances(first, HORIZON_GROWTH, reach_m - inner.distance_m):
        rings.append(grown_ring(terrain.hull, inner.distance_m + offset, HORIZON_SPACING_M))
    starts = np.cumsum([0] + [len(r.u) for r in rings])
    triangles = [
        starts[k + pairs[..., 0]] + pairs[..., 1]
        for k in range(len(rings) - 1)
        for pairs in [zipper(rings[k], rings[k + 1], total)]
    ]
    # Step 2: heights; the inner ring keeps the terrain's, the rest follow `far`, shifted.
    seam = terrain.positions[-len(inner.u) :]
    outside = np.vstack([r.plan for r in rings[1:]])
    xz = np.c_[outside[:, 0], -outside[:, 1]]
    heights = _horizon_heights(seam, xz, far)
    positions = np.vstack([seam, np.c_[xz[:, 0], heights, xz[:, 1]]])
    distance_m = np.concatenate([np.full(len(r.u), r.distance_m) for r in rings])
    return TerrainBuild(
        positions,
        np.vstack(triangles),
        distance_m,
        len(inner.u),
        terrain.land_cover,
        len(rings) - 1,
        terrain.hull,
        rings[-1],
    )


def _horizon_heights(seam: np.ndarray, xz: np.ndarray, far: GridField | None) -> np.ndarray:
    """Heights at kn5 points `xz`: `far`, shifted to meet the `seam` points; else flat."""
    if far is None:
        return np.full(len(xz), float(np.median(seam[:, 1])))
    offset = float(np.median(seam[:, 1] - far.bilinear(seam[:, 0], seam[:, 2])))
    return np.asarray(far.bilinear(xz[:, 0], xz[:, 1]) + offset)


def horizon_colour(
    horizon: TerrainBuild, layer_rgb: np.ndarray, side: int = HORIZON_PX
) -> tuple[MacroFrame, np.ndarray, np.ndarray]:
    """(frame, UVs, uint8 (side, side, 4) colour map) of the horizon.

    `layer_rgb` is (4, 3): the mean colour of each layer (`cover.LAYERS` order) as the
    terrain draws it; each texel mixes them by the terrain's own mask weights.
    """
    xz = horizon.positions[:, [0, 2]]
    frame = square_frame(xz)
    weights = layer_mask(frame, horizon.hull, horizon.land_cover, side).astype(np.float64)
    weights /= np.maximum(weights.sum(axis=2, keepdims=True), 1.0)
    rgb = np.clip(np.rint(weights @ np.asarray(layer_rgb, dtype=np.float64)), 0, 255)
    alpha = np.full((side, side, 1), 255.0)
    colour = np.concatenate([rgb, alpha], axis=2).astype(np.uint8)
    return frame, frame.uv(xz[:, 0], xz[:, 1]), colour


def horizon_material(editor: Material | None) -> Material:
    """The horizon's `ksPerPixel` material, lit as the editor's ground when it is known."""
    properties = dict(HORIZON_PROPERTIES)
    if editor is not None:
        for name in ("ksAmbient", "ksDiffuse"):
            properties[name] = editor.properties.get(name, properties[name])
    return Material(
        HORIZON_MATERIAL,
        HORIZON_SHADER,
        0,
        False,
        0,
        properties,
        {"txDiffuse": HORIZON_TEXTURE},
        sampler_slots={"txDiffuse": 0},
    )


def layer_colours(pack: StylePack, editor_rgb: np.ndarray, macro_rgb: np.ndarray) -> np.ndarray:
    """(4, 3) mean colour of each layer as the terrain draws it, 0..255.

    The editor's layer is `editor_rgb` (its ground texture's mean); the land layers are
    the pack textures' means. Each is tinted by the macro colour's mean `macro_rgb`,
    as the multilayer shader multiplies them.
    """
    rows = [np.asarray(editor_rgb, dtype=np.float64)]
    rows += [mean_rgb(pack.textures[layer].data) for layer in LAYERS[1:]]
    return np.asarray(np.vstack(rows) * np.asarray(macro_rgb, dtype=np.float64) / 255.0)


def mean_rgb(dds: bytes) -> np.ndarray:
    """(3,) mean colour of a DDS texture's top level, 0..255."""
    return np.asarray(decode_dds(dds)[0][:, :, :3].reshape(-1, 3).mean(axis=0))
