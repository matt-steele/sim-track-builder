"""Blender entry point for the scatter asset bake (see scripts/assets/build_scatter_pack.sh).

    blender -b --factory-startup --python scripts/blender/build_scatter_assets.py -- PACK WORK

Reads the `build` recipe of the pack folder PACK and the scans `fetch` put in WORK;
writes the rock bakes to WORK/rocks and the plant renders to WORK/cards/<texture>.
Exits 0 when every asset was made, 2 on an error.
"""

from __future__ import annotations

import json
import sys
import traceback
from pathlib import Path

SRC = Path(__file__).resolve().parents[2] / "src"
"""The repository's source folder, put on Blender's path so `stb_plus` imports."""
EXIT_OK, EXIT_ERROR = 0, 2


def main() -> int:
    """Bakes every rock and renders every plant of the recipe."""
    args = sys.argv[sys.argv.index("--") + 1 :]
    pack, work = Path(args[0]), Path(args[1])
    sys.path.insert(0, str(SRC))
    from stb_plus.blender.scatter_assets import make_card, make_rock  # noqa: PLC0415  why: SRC

    recipe = json.loads((pack / "pack.json").read_text(encoding="utf-8"))["build"]
    try:
        rocks = recipe["rocks"]
        side = rocks["sidePx"] // rocks["columns"] - 2 * rocks["gutterPx"]
        (work / "rocks").mkdir(parents=True, exist_ok=True)
        for model in rocks["models"]:
            make_rock(work / "src" / model["asset"] / "model.gltf", model, side, work / "rocks")
        for cards in recipe["cards"]:
            out = work / "cards" / cards["texture"]
            out.mkdir(parents=True, exist_ok=True)
            for model in cards["models"]:
                make_card(work / "src" / model["asset"] / "model.gltf", model, cards, out)
    except Exception:  # why: any failure must reach the exit code, not hang Blender
        traceback.print_exc()
        return EXIT_ERROR
    return EXIT_OK


if __name__ == "__main__":
    sys.exit(main())
