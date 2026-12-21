"""Stage: the editor's barriers get their polished materials."""

from __future__ import annotations

from stb_plus.build.edge_look import default_edge_look, edge_licence_files
from stb_plus.build.kn5_barriers import with_polished_barriers
from stb_plus.build.kn5_export import PolishedModel
from stb_plus.build.stages import StageContext, model_stage


@model_stage("barriers", order=15)
def barriers_stage(
    models: list[PolishedModel], context: StageContext
) -> tuple[list[PolishedModel], dict[str, bytes]]:
    """`models` with galvanised steel, urethane and rubber on the editor's barrier meshes.

    The steel and rubber textures come from the edges pack, so its licence ships when
    any barrier mesh was polished.
    """
    del context  # why: the meshes and their materials are in the models themselves
    look = default_edge_look()
    polished = with_polished_barriers(models, look)
    changed = any(new is not old for new, old in zip(polished, models, strict=True))
    return polished, edge_licence_files(look) if changed else {}
