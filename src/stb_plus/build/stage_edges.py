"""Stage: the kerbs and barriers join the kn5."""

from __future__ import annotations

from stb_plus.build.kn5_edges import with_edges
from stb_plus.build.kn5_export import PolishedModel
from stb_plus.build.stages import StageContext, model_stage


@model_stage("edges", order=10)
def edges_stage(
    models: list[PolishedModel], context: StageContext
) -> tuple[list[PolishedModel], dict[str, bytes]]:
    """`models` with the plan's kerbs and barriers, and their pack licences."""
    edges = context.plan.edges
    if edges is None:
        return with_edges(models, [], ()), {}
    return with_edges(models, edges.meshes, edges.hidden, edges.look), edges.licence_files()
