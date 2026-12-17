"""Stage: every mesh the export hides has its render flags cleared."""

from __future__ import annotations

from dataclasses import replace

from stb_plus.build.kn5_export import PolishedModel, hide_meshes
from stb_plus.build.stages import StageContext, model_stage


@model_stage("hidden", order=30)
def hidden_stage(
    models: list[PolishedModel], context: StageContext
) -> tuple[list[PolishedModel], dict[str, bytes]]:
    """`models` with the named meshes hidden (already hidden ones stay so)."""
    names = context.hidden
    return [replace(m, kn5=replace(m.kn5, root=hide_meshes(m.kn5.root, names))) for m in models], {}
