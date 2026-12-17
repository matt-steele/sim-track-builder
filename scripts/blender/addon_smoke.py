"""Headless smoke test of the Track Polish add-on (CI's Blender job, T-105).

    blender -b --factory-startup --python-exit-code 1 --python scripts/blender/addon_smoke.py

Runs `stb_plus.blender.addon_check.smoke_check` on Cholla's document; exits 1 on the
first failed check.
"""

from __future__ import annotations

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
"""The repository checkout."""
FIXTURE = ROOT / "contract/fixtures/cholla_ridge"
"""The fixture whose document the smoke test picks."""


def main() -> None:
    """Runs the check, printing one line when it passes."""
    sys.path.insert(0, str(ROOT / "src"))
    from stb_plus.blender.addon_check import smoke_check  # noqa: PLC0415  why: SRC on the path

    smoke_check(FIXTURE / "cholla_ridge.stb-intermediate.json", FIXTURE / "cholla_ridge_ac.zip")
    print("add-on smoke test passed")


main()
