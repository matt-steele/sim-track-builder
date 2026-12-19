"""Draws a scatter pack's decal atlas from the recipe in its `pack.json` (no downloads, no Blender).

    python scripts/assets/build_decal_atlas.py PACK

The recipe is the manifest's `decalAtlas` section (`stb_plus.decals.render_atlas`): the
pieces (pebbles, twigs, flakes, dry blades), their sizes and colours, cell by cell. The
atlas is encoded as BC3 (colour, alpha tested) and its normal map as BC1, written to
the files the pack's `textures` list for the roles in `scatter.decals`, and each
file's sha256 and source are recorded in the manifest. Commit the pack after.
"""

from __future__ import annotations

import hashlib
import json
import sys
from pathlib import Path
from typing import Any

from stb_plus.core import MANIFEST, encode_dds
from stb_plus.decals import render_atlas

SOURCE_URL = (
    "https://github.com/matt-steele/sim-track-builder/blob/main/"
    "blender_plus/scripts/assets/build_decal_atlas.py"
)
"""Where the atlas's recipe and drawing code live (the atlas is own work, not a scan)."""


def sha256(data: bytes) -> str:
    """Hex sha256 of `data`."""
    return hashlib.sha256(data).hexdigest()


def entry_of(manifest: dict[str, Any], role: str) -> dict[str, Any]:
    """The manifest's texture entry for `role`; raises KeyError when the pack lists none."""
    return next(t for t in manifest["textures"] if t["role"] == role)


def build(pack: Path) -> None:
    """Draws, encodes and records the decal atlas of the pack in `pack`."""
    # Step 1: the recipe, and the roles and atlas size the rules name.
    manifest = json.loads((pack / MANIFEST).read_text(encoding="utf-8"))
    rules = manifest["scatter"]["decals"]
    look = next(k for k in manifest["scatter"]["looks"] if k["texture"] == rules["texture"])
    # Step 2: draw, then encode each map to its listed file.
    atlas = render_atlas(manifest["decalAtlas"], rules["columns"], rules["rows"])
    files = {
        rules["texture"]: encode_dds(atlas.colour, "BC3", alpha_ref=look["alphaRef"]),
        look["normal"]: encode_dds(atlas.normal, "BC1"),
    }
    # Step 3: write each file and record its checksum and source.
    for role, data in files.items():
        entry = entry_of(manifest, role)
        (pack / entry["file"]).write_bytes(data)
        entry["sha256"] = sha256(data)
        entry["source"] = {
            "asset": "decal atlas",
            "author": "Sim Track Builder",
            "url": SOURCE_URL,
            "built": "drawn from the decalAtlas recipe by scripts/assets/build_decal_atlas.py",
        }
    (pack / MANIFEST).write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print(f"{pack.name}: decal atlas written")


def main(argv: list[str]) -> int:
    """Builds the atlas of the pack folder given; the exit code."""
    build(Path(argv[0]))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
