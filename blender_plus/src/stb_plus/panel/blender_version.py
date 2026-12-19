"""Which Blender the build needs, and the message when the one running is another series."""

from __future__ import annotations

REQUIRED_SERIES = (5, 2)
"""The Blender release series the build is written for (the pin in `scripts/blender/pins.env`).

The node-group code uses `NodesModifier.properties`, which older series do not have, so a
build on another series fails deep inside with an attribute error. Refusing up front says why.
"""

WRONG_SERIES_TEXT = (
    "This Blender is {found}; Track Polish needs Blender {needed}.x. "
    "Install Blender {needed} (or set STB_BLENDER to its blender.exe)."
)
"""The failure when the running Blender is not the required series; `{found}` and `{needed}`."""


def series_problem(version: tuple[int, ...]) -> str | None:
    """Why `version` (Blender's `bpy.app.version`) cannot build, or None when it can."""
    if tuple(version[:2]) == REQUIRED_SERIES:
        return None
    return WRONG_SERIES_TEXT.format(
        found=".".join(str(part) for part in version),
        needed=".".join(str(part) for part in REQUIRED_SERIES),
    )
