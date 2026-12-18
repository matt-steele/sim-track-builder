"""Blender entry point that opens the Track Polish panel (see scripts/blender/ui.sh).

    blender --python scripts/blender/track_polish.py [-- --document DOC.json]

Puts the repository's `src` on Blender's path, registers the add-on, opens the 3D
view's sidebar on the Track Polish tab and, with `--document`, fills in the export.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

SRC = Path(__file__).resolve().parents[2] / "src"
"""The repository's source folder, put on Blender's path so `stb_plus` imports."""


def parse(argv: list[str]) -> argparse.Namespace:
    """Arguments after Blender's own `--` separator."""
    parser = argparse.ArgumentParser(prog="track_polish")
    parser.add_argument("--document", type=Path, help="editor document to start with")
    return parser.parse_args(argv[argv.index("--") + 1 :] if "--" in argv else [])


def main() -> None:
    """Registers the add-on and opens its panel."""
    args = parse(sys.argv)
    sys.path.insert(0, str(SRC))
    from stb_plus.blender import addon  # noqa: PLC0415  why: needs SRC on the path

    addon.register()
    addon.open_panel(str(args.document.resolve()) if args.document else None)


main()
