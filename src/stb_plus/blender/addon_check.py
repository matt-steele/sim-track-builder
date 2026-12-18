"""The add-on's headless smoke check (CI's Blender job, `scripts/blender/addon_smoke.py`).

Registers the add-on, picks a document and checks that the package and output fill
in, that the menus offer the core's choices, that the settings turn into the choices
and command line the build gets, and that unregistering removes it all. Drawing and
the timer-driven build need a window; the build's steps run in the job's headless
build.
"""

from __future__ import annotations

from pathlib import Path

import bpy

from stb_plus.blender import addon, ui_run
from stb_plus.blender.ui_props import PROPERTY, build_choices, build_inputs
from stb_plus.build import BuildChoices, choice_lists
from stb_plus.panel import command_line, default_output


def _check(condition: bool, what: str) -> None:
    """Raises AssertionError naming `what` unless `condition`."""
    if not condition:
        raise AssertionError(f"add-on smoke check: {what}")


def smoke_check(document: Path, package: Path) -> None:
    """Runs the checks with `document` and the `package` beside it; raises on a failure."""
    # Step 1: registered, the document picked, the package and output filled in.
    addon.register()
    settings = getattr(bpy.context.scene, PROPERTY)
    settings.document = str(document)
    _check(Path(settings.package) == package, f"package found beside the document, got {package}")
    _check(Path(settings.output) == default_output(document), "output filled in")
    # Step 2: the menus are the core's, and the settings become the build's choices.
    regions = [item.identifier for item in settings.bl_rna.properties["region"].enum_items]
    _check(regions == ["auto", *choice_lists().regions], f"region menu {regions}")
    default = BuildChoices(preset=choice_lists().default_preset)
    _check(build_choices(settings) == default, "default choices")
    settings.region, settings.use_props = "temperate", False
    settings.erosion, settings.erosion_seed = 0.7, 5
    chosen = build_choices(settings)
    expected = BuildChoices("temperate", default.preset, frozenset({"props"}), 0.7, 5)
    _check(chosen == expected, f"choices {chosen}")
    line = command_line(build_inputs(settings), chosen)
    _check("--region temperate" in line and "--skip props" in line, f"command {line}")
    _check("--erosion 0.7 --erosion-seed 5" in line, f"erosion in command {line}")
    # Step 3: no build before Build is pressed, and unregistering removes everything.
    _check(ui_run.current() is None and ui_run.tick() is None, "no build before Build")
    addon.unregister()
    _check(not hasattr(bpy.types.Scene, PROPERTY), "unregister removes the settings")
