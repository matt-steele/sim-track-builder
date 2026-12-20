"""A package's draw cost against a preset's budgets: each overrun is a build failure (FR-17).

The budgets are the preset's, less the car reserve it holds back (`Preset.track_budgets`).
They come from the preset file and are placeholders until a reference GPU is
chosen (NFR-8); a failure message says which preset and which budget, so the fix
(a cheaper build, or a measured budget) is clear.
"""

from __future__ import annotations

from typing import Any

from stb_plus.budgets.measure import PackageCost
from stb_plus.presets import Budgets, Preset

MIB = 1024 * 1024
"""Bytes in a mebibyte, for texture messages."""
LIMITS = (
    ("drawnTriangles", "drawn_triangles"),
    ("drawCalls", "draw_calls"),
    ("materials", "materials"),
    ("textureBytes", "texture_bytes"),
    ("meshVertices", "mesh_vertices"),
    ("kn5Bytes", "kn5_bytes"),
    ("roadTextureBytes", "road_texture_bytes"),
)
BYTE_LIMITS = frozenset({"textureBytes", "kn5Bytes", "roadTextureBytes"})
"""The budgets counted in bytes, which a message shows in MiB."""
"""Each budget's report name and the attribute both `PackageCost` and `Budgets` carry."""


def budget_rows(cost: PackageCost, budgets: Budgets) -> list[tuple[str, int, int]]:
    """(report name, cost, budget) for every budget, in the order of `LIMITS`."""
    return [(name, getattr(cost, key), getattr(budgets, key)) for name, key in LIMITS]


def budget_problems(cost: PackageCost, preset: Preset) -> list[str]:
    """One message per budget of `preset` that `cost` goes over (empty when within all)."""
    problems = []
    for name, used, limit in budget_rows(cost, preset.track_budgets):
        if used <= limit:
            continue
        # Texture bytes read better in MiB; the largest mesh is named so it can be found.
        shown = f"{used:,} over {limit:,}"
        if name in BYTE_LIMITS:
            shown = f"{used / MIB:.1f} MiB over {limit / MIB:.0f} MiB"
        where = f" ({cost.largest_mesh})" if name == "meshVertices" else ""
        problems.append(f"budget {name}: {shown}{where} in the {preset.name} preset")
    return problems


def budget_report(cost: PackageCost, preset: Preset) -> dict[str, Any]:
    """The cost and the budgets as JSON-ready values, for the export report."""
    rows = budget_rows(cost, preset.track_budgets)
    return {
        "preset": preset.name,
        "rows": {name: {"used": used, "budget": limit} for name, used, limit in rows},
        "largestMesh": cost.largest_mesh,
        "passed": all(used <= limit for _, used, limit in rows),
    }
