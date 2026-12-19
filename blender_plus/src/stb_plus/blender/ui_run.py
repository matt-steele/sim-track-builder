"""The panel's build: the same steps as the headless build, one per timer tick.

Between ticks Blender redraws, so the scene fills in front of the person: the road,
then each dressing stage, then the bake. Steps that touch no Blender data (read,
plan, export) run on a worker thread, so the window stays responsive through the
long planning step. The build pauses before the export step so the result can be
looked at first; Export to AC runs that last step. A failing step stops the run and
its reason is shown in the panel.
"""

from __future__ import annotations

import threading
from dataclasses import dataclass, field, replace

import bpy

from stb_plus.blender.edited import options_from_scene
from stb_plus.blender.pipeline import COLLECTIONS, BuildOptions
from stb_plus.blender.steps import BuildState, build_runner
from stb_plus.build import BuildChoices
from stb_plus.panel import (
    BuildInputs,
    StepRunner,
    command_line,
    export_command,
    plan_lines,
    report_lines,
)

TICK_S = 0.05
"""Seconds between steps: enough for the viewport to redraw."""
WATCH_S = 0.5
"""Seconds between looks at a worker step: the panel's progress redraws, little else."""
PAUSE_BEFORE = "export"
"""The step a build stops before, until Export to AC is pressed."""
VIEW_CLIP_END_M = 100000.0
"""Far clip of the 3D views, so a whole track and its terrain's horizon are in view."""
FRAME_AFTER = frozenset({"road", "check"})
"""Steps after which every 3D view is framed on the road (on the next tick, so a file the
step reopened has its views set up first)."""
SHADING = "MATERIAL"
"""Viewport shading while building: Material Preview, the road and ground as textured."""


@dataclass
class PanelRun:
    """The panel's one build: its runner, what it was asked, and whether to go on."""

    runner: StepRunner[BuildState]
    command: str
    exporting: bool = False
    cancelled: bool = False
    lines: list[str] = field(default_factory=list)
    worker: threading.Thread | None = None
    """The thread running a background step, while it runs."""
    reframe: bool = False
    """Whether the next tick frames the 3D views on the road."""

    @property
    def paused(self) -> bool:
        """Whether the build waits for Export to AC (scene built and checked)."""
        step = self.runner.upcoming
        return step is not None and step.id == PAUSE_BEFORE and not self.exporting

    @property
    def active(self) -> bool:
        """Whether a step is running or more will run (not paused, finished or cancelled)."""
        if self.worker is not None:
            return True
        return not (self.runner.finished or self.paused or self.cancelled)


CURRENT: list[PanelRun] = []
"""The panel's build, if one was started (at most one; kept across file loads)."""


def current() -> PanelRun | None:
    """The panel's build, or None before the first."""
    return CURRENT[0] if CURRENT else None


def start(inputs: BuildInputs, choices: BuildChoices, bake: bool) -> PanelRun:
    """Starts a build of `inputs` with `choices` in the open file; returns it.

    Raises RuntimeError while an earlier build is still running (its worker included).
    """
    earlier = current()
    if earlier is not None and earlier.active:
        raise RuntimeError("a build is still running; stop it or wait for it to end")
    options = BuildOptions(
        inputs.document, inputs.package, inputs.output, bake=bake,
        terrain=inputs.terrain, choices=choices, keep_ui=True,
    )  # fmt: skip
    run = PanelRun(build_runner(options), command_line(inputs, choices, bake))
    CURRENT[:] = [run]
    _schedule()
    return run


def start_edited() -> PanelRun:
    """Starts Bake and export on the open scene as it was edited; returns the run.

    It runs on through the export (no pause: the person has looked already). Raises
    RuntimeError while a build is running, `RecordError` when the file was never built.
    """
    earlier = current()
    if earlier is not None and earlier.active:
        raise RuntimeError("a build is still running; stop it or wait for it to end")
    options = replace(options_from_scene(), keep_ui=True)
    run = PanelRun(build_runner(options), export_command(options.output), exporting=True)
    CURRENT[:] = [run]
    _schedule()
    return run


def resume_export() -> None:
    """Runs the paused build's export step."""
    run = current()
    if run is not None and run.paused:
        run.exporting = True
        _schedule()


def _schedule() -> None:
    """Runs `tick` soon; persistent, since the check step reopens the saved file."""
    if not bpy.app.timers.is_registered(tick):
        bpy.app.timers.register(tick, first_interval=TICK_S, persistent=True)


def tick() -> float | None:
    """Runs or watches one step of the current build; returns the wait before the next.

    A background step runs on a worker thread while the window stays responsive; the
    others run here, between redraws. Returns None once there is nothing to run.
    """
    # Step 1: nothing to do once the build is paused, finished or cancelled; a worker
    # that is still busy is only watched.
    run = current()
    if run is not None and run.reframe:
        run.reframe = False
        frame_views()
    if run is None or not run.active:
        return None
    if run.worker is not None:
        if run.worker.is_alive():
            redraw(panel_only=True)
            return WATCH_S
        run.worker = None
    # Step 2: the next step, on a worker or here in a context with a window.
    step = run.runner.upcoming
    if run.active and step is not None and step.background:
        run.worker = threading.Thread(target=run.runner.advance, daemon=True)
        run.worker.start()
    elif run.active:
        with _window_context():
            run.runner.advance()
        run.reframe = step is not None and step.id in FRAME_AFTER
    # Step 3: the report's lines once it is written, and a redraw of the panel.
    state = run.runner.state
    if state.report:
        run.lines = report_lines(state.report)
    elif "plan" in state.values:
        run.lines = plan_lines(state.values["plan"].conform.problems)
    redraw()
    return TICK_S if run.active or run.reframe else None


def _window_context() -> bpy.types.Context:
    """A context override naming the first window, its screen and a 3D view if any."""
    window = bpy.context.window_manager.windows[0]
    area = next((a for a in window.screen.areas if a.type == "VIEW_3D"), None)
    if area is None:
        return bpy.context.temp_override(window=window, screen=window.screen)
    region = next(r for r in area.regions if r.type == "WINDOW")
    return bpy.context.temp_override(window=window, screen=window.screen, area=area, region=region)


def frame_views() -> None:
    """Frames every 3D view on the road chunks, far clip raised, Material Preview shading."""
    road = collection_objects(COLLECTIONS["road"])
    if not road:
        return
    for obj in bpy.context.view_layer.objects:
        obj.select_set(obj in road)
    for window in bpy.context.window_manager.windows:
        for area in (a for a in window.screen.areas if a.type == "VIEW_3D"):
            space = area.spaces.active
            space.clip_end = VIEW_CLIP_END_M
            space.shading.type = SHADING
            region = next(r for r in area.regions if r.type == "WINDOW")
            with bpy.context.temp_override(window=window, area=area, region=region):
                bpy.ops.view3d.view_selected()
    for obj in road:
        obj.select_set(False)


def collection_objects(name: str) -> list[bpy.types.Object]:
    """The objects of collection `name`, or none when it does not exist."""
    found = bpy.data.collections.get(name)
    return list(found.objects) if found is not None else []


def redraw(panel_only: bool = False) -> None:
    """Redraws every area, or only the 3D views' sidebars (where the panel is)."""
    for window in bpy.context.window_manager.windows:
        for area in window.screen.areas:
            if not panel_only:
                area.tag_redraw()
            elif area.type == "VIEW_3D":
                for region in area.regions:
                    if region.type == "UI":
                        region.tag_redraw()


def stop() -> None:
    """Cancels the current build after the step that is running.

    A step on a worker cannot be interrupted, so the timer keeps watching it and the
    build counts as active (Build stays refused) until it ends; then the timer stops.
    """
    run = current()
    if run is not None:
        run.cancelled = True
    busy = run is not None and run.worker is not None and run.worker.is_alive()
    if not busy and bpy.app.timers.is_registered(tick):
        bpy.app.timers.unregister(tick)
