"""Stage: the ground beyond the editor's joins the kn5."""

from __future__ import annotations

from stb_plus.build.kn5_export import PolishedModel
from stb_plus.build.kn5_terrain import with_terrain
from stb_plus.build.stages import StageContext, model_stage
from stb_plus.build.terrain_plan import terrain_licences


@model_stage("terrain", order=50)
def terrain_stage(
    models: list[PolishedModel], context: StageContext
) -> tuple[list[PolishedModel], dict[str, bytes]]:
    """`models` with the plan's terrain, and its pack's licence."""
    terrain = context.plan.terrain
    return with_terrain(models, terrain), terrain_licences(terrain)
