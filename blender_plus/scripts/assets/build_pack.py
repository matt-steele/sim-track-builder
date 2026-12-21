"""Rebuilds a style pack's DDS textures from their listed CC0 sources.

    python scripts/assets/build_pack.py assets/packs/tier1_asphalt

For each texture in the pack's `pack.json`, downloads `source.url`, checks it
against `source.md5`, converts it with `stb_plus.core.build_texture` by the
entry's recipe (`format`, and the optional `sidePx`, `evenPx`, `meanLuma` and `paint`), writes
the DDS beside the manifest, then records the file's sha256 and the gain applied.
Run it after changing a source; commit the result together with the manifest.
Textures with a `bake` block are baked from geometry instead and left alone here
(`scripts/assets/build_ground_pack.sh`), and textures with a `procedural` block are drawn
(`scripts/assets/build_diffusion_textures.py`).
"""

from __future__ import annotations

import hashlib
import json
import sys
import urllib.request
from pathlib import Path

from stb_plus.core import MANIFEST, build_texture, recipe_from

TIMEOUT_S = 120
"""Seconds to wait for one download."""


def download(url: str, md5: str) -> bytes:
    """The bytes at `url`; raises ValueError unless their md5 is `md5`."""
    with urllib.request.urlopen(url, timeout=TIMEOUT_S) as response:
        data: bytes = response.read()
    if hashlib.md5(data).hexdigest() != md5:
        raise ValueError(f"{url} does not match md5 {md5}")
    return data


def main(argv: list[str]) -> int:
    """Rebuilds every texture of the pack folder `argv[0]`; returns the exit code."""
    folder = Path(argv[0])
    manifest = json.loads((folder / MANIFEST).read_text(encoding="utf-8"))
    for texture in manifest["textures"]:
        if "bake" in texture or "procedural" in texture:
            continue
        source = texture["source"]
        data, gain = build_texture(download(source["url"], source["md5"]), recipe_from(texture))
        (folder / texture["file"]).write_bytes(data)
        texture["sha256"] = hashlib.sha256(data).hexdigest()
        texture["gain"] = round(gain, 4)
        print(f"{texture['file']}: {len(data)} bytes, gain {gain:.3f}")
    (folder / MANIFEST).write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
