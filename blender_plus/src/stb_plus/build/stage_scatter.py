"""Stage: the merged rocks, shrubs and grass join the kn5."""

from __future__ import annotations

from stb_plus.build.kn5_export import PolishedModel
from stb_plus.build.kn5_scatter import scatter_licences, with_scatter
from stb_plus.build.stages import StageContext, model_stage


@model_stage("scatter", order=40)
def scatter_stage(
    models: list[PolishedModel], context: StageContext
) -> tuple[list[PolishedModel], dict[str, bytes]]:
    """`models` with the plan's scatter, and its pack's licence."""
    scatter = context.plan.scatter
    return with_scatter(models, scatter), scatter_licences(scatter)
