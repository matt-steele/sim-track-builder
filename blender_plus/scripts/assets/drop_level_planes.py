"""Removes the level (top) planes from the named models of a scatter pack, in place.

Usage: python scripts/assets/drop_level_planes.py <pack folder> <model name>...

Rewrites each model's OBJ without its level triangles (`stb_plus.scatter.drop_level_planes`)
and updates the sha256 in the pack's `pack.json`. The atlas is untouched, so the top
views stay in it. Set the recipe's `levelPlanes` to false for the same models so a
rebuild gives the same result.
"""

from __future__ import annotations

import hashlib
import json
import sys
from pathlib import Path

from stb_plus.core import MANIFEST
from stb_plus.scatter import drop_level_planes, read_obj, write_obj

USAGE = "usage: drop_level_planes.py <pack folder> <model name>..."


def strip_models(pack: Path, names: list[str]) -> int:
    """Rewrites the OBJs of `names` and their manifest checksums; returns how many changed."""
    manifest_path = pack / MANIFEST
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    entries = {m["name"]: m for m in manifest["models"]}
    changed = 0
    for name in names:
        entry = entries[name]
        path = pack / entry["file"]
        shape = read_obj(path.read_text(encoding="utf-8"))
        stripped = drop_level_planes(shape)
        if stripped is shape:
            continue
        data = write_obj(stripped).encode("utf-8")
        path.write_bytes(data)
        entry["sha256"] = hashlib.sha256(data).hexdigest()
        changed += 1
    manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    return changed


def main(argv: list[str]) -> int:
    """Command line entry; returns the exit status."""
    if len(argv) < 3:
        print(USAGE, file=sys.stderr)
        return 2
    print(f"{strip_models(Path(argv[1]), argv[2:])} model(s) changed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
