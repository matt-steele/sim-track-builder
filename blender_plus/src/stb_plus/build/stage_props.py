"""Stage: the placed trackside props join the kn5."""

from __future__ import annotations

from stb_plus.build.kn5_export import PolishedModel
from stb_plus.build.kn5_props import with_props
from stb_plus.build.props_look import props_look
from stb_plus.build.stages import StageContext, model_stage


@model_stage("props", order=70)
def props_stage(
    models: list[PolishedModel], context: StageContext
) -> tuple[list[PolishedModel], dict[str, bytes]]:
    """`models` with the plan's props, and the licences of the packs they draw from."""
    props = context.plan.props
    look = props_look(props) if props and props.meshes else None
    return with_props(models, props, look), (look.licences if look else {})
