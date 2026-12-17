"""The Blender layer: turns a build plan into a .blend. Imports `bpy`; runs inside Blender.

Public entry point of the `blender` category. Kept thin: every decision is made in
`stb_plus.build`, which is unit tested outside Blender; this layer is covered by the
headless Blender job in CI (`scripts/blender/build.sh`).
"""

from stb_plus.blender.pipeline import BuildOptions, run

__all__ = ["BuildOptions", "run"]
