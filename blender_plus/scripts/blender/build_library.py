"""Blender entry point that writes the slots library (see scripts/assets/build_blend_library.sh).

    blender -b --factory-startup --python scripts/blender/build_library.py -- [ROOT]

Writes every stock shader's slots group and template material to ROOT (default
`assets/library/blend`) with its `library.json`. Exits 0 when written, 2 on an error.
"""

from __future__ import annotations

import sys
import traceback
from pathlib import Path

SRC = Path(__file__).resolve().parents[2] / "src"
"""The repository's source folder, put on Blender's path so `stb_plus` imports."""
EXIT_OK, EXIT_ERROR = 0, 2


def main() -> int:
    """Writes the library and prints where."""
    args = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    sys.path.insert(0, str(SRC))
    from stb_plus.bake import BLEND_DIR  # noqa: PLC0415  why: SRC
    from stb_plus.blender.slots_build import write_library  # noqa: PLC0415  why: SRC

    try:
        blend = write_library(Path(args[0]) if args else BLEND_DIR)
    except (OSError, ValueError, RuntimeError):
        traceback.print_exc()
        return EXIT_ERROR
    print(f"library written: {blend}")
    return EXIT_OK


if __name__ == "__main__":
    sys.exit(main())
