"""The rubber read back from a track's wear masks: does it go where the load goes (T-125).

The rubber layer's rules are tested on synthetic laps (`wear_layers`); this reads the
rubber a whole track's masks really hold, row by row along the lap, and reports:

- `outsideShare`: of the rows in hard corners, the share whose heaviest rubber lies on
  the outside of the racing line (where the loaded outside wheels run);
- `cornerPeak`, `brakingPeak` and `cruisePeak`: the mean heaviest rubber across the
  road in hard corners, in braking zones and where the cars only cruise.

The report (in the export's `wear`, beside what drove the rubber) never fails a build;
`tests/test_build_wear_check.py` holds the fixtures to it.
"""

from __future__ import annotations

from typing import Any

import numpy as np

from stb_plus.build.road import RoadGrid
from stb_plus.build.road_atlas import RoadAtlas, chunk_extents
from stb_plus.build.wear_track import WearTrack
from stb_plus.surface import RoadLayers, mask_channel

HARD_CORNER_G = 1.0
"""Cornering g from which a row counts as a hard corner."""
CRUISE_G = 0.3
"""Below this cornering g, with no braking, a row counts as cruising."""
BRAKING_ZONE = 0.5
"""Blurred braking power (as the rubber reads it) from which a row is in a braking zone."""
BYTE = 255.0
"""The largest byte value."""


def row_rubber(grid: RoadGrid, atlas: RoadAtlas, layers: RoadLayers, track: WearTrack) -> list[Any]:
    """(track row index, x across the road in metres, rubber) for every track row in a strip."""
    image, channel = mask_channel("rubber")
    rubber = layers.images[image][..., channel]
    texel = layers.texel_m
    rows = []
    for strip, (_, _, start) in zip(atlas.strips, chunk_extents(grid), strict=True):
        inside = np.flatnonzero((track.s >= start) & (track.s < start + strip.length_m))
        first = int(strip.x0 / texel)
        last = min(layers.side, int(np.ceil((strip.x0 + strip.width_m) / texel)))
        x = (np.arange(first, last) + 0.5) * texel - strip.x0
        for index in inside:
            texel_row = min(layers.side - 1, int((strip.y0 + track.s[index] - start) / texel))
            values = rubber[texel_row, first:last] / BYTE
            on_road = x <= track.width[index]
            rows.append((int(index), x[on_road], values[on_road]))
    return rows


def rubber_report(
    grid: RoadGrid, atlas: RoadAtlas, layers: RoadLayers, track: WearTrack
) -> dict[str, Any]:
    """The rubber findings of the module note; rates are None where no row qualifies."""
    peaks: dict[str, list[float]] = {"corner": [], "braking": [], "cruise": []}
    outside: list[bool] = []
    zone = track.braking_zone()
    for index, x, values in row_rubber(grid, atlas, layers, track):
        if not values.size:
            continue
        peak = float(values.max())
        cornering = track.cornering_g[index]
        if cornering >= HARD_CORNER_G:
            peaks["corner"].append(peak)
            # The outside of a left turn (turn +1) is to the right, at smaller x.
            heaviest = float(x[int(np.argmax(values))])
            outside.append((heaviest - track.line[index]) * track.turn[index] < 0)
        elif zone[index] >= BRAKING_ZONE:
            peaks["braking"].append(peak)
        elif cornering < CRUISE_G:
            peaks["cruise"].append(peak)
    report: dict[str, Any] = {"hardCornerRows": len(outside)}
    report["outsideShare"] = _mean(outside)
    for name, values in peaks.items():
        report[f"{name}Peak"] = _mean(values)
    return report


def _mean(values: list[Any]) -> float | None:
    """The mean of `values` to three places, or None for none."""
    return round(float(np.mean(values)), 3) if values else None
