"""The Blender layer: turns a build plan into a .blend. Imports `bpy`; runs inside Blender.

Public entry point of the `blender` category. Kept thin: every decision is made in
`stb_plus.build`, which is unit tested outside Blender; this layer is covered by the
headless Blender job in CI (`scripts/blender/build.sh`).
"""

from stb_plus.blender.edited import options_from_scene
from stb_plus.blender.pipeline import BuildOptions
from stb_plus.blender.steps import BUILD_STEPS, BuildState, build_runner, run

__all__ = [
    "BUILD_STEPS",
    "BuildOptions",
    "BuildState",
    "build_runner",
    "options_from_scene",
    "run",
]
