"""Blender entry point for textured package previews (see scripts/blender/preview.sh).

    blender -b --python scripts/blender/preview_package.py -- \
        --document DOC.json --package PACKAGE --out DIR [--size WxH] [--samples N]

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
DEFAULT_SIZE = "1280x720"
"""Picture size when `--size` is not given."""
DEFAULT_SAMPLES = 16
"""EEVEE samples when `--samples` is not given."""


def parse(argv: list[str]) -> argparse.Namespace:
    """Arguments after Blender's own `--` separator."""
    parser = argparse.ArgumentParser(prog="preview_package")
    parser.add_argument("--document", type=Path, required=True)
    parser.add_argument("--package", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--size", default=DEFAULT_SIZE, help="WIDTHxHEIGHT in pixels")
    parser.add_argument("--samples", type=int, default=DEFAULT_SAMPLES)
    return parser.parse_args(argv[argv.index("--") + 1 :] if "--" in argv else [])


def main() -> int:
    """Renders the previews and prints their paths."""
    args = parse(sys.argv)
    sys.path.insert(0, str(SRC))
    from stb_plus.blender.preview import (  # noqa: PLC0415  why: needs SRC on the path
        PreviewOptions,
        preview,
    )

    width, height = (int(side) for side in args.size.lower().split("x"))
    options = PreviewOptions(args.package, args.document, args.out, (width, height), args.samples)
    try:
        written = preview(options)
    except Exception:  # why: any failure must reach the exit code, not hang Blender
        traceback.print_exc()
        return EXIT_ERROR
    for path in written:
        print(f"picture {path}")
    return EXIT_OK


if __name__ == "__main__":
    sys.exit(main())
