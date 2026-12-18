"""Fetches the scans under a terrain pack's baked layers, and packs the bakes.

    python scripts/assets/build_ground_pack.py fetch PACK WORK
    blender -b --factory-startup --python scripts/blender/build_ground_layers.py -- PACK WORK
    python scripts/assets/build_ground_pack.py pack PACK WORK [ROLE...]

`fetch` downloads, for each texture of the pack with a `bake` block, the 1k colour and
height PNGs of the Poly Haven scan it lies on (`bake.base`) into WORK/src/<asset>/,
each checked against the md5 Poly Haven publishes, and records the scan as the
texture's `source`. Blender bakes the litter on it (`stb_plus.blender.ground_bake`).
`pack` encodes each bake by the entry's recipe (`stb_plus.core.build_texture`: its
evening, levelling and format), the colour bake for a layer and the normal bake for a
`normalMap` entry, and records each file's sha256 and gain. Commit the pack after.
"""

from __future__ import annotations

import hashlib
import json
import sys
import urllib.request
from pathlib import Path
from typing import Any

from stb_plus.core import MANIFEST, build_texture, recipe_from

API = "https://api.polyhaven.com/files/{}"
"""Poly Haven's file list for one asset."""
AUTHORS = "https://api.polyhaven.com/info/{}"
"""Poly Haven's details (authors) for one asset."""
PAGE = "https://polyhaven.com/a/{}"
"""Poly Haven's page for one asset."""
RESOLUTION = "1k"
"""Resolution of the downloaded scans."""
MAPS = {"colour.png": "Diffuse", "height.png": "Displacement"}
"""Each downloaded file and the Poly Haven map it is."""
HEADERS = {"User-Agent": "stb-plus-asset-build/1.0"}
"""Poly Haven refuses requests without a user agent."""
TIMEOUT_S = 120
"""Seconds to wait for one download."""


def get(url: str) -> bytes:
    """The bytes at `url`."""
    request = urllib.request.Request(url, headers=HEADERS)
    with urllib.request.urlopen(request, timeout=TIMEOUT_S) as response:
        data: bytes = response.read()
    return data


def fetch_scan(asset: str, folder: Path) -> dict[str, Any]:
    """Downloads `asset`'s colour and height maps into `folder`; returns its source entry."""
    files = json.loads(get(API.format(asset)))
    folder.mkdir(parents=True, exist_ok=True)
    found = {}
    for name, kind in MAPS.items():
        entry = files[kind][RESOLUTION]["png"]
        path = folder / name
        if not path.is_file() or hashlib.md5(path.read_bytes()).hexdigest() != entry["md5"]:
            data = get(entry["url"])
            if hashlib.md5(data).hexdigest() != entry["md5"]:
                raise ValueError(f"{entry['url']} does not match its md5")
            path.write_bytes(data)
        found[kind] = entry
    authors = sorted(json.loads(get(AUTHORS.format(asset))).get("authors", {}))
    colour, height = found["Diffuse"], found["Displacement"]
    return {
        "asset": asset,
        "author": ", ".join(authors),
        "page": PAGE.format(asset),
        "url": colour["url"],
        "md5": colour["md5"],
        "heightUrl": height["url"],
        "heightMd5": height["md5"],
        "geometry": "own work: stb_plus.litter pieces, baked in Blender",
    }


def fetch(pack: Path, work: Path) -> None:
    """Fetches the scan under every baked layer and records it as the layer's source."""
    manifest = json.loads((pack / MANIFEST).read_text(encoding="utf-8"))
    sources: dict[str, dict[str, Any]] = {}
    for entry in manifest["textures"]:
        if "bake" in entry:
            base = entry["bake"]["base"]
            if base not in sources:
                sources[base] = fetch_scan(base, work / "src" / base)
                print(f"{base}: fetched")
            entry["source"] = sources[base]
    (pack / MANIFEST).write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")


def pack_bakes(pack: Path, work: Path, roles: set[str]) -> None:
    """Encodes every baked layer (of `roles`, if any) beside the manifest."""
    manifest = json.loads((pack / MANIFEST).read_text(encoding="utf-8"))
    for entry in manifest["textures"]:
        if "bake" not in entry or (roles and entry["role"] not in roles):
            continue
        which = "normal" if entry.get("normalMap") else "colour"
        png = (work / "bakes" / f"{Path(entry['file']).stem}_{which}.png").read_bytes()
        data, gain = build_texture(png, recipe_from(entry))
        (pack / entry["file"]).write_bytes(data)
        entry["sha256"] = hashlib.sha256(data).hexdigest()
        entry["gain"] = round(gain, 4)
        print(f"{entry['file']}: {len(data)} bytes, gain {gain:.3f}")
    (pack / MANIFEST).write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")


def main(argv: list[str]) -> int:
    """Runs `fetch` or `pack` on the pack folder and work folder given; the exit code."""
    step, pack, work = argv[0], Path(argv[1]), Path(argv[2])
    if step == "fetch":
        fetch(pack, work)
    else:
        pack_bakes(pack, work, set(argv[3:]))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
