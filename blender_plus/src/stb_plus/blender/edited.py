"""Bake and export from an edited `.blend`: phases 4 and 5 without building again (TP-FR-37).

A build saves what it was made from in the scene (`write_record`). Bake and export opens
that scene as the person left it, finds the same inputs (`options_from_scene`), reads the
scene's own inputs, makes the plan again, reads the kerbs and barriers back from their
objects (`adopt`), and runs the bakes and the export (`steps.edited_steps`). The hand
edits in the protected collection are applied as the models become Game, so they reach
the kn5; nothing is generated again, so everything else the person did in the scene stays.
"""

from __future__ import annotations

from pathlib import Path
from typing import TYPE_CHECKING

import bpy
import numpy as np

from stb_plus.bake import document_sun
from stb_plus.blender import edge_step, overrides, terrain, terrain_inputs
from stb_plus.blender.bake import AO_IMAGE
from stb_plus.blender.pipeline import BuildOptions
from stb_plus.blender.wear_inputs import read_racing_line
from stb_plus.panel import (
    RECORD_PROPERTY,
    BuildInputs,
    BuildRecord,
    RecordError,
    missing_inputs,
    moved,
    parse_record,
    record_json,
)
from stb_plus.source import source_scene

if TYPE_CHECKING:
    from stb_plus.blender.steps import BuildState


def write_record(options: BuildOptions) -> None:
    """Saves what `options` built from in the open scene, for Bake and export to find."""
    inputs = BuildInputs(options.document, options.package, options.output, options.terrain)
    record = BuildRecord(inputs, options.choices, options.bake)
    bpy.context.scene[RECORD_PROPERTY] = record_json(record)


def options_from_scene(document: Path | None = None, package: Path | None = None) -> BuildOptions:
    """Bake-and-export options for the open `.blend`, from the record its build left.

    `document` and `package` replace the recorded ones (a file opened on another
    machine). Raises RecordError when the file was never built or its inputs are gone.
    """
    text = bpy.context.scene.get(RECORD_PROPERTY)
    if text is None:
        raise RecordError("this file has no build record: build it first, then edit it")
    record = moved(parse_record(str(text)), document, package)
    # why: the file may have been moved or renamed since; the package goes beside it.
    where = Path(bpy.data.filepath) if bpy.data.filepath else record.inputs.output
    inputs = BuildInputs(
        record.inputs.document, record.inputs.package, where, record.inputs.terrain
    )
    missing = missing_inputs(inputs)
    if missing:
        raise RecordError(" ".join(missing))
    return BuildOptions(
        inputs.document, inputs.package, inputs.output, bake=record.bake,
        terrain=inputs.terrain, choices=record.choices, from_blend=True,
    )  # fmt: skip


def read_inputs(state: BuildState) -> None:
    """The scene's own inputs and hand edits, read where a build imported them."""
    values = state.values
    scene = source_scene(values["document"], state.options.document.parent)
    values["source_summary"] = scene.summary()
    values["sun"] = document_sun(values["document"]).as_dict()
    values["scene_terrain"] = terrain_inputs.read_terrain()
    values["scene_racing"] = read_racing_line()
    values["overrides"], values["override_problems"] = overrides.capture()


def adopt(state: BuildState) -> None:
    """The edited scene's objects as the build's own: edges in the plan, object lists.

    Raises LookupError when a road chunk the plan expects is gone from the scene.
    """
    values = state.values
    plan = values["plan"]
    edge_step.read_back(values)
    # why: the bake step reads these lists, which a full build keeps from making them.
    named = bpy.data.objects
    gone = [data.name for data in plan.road if data.name not in named]
    if gone:
        raise LookupError(f"road chunks missing from the scene: {gone}")
    values["road"] = [named[data.name] for data in plan.road]
    values["physics"] = [obj for obj in named if obj.get("stb_role") == "physics"]
    found = bpy.data.collections.get(terrain.COLLECTION)
    values["terrain"] = list(found.objects) if found is not None else []
    _whiten_ao()


def _whiten_ao() -> None:
    """Resets the road's AO image to white, so the new bake does not draw over the old.

    The bake keeps texels no face covers (`use_clear` is off), so an earlier run's would stay.
    """
    image = bpy.data.images.get(AO_IMAGE)
    if image is not None:
        image.pixels.foreach_set(np.ones(len(image.pixels), dtype=np.float32))
