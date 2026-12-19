"""Stage: the ground decals join the kn5, after the props."""

from __future__ import annotations

from stb_plus.build.kn5_export import PolishedModel
from stb_plus.build.kn5_scatter import scatter_licences, with_scatter
from stb_plus.build.stages import StageContext, model_stage


@model_stage("decals", order=80)
def decals_stage(
    models: list[PolishedModel], context: StageContext
) -> tuple[list[PolishedModel], dict[str, bytes]]:
    """`models` with the plan's decals (drawn like scatter), and their pack's licence."""
    decals = context.plan.decals
    return with_scatter(models, decals), scatter_licences(decals)
