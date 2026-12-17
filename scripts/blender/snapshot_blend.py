"""Blender entry point for the visual check's pictures (see scripts/blender/snapshot.sh).

    blender -b OUT.blend --python scripts/blender/snapshot_blend.py -- \
        --document DOC.json --out DIR

Exits 0 when every picture was written, 2 on an error.
"""

from __future__ import annotations

import argparse
import sys
import traceback
from pathlib import Path

SRC = Path(__file__).resolve().parents[2] / "src"
"""The repository's source folder, put on Blender's path so `stb_plus` imports."""
EXIT_OK, EXIT_ERROR = 0, 2


def parse(argv: list[str]) -> argparse.Namespace:
    """Arguments after Blender's own `--` separator."""
    parser = argparse.ArgumentParser(prog="snapshot_blend")
    parser.add_argument("--document", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    return parser.parse_args(argv[argv.index("--") + 1 :] if "--" in argv else [])


def main() -> int:
    """Renders the pictures and prints their paths."""
    args = parse(sys.argv)
    sys.path.insert(0, str(SRC))
    from stb_plus.blender.snapshot import snapshot  # noqa: PLC0415  why: needs SRC on the path

    try:
        written = snapshot(args.document, args.out)
    except Exception:  # why: any failure must reach the exit code, not hang Blender
        traceback.print_exc()
        return EXIT_ERROR
    for path in written:
        print(f"picture {path}")
    return EXIT_OK


if __name__ == "__main__":
    sys.exit(main())
