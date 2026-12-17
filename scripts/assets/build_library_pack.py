"""Rebuilds a library pack's DDS textures from their listed CC0 sources.

    python scripts/assets/build_library_pack.py assets/library/packs/surfaces_runoff

For each texture in the pack's `pack.json`, downloads `source.url`, checks it against
`source.md5`, converts it with `stb_plus.library.build_library_texture` (its `format`,
at most `maxPx` a side, colour kept as scanned unless the texture lists a `tint`) and writes the DDS beside the manifest,
then records the file's sha256 and its mean brightness (`measuredLuma`). Run it after
changing a source; commit the result together with the manifest.
"""

from __future__ import annotations

import hashlib
import json
import sys
import urllib.request
from pathlib import Path

from stb_plus.core import MANIFEST
from stb_plus.library import build_library_texture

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
        source = texture["source"]
        png = download(source["url"], source["md5"])
        tint = tuple(texture["tint"]) if "tint" in texture else None
        data, luma = build_library_texture(png, texture["format"], texture["maxPx"], tint)
        (folder / texture["file"]).write_bytes(data)
        texture["sha256"] = hashlib.sha256(data).hexdigest()
        texture["measuredLuma"] = round(luma, 1)
        print(f"{texture['file']}: {len(data)} bytes, mean luma {luma:.1f}")
    (folder / MANIFEST).write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
