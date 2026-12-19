"""What the running Blender reports about itself."""

from __future__ import annotations

import bpy


def running_version() -> tuple[int, ...]:
    """The version of the Blender this code runs in, such as `(5, 2, 6)`."""
    return tuple(bpy.app.version)
