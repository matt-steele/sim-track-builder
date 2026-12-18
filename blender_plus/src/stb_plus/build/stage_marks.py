"""Stage: the editor's MARKS meshes the painted lines replace are hidden."""

from __future__ import annotations

from stb_plus.build.kn5_export import PolishedModel
from stb_plus.build.kn5_marks import with_marks
from stb_plus.build.stages import StageContext, model_stage


@model_stage("marks", order=20)
def marks_stage(
    models: list[PolishedModel], context: StageContext
) -> tuple[list[PolishedModel], dict[str, bytes]]:
    """`models` with the plan's MARKS split applied; no licence files."""
    return with_marks(models, context.plan.marks), {}
