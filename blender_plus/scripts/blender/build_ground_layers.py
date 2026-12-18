"""Blender entry point for the terrain layer bakes (see scripts/assets/build_ground_pack.sh).

    blender -b --factory-startup --python scripts/blender/build_ground_layers.py -- \
        PACK WORK [ROLE...]

Reads every texture of the pack folder PACK with a `bake` block (only those of the
given roles, if any) and the scans `fetch` put in WORK/src/<asset>/; writes each
layer's colour and normal bakes to WORK/bakes/<texture file stem>_{colour,normal}.png.
Exits 0 when every layer was baked, 2 on an error.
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
    """Bakes every layer of the pack that has a recipe."""
    args = sys.argv[sys.argv.index("--") + 1 :]
    pack, work, roles = Path(args[0]), Path(args[1]), set(args[2:])
    sys.path.insert(0, str(SRC))
    from stb_plus.blender.ground_bake import bake_layer, scan_heights  # noqa: PLC0415  why: SRC
    from stb_plus.core import MANIFEST  # noqa: PLC0415  why: SRC
    from stb_plus.litter import litter_recipe  # noqa: PLC0415  why: SRC

    manifest = json.loads((pack / MANIFEST).read_text(encoding="utf-8"))
    try:
        (work / "bakes").mkdir(parents=True, exist_ok=True)
        for entry in manifest["textures"]:
            if "bake" not in entry or (roles and entry["role"] not in roles):
                continue
            recipe = litter_recipe(entry["bake"], float(entry["tileM"]))
            scan = work / "src" / recipe.base
            heights = scan_heights(scan / "height.png")
            out = work / "bakes" / Path(entry["file"]).stem
            bake_layer(recipe, heights, scan / "colour.png", out)
            print(f"{entry['file']}: baked", flush=True)
    except Exception:  # why: any failure must reach the exit code, not hang Blender
        traceback.print_exc()
        return EXIT_ERROR
    return EXIT_OK


if __name__ == "__main__":
    sys.exit(main())
