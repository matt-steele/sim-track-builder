"""The Track Polish add-on: registers the panel, its settings and its buttons.

Loaded by `scripts/blender/track_polish.py` (the launcher puts the repository's
`src` on Blender's path and calls `register`), or by the small installed add-on
that `scripts/blender/install_addon.py` writes. Everything it runs is the headless
build's steps, so a panel build gives the package the command line gives (FR-29).
"""

from __future__ import annotations

import bpy

from stb_plus.blender import ui_run
from stb_plus.blender.ui_panel import CATEGORY, CLASSES
from stb_plus.blender.ui_props import PROPERTY, TrackPolishSettings

OPEN_DELAY_S = 0.1
"""Wait before opening the sidebar, so the window exists when Blender starts."""


def register() -> None:
    """Registers the settings on every scene, then the operators and panels."""
    bpy.utils.register_class(TrackPolishSettings)
    setattr(bpy.types.Scene, PROPERTY, bpy.props.PointerProperty(type=TrackPolishSettings))
    for cls in CLASSES:
        bpy.utils.register_class(cls)


def unregister() -> None:
    """Stops a running build and removes everything `register` added, in reverse."""
    ui_run.stop()
    for cls in reversed(CLASSES):
        bpy.utils.unregister_class(cls)
    delattr(bpy.types.Scene, PROPERTY)
    bpy.utils.unregister_class(TrackPolishSettings)


def open_panel(document: str | None = None) -> None:
    """Fills in `document` (if given) and opens the 3D view's sidebar on the panel's tab."""
    if document is not None:
        getattr(bpy.context.scene, PROPERTY).document = document
    bpy.app.timers.register(show_sidebar, first_interval=OPEN_DELAY_S)


def show_sidebar() -> None:
    """Opens the sidebar of every 3D view on the Track Polish tab."""
    for window in bpy.context.window_manager.windows:
        for area in window.screen.areas:
            if area.type != "VIEW_3D":
                continue
            area.spaces.active.show_region_ui = True
            for region in area.regions:
                if region.type == "UI":
                    region.active_panel_category = CATEGORY
