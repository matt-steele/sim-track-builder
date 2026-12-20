"""The `.stbg` handoff held to the same performance budget as the kn5 package.

The kn5 models already carry the preset's LODs and the auto-reduce cuts (`build.reduce`),
but the handoff draws the scatter from instance sets, not from those models' merged
meshes, so a group the cuts removed from the models would still ship as instances. This
module closes that gap: it drops the instance sets of every group the models lost, cuts
further (least noticeable kind first, the kn5's `DROP_ORDER`) while the handoff itself is
over the track budget, and measures the finished handoff for the report.
"""

from __future__ import annotations

from dataclasses import replace
from typing import Any

import numpy as np

from stb_plus.budgets import PackageCost, budget_problems, budget_report, kn5_cost
from stb_plus.build.reduce import DROP_ORDER, Reduction, counts, fits
from stb_plus.build.reduce_kn5 import compact_materials, drop_group
from stb_plus.core import Kn5
from stb_plus.presets import Preset
from stb_plus.scatter import FAR_SUFFIX, ScatterBuild, group_name
from stb_plus.stbg.scatter import scatter_groups

TEXTURE_DIR = "textures/"
"""Folder of the handoff's texture files, whose bytes are the handoff's texture cost."""


def carried_kinds(scatter: ScatterBuild | None) -> list[str]:
    """The kinds with at least one instance, in rule order (empty for no placed layer)."""
    if scatter is None or scatter.layer is None:
        return []
    return [s.kind for s in scatter.layer.sets if s.count > 0]


def without_kinds(scatter: ScatterBuild, kinds: set[str]) -> ScatterBuild:
    """`scatter` with the instance sets of `kinds` emptied (a kind is kept, with no instances).

    The rule order and the species list stay as they were, as `PlacementLayer` promises.
    """
    layer = scatter.layer
    if layer is None or not kinds:
        return scatter
    emptied = []
    for instances in layer.sets:
        if instances.kind not in kinds:
            emptied.append(instances)
            continue
        # why: an all-False mask keeps no instance, and every array stays the same shape.
        keep = np.zeros(instances.count, dtype=bool)
        placement = replace(
            instances.placement,
            positions=instances.placement.positions[keep],
            yaw=instances.placement.yaw[keep],
            scale=instances.placement.scale[keep],
            variant=instances.placement.variant[keep],
            chunk=instances.placement.chunk[keep],
        )
        emptied.append(replace(instances, placement=placement))
    counts_left = {k: (0 if k in kinds else n) for k, n in scatter.counts.items()}
    return replace(scatter, layer=replace(layer, sets=tuple(emptied)), counts=counts_left)


def lost_kinds(scatter: ScatterBuild | None, models: list[tuple[str, Kn5]]) -> set[str]:
    """Kinds whose merged kn5 group is gone from `models`: the auto-reduce removed them."""
    present = {top.name for _, kn5 in models for top in kn5.root.children}
    return {k for k in carried_kinds(scatter) if group_name(k) not in present}


def scatter_load(scatter: ScatterBuild | None) -> tuple[int, int, int]:
    """(triangles, draw calls, materials) the scatter's instances draw.

    One draw call per species (a kind's used shape variant, as `scatter_parts` makes
    them) and one material per distinct rule texture.
    """
    if scatter is None or scatter.layer is None:
        return 0, 0, 0
    triangles = calls = 0
    textures: set[str] = set()
    for instances in scatter.layer.sets:
        if instances.count == 0:
            continue
        rule = instances.placement.rule
        shapes = scatter.pack.shapes(rule)
        textures.add(rule.texture)
        for variant in (int(v) for v in instances.placement.variant):
            triangles += len(shapes[variant % len(shapes)].triangles)
        calls += len({int(v) for v in instances.placement.variant})
    return triangles, calls, len(textures)


def static_cost(models: list[tuple[str, Kn5]], scatter: ScatterBuild | None) -> PackageCost:
    """The draw cost of `models` as the handoff keeps them: without the scatter groups."""
    skipped = scatter_groups(scatter)
    kept = []
    for file, kn5 in models:
        trimmed = kn5
        for group in skipped:
            trimmed = drop_group(trimmed, group)
        kept.append((file, compact_materials(trimmed)))
    # The handoff writes no kn5, so there is no kn5 size to count.
    return kn5_cost(kept, measure_size=False)


def handoff_cost(static: PackageCost, scatter: ScatterBuild | None) -> PackageCost:
    """`static` plus what the scatter's instances draw (materials counted per texture)."""
    triangles, calls, materials = scatter_load(scatter)
    return replace(
        static,
        drawn_triangles=static.drawn_triangles + triangles,
        draw_calls=static.draw_calls + calls,
        materials=static.materials + materials,
    )


def fit_scatter(
    scatter: ScatterBuild | None, models: list[tuple[str, Kn5]], preset: Preset
) -> tuple[ScatterBuild | None, tuple[Reduction, ...]]:
    """The scatter the handoff carries, and the cuts made to bring it within the track budget.

    Step 1 drops the kinds whose group the kn5 cuts removed (parity). Step 2 drops more
    kinds, least noticeable first, while the handoff is still over its draw calls,
    materials or triangles. A handoff that still does not fit keeps its budget problems.
    """
    if scatter is None or scatter.layer is None:
        return scatter, ()
    static, limits, made = static_cost(models, scatter), preset.track_budgets, []
    # Step 1: what the kn5 cuts removed.
    gone = lost_kinds(scatter, models)
    if gone:
        before, scatter = handoff_cost(static, scatter), without_kinds(scatter, gone)
        after = handoff_cost(static, scatter)
        made.append(Reduction("drop lost scatter", f"left out {sorted(gone)} (cut from the kn5)",
                              counts(before), counts(after)))  # fmt: skip
    # Step 2: further cuts while the handoff itself is over.
    for group in DROP_ORDER:
        cost = handoff_cost(static, scatter)
        if fits(cost, limits):
            break
        kind = group.removeprefix(group_name("")).removesuffix(FAR_SUFFIX)
        if group != group_name(kind) or kind not in carried_kinds(scatter):
            continue
        scatter = without_kinds(scatter, {kind})
        after = handoff_cost(static, scatter)
        made.append(Reduction(f"drop {group}", f"left out the {kind} instances",
                              counts(cost), counts(after)))  # fmt: skip
    return scatter, tuple(made)


def handoff_report(
    document: dict[str, Any],
    files: dict[str, bytes],
    cost: PackageCost,
    preset: Preset,
) -> dict[str, Any]:
    """The finished handoff's cost against `preset`'s track budget, as the report entry.

    `cost` is `handoff_cost`'s estimate. Materials and texture bytes are the handoff's own
    (its material table and texture files).
    """
    cost = replace(
        cost,
        materials=len(document["materials"]) or cost.materials,
        texture_bytes=sum(len(d) for p, d in files.items() if p.startswith(TEXTURE_DIR)),
    )
    problems = [f"stbg {p}" for p in budget_problems(cost, preset)]
    return budget_report(cost, preset) | {"problems": problems}


def budget_entry(
    document: dict[str, Any],
    files: dict[str, bytes],
    built_from: tuple[list[tuple[str, Kn5]], ScatterBuild | None, Preset | None],
    reduced: tuple[Reduction, ...],
) -> dict[str, Any]:
    """The report entry of a finished handoff: its budget row and the cuts (empty: no preset).

    `built_from` is the models, the scatter the handoff carries and the preset it is held to.
    """
    models, scatter, preset = built_from
    if preset is None:
        return {}
    cost = handoff_cost(static_cost(models, scatter), scatter)
    entry = handoff_report(document, files, cost, preset)
    return entry | {"reduced": [cut.as_dict() for cut in reduced]}
