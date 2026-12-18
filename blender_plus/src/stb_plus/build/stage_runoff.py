"""Stage: the run-off and service-road copies join the kn5."""

from __future__ import annotations

from stb_plus.build.kn5_export import PolishedModel
from stb_plus.build.kn5_runoff import with_runoff
from stb_plus.build.road_look import LICENCE_FOLDER
from stb_plus.build.stages import StageContext, model_stage


@model_stage("runoff", order=60)
def runoff_stage(
    models: list[PolishedModel], context: StageContext
) -> tuple[list[PolishedModel], dict[str, bytes]]:
    """`models` with the plan's run-off copies, and their packs' licences."""
    runoff = context.plan.runoff
    return with_runoff(models, runoff), runoff.licence_files(LICENCE_FOLDER) if runoff else {}
