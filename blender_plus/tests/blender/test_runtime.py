"""The running Blender's version (the build refuses another series)."""

from __future__ import annotations

import bpy

from stb_plus.blender.runtime import running_version


def test_running_version_is_blenders_own():
    assert running_version() == tuple(bpy.app.version)
    assert len(running_version()) == 3
