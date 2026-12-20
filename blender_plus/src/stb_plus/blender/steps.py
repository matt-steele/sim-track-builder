"""The Blender build as named steps: what the headless build and the panel both run.

`run` (the headless build, `scripts/blender/build.sh`) runs every step in a loop;
the panel (`addon.py`) runs one step per timer tick so the viewport fills as it goes.
Steps: read the export, empty the scene, import every document input into the STB
source collection and read the terrain's inputs back from it, plan (outside-Blender
logic, with the person's choices and the scene's terrain inputs), the road and the
editor's meshes, kerbs and barriers, terrain, run-off, scatter, props,
the bakes (road AO and slots, terrain slots, high-to-low normal maps), read the
scatter back from its Geometry Nodes objects, compose the
finished kn5 models and realise them in
the Game collection, save, reopen and check (reading Game back), then write the
polished AC package beside the `.blend` from that Game collection and check it. Like
the `.blend`, the package folder is replaced on every run.
"""

from __future__ import annotations

import json
import time
from dataclasses import asdict, dataclass, field, replace
from typing import Any

import bpy

from stb_plus.bake import document_sun, models_with_normals
from stb_plus.blender import (
    decals,
    edge_step,
    edited,
    overrides,
    props,
    runoff,
    scatter,
    terrain,
    terrain_inputs,
    track_space,
)
from stb_plus.blender.bake_scene import add_sun
from stb_plus.blender.bake_stage import bake_all, bake_limit
from stb_plus.blender.game import GAME, realise_game
from stb_plus.blender.game_read import game_models
from stb_plus.blender.pipeline import (
    BuildOptions,
    atlas_report,
    check_version,
    dressing_meshes,
    populate,
    verify,
)
from stb_plus.blender.scatter_read import read_scatter
from stb_plus.blender.source import add_source
from stb_plus.blender.wear_inputs import read_racing_line
from stb_plus.build import (
    BuildPlan,
    LineFrames,
    check_choices,
    compose_package,
    planned,
    racing_line_frames,
    racing_loads,
    remove_earlier_export,
    road_atlas,
    road_look,
    scene_terrain_sources,
    shown_visuals,
    surface_keys,
    terrain_report,
    write_package,
)
from stb_plus.build.choices import preset_for
from stb_plus.core import load_package, open_source
from stb_plus.ingest import read_artefact
from stb_plus.overrides import apply_overrides, overridden_nodes
from stb_plus.panel import Step, StepRunner
from stb_plus.source import source_scene
from stb_plus.stbg import Extras, build_handoff, write_handoff

CLEARED = ("objects", "meshes", "materials", "images", "collections", "node_groups")
"""`bpy.data` collections emptied when the panel starts a build in the open file."""


@dataclass
class BuildState:
    """What the steps share: the options, then each step's results, then the report."""

    options: BuildOptions
    started: float = field(default_factory=time.monotonic)
    values: dict[str, Any] = field(default_factory=dict)
    """Results by name (document, source, package, plan, look, atlas, road, physics)."""
    problems: list[str] = field(default_factory=list)
    report: dict[str, Any] = field(default_factory=dict)


def _read(state: BuildState) -> None:
    """Reads the document (checking its version and the choices) and the AC package."""
    options = state.options
    document = json.loads(options.document.read_text(encoding="utf-8"))
    check_version(document)
    check_choices(options.choices)
    # why: a preset not on offer stops the build here, before the scene is emptied.
    preset_for(document, options.choices)
    source = open_source(options.package)
    # why: a bad ingest artefact stops the build here too, before the scene is emptied.
    wanted = options.terrain is not None and "terrain" not in options.choices.skip
    artefact = read_artefact(options.terrain) if wanted else None
    state.values |= {"document": document, "source": source, "package": load_package(source)}
    state.values["artefact"] = artefact


def _plan(state: BuildState) -> None:
    """The build plan with the choices applied, the road's worn look and its AO atlas.

    The terrain is planned from the scene's own inputs (`_source` read them), with the
    ingest artefact when one was given, and the wear from the scene's racing line.
    """
    options, values = state.options, state.values
    document, package = values["document"], values["package"]
    sources = None
    if "terrain" not in options.choices.skip:
        sources = scene_terrain_sources(values["scene_terrain"], values["artefact"])
    plan = planned(document, package, options.choices, sources)
    plan = replace(plan, loads=racing_loads({"racingLine": values["scene_racing"]}))
    plan = replace(plan, frames=_line_frames(plan, values["scene_racing"]))
    look = road_look(plan, values["source"])
    atlas = road_atlas(plan.grid, look.pack.textures["detail"].tile_m)
    values |= {"plan": plan, "look": look, "atlas": atlas}


def _line_frames(plan: BuildPlan, racing: dict[str, Any] | None) -> LineFrames:
    """The racing line's frames on the finished road (the centreline when there is none)."""
    points = None if plan.loads is None else plan.loads.positions
    closed = bool((racing or {}).get("closed", True))
    return racing_line_frames(points, closed, plan.grid)


def _scene(state: BuildState) -> None:
    """An empty scene: factory settings headless, or the open file emptied in the panel.

    The person's hand edits (the protected collection) are read first, from the open
    file or from the `.blend` an earlier run left, and put back once the scene is empty.
    """
    options, values = state.options, state.values
    # Step 1: the hand edits, before anything is emptied.
    if options.keep_ui:
        kept, problems = overrides.capture()
    else:
        kept, problems = overrides.capture_from(options.output)
    values |= {"overrides": kept, "override_problems": problems}
    # Step 2: the empty scene.
    if not options.keep_ui:
        bpy.ops.wm.read_factory_settings(use_empty=True)
    else:
        # why: factory settings would also reset the person's UI and unload the add-on.
        for name in CLEARED:
            bpy.data.batch_remove(list(getattr(bpy.data, name)))
    # Step 3: the edits back in the protected collection.
    overrides.restore(kept)


def _source(state: BuildState) -> None:
    """Every document input in the STB source collection, then the terrain's read back."""
    scene = source_scene(state.values["document"], state.options.document.parent)
    add_source(scene)
    state.values["source_summary"] = scene.summary()
    sun = document_sun(state.values["document"])
    add_sun(sun)
    state.values["sun"] = sun.as_dict()
    # why: read here, on Blender's thread; the plan step runs on a worker in the panel.
    state.values["scene_terrain"] = terrain_inputs.read_terrain()
    state.values["scene_racing"] = read_racing_line()


def _road(state: BuildState) -> None:
    """The road chunks with their materials, and the editor's physics and visual meshes."""
    values = state.values
    road, physics = populate(values["plan"], values["atlas"], values["look"])
    values |= {"road": road, "physics": physics}


def _terrain(state: BuildState) -> None:
    """The terrain beyond the editor's ground (nothing when the plan has none)."""
    plan, package = state.values["plan"], state.values["package"]
    state.values["terrain"] = terrain.add_terrain(plan, package)


def _runoff(state: BuildState) -> None:
    """The run-off surfaces and service roads, hiding the physics they draw for."""
    runoff.add_runoff(state.values["plan"])


def _scatter_read(state: BuildState) -> None:
    """The plan's scatter as the scene's Geometry Nodes objects hold it (`scatter_read`)."""
    state.values["plan"] = read_scatter(state.values["plan"])


def _compose(state: BuildState) -> None:
    """The package's finished kn5 models, with the road's final look kept in the plan.

    Baked normal maps (`bake_stage`) go to their kn5 materials' `txNormal`; the report
    names the materials served.
    """
    values = state.values
    values["plan"] = replace(values["plan"], look=values["look"])
    composed = compose_package(values["plan"], values["package"], values["source"])
    maps = values.get("normals", {})
    if maps:
        pairs = [(model.file, model.kn5) for model in composed.models]
        limit = bake_limit(values)
        models, values["bake"]["normalsInKn5"] = models_with_normals(pairs, maps, limit)
        composed = composed.with_models(models)
    values["composed"] = composed


def _game(state: BuildState) -> None:
    """The finished models, with the hand edits applied, realised in the Game collection.

    The package is written from Game, so an override reaches the kn5 here: it replaces
    its node's generated mesh before the models become scene objects.
    """
    values = state.values
    models = [(model.file, model.kn5) for model in values["composed"].models]
    applied = apply_overrides(models, values.get("overrides", []), surface_keys(values["package"]))
    values["override_report"] = applied.as_dict()
    values["override_problems"] = [*values.get("override_problems", []), *applied.problems]
    realise_game(applied.models, surface_keys(values["package"]))


def _save(state: BuildState) -> None:
    """Saves the `.blend`."""
    options = state.options
    output = options.output
    output.parent.mkdir(parents=True, exist_ok=True)
    # why: Bake and export finds the build's inputs again from the saved scene.
    edited.write_record(options)
    bpy.ops.wm.save_as_mainfile(filepath=str(output))


def _check(state: BuildState) -> None:
    """Reopens the saved file, checks the physics, road and dressing, and reads Game back."""
    state.problems = verify(state.options.output, state.values["plan"], state.options.bake)
    # why: read here, on Blender's thread; the export step runs on a worker in the panel.
    state.values["scene_models"] = game_models()


def _export(state: BuildState) -> None:
    """Writes the polished AC package beside the `.blend`, checks it, writes the report."""
    options, values = state.options, state.values
    plan, package = values["plan"], values["package"]
    # why: an earlier run's folder would make write_package refuse (exit 2 on a rerun);
    # the input package is never removed, even when it sits where the output goes.
    remove_earlier_export(options.output.parent, package.track_id, options.package)
    # The kn5 files are the reopened .blend's Game collection, not the composed models.
    composed = values["composed"].with_models(values["scene_models"])
    # why: a hand-edited node differs from the source on purpose; the check must allow it.
    composed = replace(composed, overridden=overridden_nodes(values.get("override_report", {})))
    export = write_package(composed, options.output.parent)
    # The .stbg handoff is read from the same scene models, so both outputs agree.
    stbg = None
    if options.stbg:
        handoff = build_handoff(
            composed.package,
            values["scene_models"],
            values["document"],
            Extras(plan.frames, plan.scatter, composed.preset),
        )
        stbg = write_handoff(handoff, package.track_id, options.output.parent)
    problems = [*state.problems, *values.get("override_problems", [])]
    problems += stbg["budget"].get("problems", []) if stbg else []
    state.report = {
        "output": options.output.name,
        "aoAtlas": atlas_report(values["atlas"], values["look"]),
        "trackId": values["document"]["meta"]["trackId"],
        "roadChunks": len(plan.road),
        "physicsMeshes": len(plan.physics),
        "visualMeshes": len(shown_visuals(plan)),
        **dressing_meshes(plan),
        "conform": asdict(plan.conform)
        | {"passed": plan.conform.passed, "problems": plan.conform.problems},
        "kn5From": GAME,
        "bake": values.get("bake", {}),
        "sun": values["sun"],
        "export": export.as_dict(),
        "stbg": stbg,
        "terrain": terrain_report(plan.terrain, export.problems),
        "source": values["source_summary"],
        "overrides": values.get("override_report", {}),
        "problems": problems,
        "passed": plan.conform.passed and not problems and export.passed,
        "seconds": round(time.monotonic() - state.started, 1),
    }
    report_path = options.output.with_suffix(".report.json")
    report_path.write_text(json.dumps(state.report, indent=2), encoding="utf-8")


BUILD_STEPS: tuple[Step[BuildState], ...] = (
    Step("read", "Reading the editor's export", _read, background=True),
    Step("scene", "Emptying the scene", _scene),
    Step("source", "Importing the editor's inputs", _source),
    Step("plan", "Planning road, kerbs, run-off, scatter and props", _plan, background=True),
    Step("road", "Road and the editor's meshes", _road),
    Step("track_space", "Racing line frames", lambda s: track_space.add_frames(s.values["plan"])),
    Step("edges", "Kerbs and barriers", lambda s: edge_step.edges_step(s.values), "edges"),
    Step("terrain", "Terrain", _terrain, "terrain"),
    Step("runoff", "Run-off and service roads", _runoff, "runoff"),
    Step("scatter", "Scatter", lambda s: scatter.add_scatter(s.values["plan"]), "scatter"),
    Step("props", "Trackside props", lambda s: props.add_props(s.values["plan"]), "props"),
    Step("decals", "Ground decals", lambda s: decals.add_decals(s.values["plan"]), "decals"),
    Step("bake", "Baking the road, terrain and normal maps", lambda s: bake_all(s.values), "bake"),
    Step("tiles", "Hiding the edges' bake tiles", lambda _: edge_step.hide_tiles(), "edges"),
    Step("scatter_read", "Reading the scatter back from the scene", _scatter_read, "scatter"),
    Step("compose", "Composing the kn5 models", _compose, background=True),
    Step("game", "Building the Game collection", _game),
    Step("save", "Saving the .blend", _save),
    Step("check", "Reopening and checking the .blend", _check),
    Step("export", "Writing and checking the AC package", _export, background=True),
)
"""Every step of a build, in order; `stage` names the choice that leaves one out.

Read, plan, compose and export use no `bpy` (only the core), so the panel runs them on a
worker.
"""


PHASES_4_AND_5 = (
    "bake", "tiles", "scatter_read", "compose", "game", "save", "check", "export",
)  # fmt: skip
"""The build steps Bake and export runs: the bakes, then composing, writing and checking."""


def edited_steps() -> tuple[Step[BuildState], ...]:
    """Bake and export: phases 4 and 5 on the scene as the person left it (TP-FR-37).

    The scene's own inputs are read and the plan made again (it is deterministic), the
    kerbs and barriers read back from their objects, then the bakes, the composing,
    Game (with the overrides applied), the save, the check and the export run as in a
    full build. Nothing is generated again, so the person's edits to the scene stay.
    """
    by_id = {step.id: step for step in BUILD_STEPS}
    return (
        by_id["read"],
        Step("source", "Reading the scene's inputs", edited.read_inputs),
        by_id["plan"],
        Step("adopt", "Reading the edits back into the plan", edited.adopt),
        *(by_id[step] for step in PHASES_4_AND_5),
    )


def build_runner(options: BuildOptions) -> StepRunner[BuildState]:
    """A runner of `BUILD_STEPS` for `options` (the bake is left out when not wanted).

    `options.from_blend` runs `edited_steps` instead: Bake and export on the open scene.
    """
    skip = options.choices.skip | ({"bake"} if not options.bake else set())
    steps = edited_steps() if options.from_blend else BUILD_STEPS
    return StepRunner(steps, BuildState(options), skip=frozenset(skip))


def run(options: BuildOptions) -> dict[str, Any]:
    """Runs the whole build; returns the report (also written beside the `.blend`)."""
    return build_runner(options).run_all().report
