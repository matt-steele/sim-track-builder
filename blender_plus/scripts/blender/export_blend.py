"""Blender entry point for Bake and export from an edited .blend (see scripts/blender/export.sh).

    blender -b --factory-startup EDITED.blend --python scripts/blender/export_blend.py -- \
        [--document DOC.json] [--package TRACK.zip]

Runs phases 4 and 5 (the bakes, then composing, saving, checking and writing the AC
package) on the scene as it was left, with the hand edits in the protected collection
applied. The document and package come from the build record the scene holds; name them
only when the file was moved. Exits 0 when every check passed, 1 when one failed, 2 on an error.
"""

from __future__ import annotations

import argparse
import json
import sys
import traceback
from pathlib import Path

SRC = Path(__file__).resolve().parents[2] / "src"
"""The repository's source folder, put on Blender's path so `stb_plus` imports."""
EXIT_OK, EXIT_FAILED, EXIT_ERROR = 0, 1, 2


def parse(argv: list[str]) -> argparse.Namespace:
    """Arguments after Blender's own `--` separator."""
    parser = argparse.ArgumentParser(prog="export_blend")
    parser.add_argument("--document", type=Path, help="the editor's document, if it moved")
    parser.add_argument("--package", type=Path, help="the editor's AC package, if it moved")
    return parser.parse_args(argv[argv.index("--") + 1 :] if "--" in argv else [])


def main() -> int:
    """Runs Bake and export and prints its report."""
    sys.path.insert(0, str(SRC))
    args = parse(sys.argv)
    from stb_plus.blender import options_from_scene, run  # noqa: PLC0415  why: needs SRC on the path

    try:
        report = run(options_from_scene(args.document, args.package))
    except Exception:  # why: any failure must reach the exit code, not hang Blender
        traceback.print_exc()
        return EXIT_ERROR
    print(json.dumps(report, indent=2))
    return EXIT_OK if report["passed"] else EXIT_FAILED


if __name__ == "__main__":
    sys.exit(main())
