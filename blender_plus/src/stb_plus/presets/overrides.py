"""A track's own performance choice: the preset it names and the numbers it overrides.

The editor saves both in the document's `meta.details` (`performancePreset` and
`performanceOverrides`, free-form there, so the schema is unchanged). An explicit
`--preset` or panel pick beats the saved name; the overrides always apply. The values
are untrusted input and are checked here as the editor checks them.

An override of the triangle, draw call or material count is the sim's whole cap for
that count: the preset's car reserve is still taken from it (`Preset.track_budgets`).
The scatter density replaces the preset's, and the LOD scale multiplies every LOD
distance (a distance of 0, always drawn, stays 0).
"""

from __future__ import annotations

from dataclasses import dataclass, replace
from typing import Any

from stb_plus.presets.config import Preset, PresetError, PresetSet

PRESET_KEY = "performancePreset"
"""The details key that names the preset."""
OVERRIDES_KEY = "performanceOverrides"
"""The details key that holds the override numbers."""
PERCENT = 100
"""Scatter density and LOD scale are saved as whole percentages of this."""
RANGES = {
    "maxTriangles": (10_000, 20_000_000),
    "maxDrawCalls": (50, 20_000),
    "maxMaterials": (5, 1_000),
    "scatterDensityPct": (1, 100),
    "lodScalePct": (25, 400),
}
"""Each override's allowed whole numbers; the editor's `OVERRIDE_FIELDS` has the same."""


@dataclass(frozen=True)
class Overrides:
    """The overrides a track sets; None keeps the preset's own value."""

    max_triangles: int | None = None
    max_draw_calls: int | None = None
    max_materials: int | None = None
    scatter_density: float | None = None
    """Share of placements kept, above 0 and at most 1."""
    lod_scale: float | None = None
    """Factor on every LOD distance."""


def parse_overrides(raw: object) -> Overrides:
    """The overrides in `raw` (the saved table, or None); PresetError for a bad entry."""
    # Step 1: nothing saved means nothing overridden.
    if raw is None:
        return Overrides()
    if not isinstance(raw, dict):
        raise PresetError(f"{OVERRIDES_KEY} must be a JSON object")
    # Step 2: every entry is a known name with a whole number in its range.
    for name, value in raw.items():
        if name not in RANGES:
            raise PresetError(f"{OVERRIDES_KEY}: unknown {name}")
        low, high = RANGES[name]
        if isinstance(value, bool) or not isinstance(value, int) or not low <= value <= high:
            raise PresetError(f"{OVERRIDES_KEY}: {name} is a whole number from {low} to {high}")
    return Overrides(
        raw.get("maxTriangles"),
        raw.get("maxDrawCalls"),
        raw.get("maxMaterials"),
        _fraction(raw.get("scatterDensityPct")),
        _fraction(raw.get("lodScalePct")),
    )


def _fraction(percent: int | None) -> float | None:
    """A saved percentage as a factor (100 is 1.0); None stays None."""
    return None if percent is None else percent / PERCENT


def with_overrides(preset: Preset, overrides: Overrides) -> Preset:
    """`preset` with `overrides` applied (the same preset when none is set)."""
    # Step 1: the caps the track set replace the preset's.
    budgets = replace(
        preset.budgets,
        drawn_triangles=overrides.max_triangles or preset.budgets.drawn_triangles,
        draw_calls=overrides.max_draw_calls or preset.budgets.draw_calls,
        materials=overrides.max_materials or preset.budgets.materials,
    )
    # Step 2: the density replaces, and the LOD scale stretches or shrinks every distance.
    scale = 1.0 if overrides.lod_scale is None else overrides.lod_scale
    return replace(
        preset,
        budgets=budgets,
        scatter_density=overrides.scatter_density or preset.scatter_density,
        lod_out_m={group: metres * scale for group, metres in preset.lod_out_m.items()},
        lod_in_m={group: metres * scale for group, metres in preset.lod_in_m.items()},
    )


def resolve_preset(presets: PresetSet, document: dict[str, Any], chosen: str | None) -> Preset:
    """The preset a build uses: `chosen`, else the document's saved one, else the default.

    The document's overrides apply to whichever preset it is. Raises PresetError for an
    unknown name or a bad override.
    """
    # Step 1: the saved choice, read from `meta.details` (absent in older documents).
    meta = document.get("meta")
    details = meta.get("details") if isinstance(meta, dict) else None
    saved = details if isinstance(details, dict) else {}
    name = chosen or saved.get(PRESET_KEY) or None
    # Step 2: the named preset with the track's overrides on it.
    preset = presets.get(name)
    overrides = parse_overrides(saved.get(OVERRIDES_KEY))
    _check_reserve(preset, overrides)
    return with_overrides(preset, overrides)


def _check_reserve(preset: Preset, overrides: Overrides) -> None:
    """Raises PresetError for a cap that the preset's car reserve would swallow whole."""
    reserve = preset.car_reserve
    for label, cap, held in (
        ("maxTriangles", overrides.max_triangles, reserve.drawn_triangles),
        ("maxDrawCalls", overrides.max_draw_calls, reserve.draw_calls),
        ("maxMaterials", overrides.max_materials, reserve.materials),
    ):
        if cap is not None and cap <= held:
            raise PresetError(
                f"{OVERRIDES_KEY}: {label} {cap:,} leaves nothing for the track: the "
                f"{preset.name} preset holds back {held:,} for the cars of a full grid"
            )
