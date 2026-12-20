"""Automatic reduction of an export that is over its track budget (auto-reduce).

An export over what its preset (or the track's overrides) allows the track, which is the
budget less the cars' reserve (`Preset.track_budgets`), is cut down until it fits instead
of failing. The counts that cause intermittent stutter come first: draw calls, then
materials, then far detail (LOD distances), and only then whole groups of dressing,
least noticeable first. Each cut is recorded as a `Reduction`, so the export report says
what was changed and what it saved. A track that still does not fit after every cut keeps
its budget problems (nothing here hides an overrun).
"""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass, replace
from functools import partial
from typing import Any

from stb_plus.budgets import PackageCost, kn5_cost
from stb_plus.build.kn5_export import PolishedModel
from stb_plus.build.reduce_kn5 import (
    LOD_SQUEEZE,
    compact_materials,
    drop_group,
    merge_meshes,
    tighten_lods,
)
from stb_plus.core import Kn5
from stb_plus.presets import Budgets, Preset

COUNTS = (
    ("drawCalls", "draw_calls"),
    ("materials", "materials"),
    ("drawnTriangles", "drawn_triangles"),
)
"""The counts a cut can lower: report name and the `PackageCost` / `Budgets` attribute."""
DROP_ORDER = (
    "polish_scatter_decal",
    "polish_scatter_grass",
    "polish_scatter_understory",
    "polish_scatter_shrub",
    "polish_props_lod1",
    "polish_structures_lod1",
    "polish_scatter_tree_lod1",
    "polish_scatter_rock",
    "polish_scatter_boulder",
    "polish_scatter_tree",
    "polish_props",
)
"""Groups removed one at a time, least noticeable first, when nothing gentler is left.
The road, terrain, edges, marks, run-off and structures are never removed."""


@dataclass(frozen=True)
class Reduction:
    """One cut an export made to fit: what it did and the counts before and after."""

    step: str
    """Short name: `merge materials`, `merge meshes`, `tighten LODs` or `drop <group>`."""
    note: str
    """What changed, in a sentence for the report."""
    before: dict[str, int]
    after: dict[str, int]

    def as_dict(self) -> dict[str, Any]:
        """The cut as JSON-ready values."""
        return {"step": self.step, "note": self.note, "before": self.before, "after": self.after}


def counts(cost: PackageCost) -> dict[str, int]:
    """The reducible counts of `cost` by report name."""
    return {name: getattr(cost, key) for name, key in COUNTS}


def fits(cost: PackageCost, limits: Budgets) -> bool:
    """True when `cost` is within `limits` on every count a cut can lower."""
    return all(getattr(cost, key) <= getattr(limits, key) for _, key in COUNTS)


def _cost(models: list[PolishedModel]) -> PackageCost:
    """The draw cost of the models together."""
    return kn5_cost(((m.file, m.kn5) for m in models), measure_size=False)


def _apply(models: list[PolishedModel], cut: Callable[[Kn5], Kn5]) -> list[PolishedModel]:
    """`models` with `cut` applied to every kn5."""
    return [replace(model, kn5=cut(model.kn5)) for model in models]


def _without_group(kn5: Kn5, group: str) -> Kn5:
    """`kn5` without `group`, and without the materials only that group used."""
    return compact_materials(drop_group(kn5, group))


def _gentle_cuts() -> list[tuple[str, str, Callable[[Kn5], Kn5], bool]]:
    """(step, note, cut, always) of the cuts that remove nothing from the picture.

    `always` marks a cut worth reporting even when no count moved (the LOD cut).
    """
    return [
        ("merge materials", "shared identical materials and dropped unused ones",
         compact_materials, False),
        ("merge meshes", "joined neighbouring meshes that share a material and LOD distance",
         merge_meshes, False),
        ("tighten LODs", f"LOD distances x{LOD_SQUEEZE} for stutter, not the budget",
         tighten_lods, True),
    ]  # fmt: skip


def reduce_to_fit(
    models: list[PolishedModel], preset: Preset
) -> tuple[list[PolishedModel], tuple[Reduction, ...]]:
    """`models` cut down to the preset's track budget, and the cuts made (none when it fits)."""
    # Step 1: nothing to do when the models already fit.
    limits = preset.track_budgets
    cost = _cost(models)
    made: list[Reduction] = []
    # Step 2: the gentle cuts in order, each only while the models are still over.
    for step, note, cut, always in _gentle_cuts():
        if fits(cost, limits):
            break
        trial = _apply(models, cut)
        after = _cost(trial)
        if always or counts(after) != counts(cost):
            made.append(Reduction(step, note, counts(cost), counts(after)))
        models, cost = trial, after
    # Step 3: whole groups, least noticeable first, until it fits or none is left.
    for group in DROP_ORDER:
        if fits(cost, limits):
            break
        trial = _apply(models, partial(_without_group, group=group))
        after = _cost(trial)
        if counts(after) != counts(cost):
            note = f"removed the {group} group"
            made.append(Reduction(f"drop {group}", note, counts(cost), counts(after)))
            models, cost = trial, after
    return models, tuple(made)
