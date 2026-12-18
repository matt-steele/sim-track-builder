"""The Track Polish panel (3D view sidebar, N key) and its buttons.

Three parts, top to bottom: the editor export (pick the document; the package and
output fill in), the choices (region, preset, stages), and the build
(Build, the steps with their state, the failure or the report, Export to AC).
"""

from __future__ import annotations

from pathlib import Path

import bpy

from stb_plus.blender import ui_run
from stb_plus.blender.ui_props import (
    BAKE_STAGE,
    PROPERTY,
    build_choices,
    build_inputs,
    stage_ids,
)
from stb_plus.panel import DONE, FAILED, RUNNING, SKIPPED, missing_inputs, wrapped

CATEGORY = "Track Polish"
"""The sidebar tab."""
STATUS_ICONS = {DONE: "CHECKMARK", RUNNING: "SORTTIME", SKIPPED: "REMOVE", FAILED: "ERROR"}
"""Icon per step status; waiting steps show none."""
WAITING_ICON = "BLANK1"
"""Icon of a step that has not run."""


def _settings(context: bpy.types.Context) -> bpy.types.PropertyGroup:
    """The scene's Track Polish settings."""
    return getattr(context.scene, PROPERTY)


class BuildOperator(bpy.types.Operator):
    """Build the track from the editor export, stage by stage, into this file."""

    bl_idname = "track_polish.build"
    bl_label = "Build"

    @classmethod
    def poll(cls, _context: bpy.types.Context) -> bool:
        """Only when no build is running."""
        run = ui_run.current()
        return run is None or not run.active

    def execute(self, context: bpy.types.Context) -> set[str]:
        """Starts the build, or reports what is missing."""
        settings = _settings(context)
        inputs = build_inputs(settings)
        missing = missing_inputs(inputs)
        if missing:
            self.report({"ERROR"}, " ".join(missing))
            return {"CANCELLED"}
        bake = getattr(settings, f"use_{BAKE_STAGE}")
        ui_run.start(inputs, build_choices(settings), bake)
        return {"FINISHED"}


class ExportOperator(bpy.types.Operator):
    """Write the polished AC package beside the .blend and check it."""

    bl_idname = "track_polish.export"
    bl_label = "Export to AC"

    @classmethod
    def poll(cls, _context: bpy.types.Context) -> bool:
        """Only when a build waits before its export."""
        run = ui_run.current()
        return run is not None and run.paused

    def execute(self, _context: bpy.types.Context) -> set[str]:
        """Runs the export step."""
        ui_run.resume_export()
        return {"FINISHED"}


class StopOperator(bpy.types.Operator):
    """Stop the build after the step that is running."""

    bl_idname = "track_polish.stop"
    bl_label = "Stop"

    def execute(self, _context: bpy.types.Context) -> set[str]:
        """Cancels the build."""
        ui_run.stop()
        return {"FINISHED"}


class OpenOutputOperator(bpy.types.Operator):
    """Open the folder holding the .blend and the AC package."""

    bl_idname = "track_polish.open_output"
    bl_label = "Open output folder"

    def execute(self, context: bpy.types.Context) -> set[str]:
        """Opens the output folder in the system's file browser."""
        folder = Path(bpy.path.abspath(_settings(context).output)).parent
        bpy.ops.wm.path_open(filepath=str(folder))
        return {"FINISHED"}


class CopyCommandOperator(bpy.types.Operator):
    """Copy the command that repeats this build in a terminal."""

    bl_idname = "track_polish.copy_command"
    bl_label = "Copy command"

    def execute(self, context: bpy.types.Context) -> set[str]:
        """Puts the command on the clipboard."""
        run = ui_run.current()
        if run is not None:
            context.window_manager.clipboard = run.command
        return {"FINISHED"}


class ExportPanel(bpy.types.Panel):
    """1. The editor export to build from."""

    bl_idname = "TRACKPOLISH_PT_export"
    bl_label = "1. Editor export"
    bl_space_type = "VIEW_3D"
    bl_region_type = "UI"
    bl_category = CATEGORY

    def draw(self, context: bpy.types.Context) -> None:
        """The document, package, output and optional terrain data."""
        settings, column = _settings(context), self.layout.column(align=True)
        for name in ("document", "package", "output", "terrain"):
            column.label(text=settings.bl_rna.properties[name].name)
            column.prop(settings, name, text="")


class ChoicesPanel(bpy.types.Panel):
    """2. What to build."""

    bl_idname = "TRACKPOLISH_PT_choices"
    bl_label = "2. Choices"
    bl_space_type = "VIEW_3D"
    bl_region_type = "UI"
    bl_category = CATEGORY

    def draw(self, context: bpy.types.Context) -> None:
        """Region, preset, the terrain's erosion, then one toggle per stage."""
        settings, layout = _settings(context), self.layout
        for name in ("region", "preset", "erosion", "erosion_seed"):
            layout.prop(settings, name)
        column = layout.column(heading="Stages", align=True)
        for stage in stage_ids():
            column.prop(settings, f"use_{stage}")


class BuildPanel(bpy.types.Panel):
    """3. Build, watch, check, export."""

    bl_idname = "TRACKPOLISH_PT_build"
    bl_label = "3. Build"
    bl_space_type = "VIEW_3D"
    bl_region_type = "UI"
    bl_category = CATEGORY

    def draw(self, _context: bpy.types.Context) -> None:
        """The buttons, the steps with their state, then the failure or the report."""
        layout, run = self.layout, ui_run.current()
        row = layout.row(align=True)
        row.scale_y = 1.4
        row.operator(BuildOperator.bl_idname, icon="PLAY")
        row.operator(ExportOperator.bl_idname, icon="EXPORT")
        if run is None:
            layout.label(text="Pick the document, choose, then Build.")
            return
        if run.active:
            layout.operator(StopOperator.bl_idname, icon="CANCEL")
        layout.progress(factor=run.runner.fraction, text=_headline(run))
        # why: the outcome goes above the steps, so it is in view without scrolling.
        _draw_outcome(layout, run)
        _draw_steps(layout.box(), run)


def _headline(run: ui_run.PanelRun) -> str:
    """One line on where the build stands."""
    upcoming = run.runner.upcoming
    if run.runner.error is not None:
        return "Stopped by a problem"
    if run.cancelled:
        return "Stopped"
    if run.paused:
        return "Built: look around, then Export to AC"
    if upcoming is None:
        passed = run.runner.state.report.get("passed")
        return "Done: passed every check" if passed else "Done, with problems (below)"
    return f"{upcoming.label}..."


def _draw_steps(box: bpy.types.UILayout, run: ui_run.PanelRun) -> None:
    """Each step with its state icon and, once run, its time."""
    column = box.column(align=True)
    for record in run.runner.records:
        icon = STATUS_ICONS.get(record.status, WAITING_ICON)
        took = f"  {record.seconds:.0f} s" if record.status in (DONE, FAILED) else ""
        column.label(text=f"{record.label}{took}", icon=icon)


def _draw_outcome(layout: bpy.types.UILayout, run: ui_run.PanelRun) -> None:
    """The failure in a red box, or the report's lines, then the command line."""
    failure = run.runner.failure()
    if failure is not None:
        box = layout.box()
        box.alert = True
        for index, line in enumerate(wrapped(failure)):
            box.label(text=line, icon="ERROR" if index == 0 else "BLANK1")
    if run.lines:
        box = layout.box()
        box.alert = not run.runner.state.report.get("passed")
        for line in run.lines:
            for part in wrapped(line):
                box.label(text=part)
        layout.operator(OpenOutputOperator.bl_idname, icon="FILEBROWSER")
    row = layout.row()
    row.label(text="Same build from a terminal")
    row.operator(CopyCommandOperator.bl_idname, icon="COPYDOWN", text="Copy")


CLASSES = (
    BuildOperator,
    ExportOperator,
    StopOperator,
    OpenOutputOperator,
    CopyCommandOperator,
    ExportPanel,
    ChoicesPanel,
    BuildPanel,
)
"""Every operator and panel, in registration order."""
