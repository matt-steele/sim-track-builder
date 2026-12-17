"""Rebuilds the reference images from their listed CC0 downloads.

    python scripts/assets/build_reference.py [REFERENCE_DIR] [--only FILE ...]

For each image in the manifest whose `source` has a `download` URL, downloads it, checks
it against `source.md5`, crops it to `source.crop` (fractions of the photo: left, top,
right, bottom; for a panorama, one view of it), scales it to `source.widthPx` and writes
a JPEG at `source.quality`, then records the file's sha256. Needs Pillow (`pip install
pillow`), which nothing else in the project uses. Commit the images with the manifest.
"""

from __future__ import annotations

import argparse
import hashlib
import io
import json
import sys
import urllib.request
from pathlib import Path
from typing import Any

from PIL import Image

from stb_plus.library import REFERENCE_DIR, REFERENCE_MANIFEST, crop_box

TIMEOUT_S = 300
"""Seconds to wait for one download (panoramas are up to about 60 MB)."""
USER_AGENT = "stb-plus-reference-builder"
"""Generic client name; Poly Haven refuses Python's default one."""
MAX_PIXELS = 400_000_000
"""Largest source Pillow may open (16k panoramas are about 134 million pixels)."""


def download(url: str, md5: str) -> bytes:
    """The bytes at `url`; raises ValueError unless their md5 is `md5`."""
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(request, timeout=TIMEOUT_S) as response:
        data: bytes = response.read()
    if hashlib.md5(data).hexdigest() != md5:
        raise ValueError(f"{url}: md5 does not match the manifest")
    return data


def derive(data: bytes, source: dict[str, Any]) -> bytes:
    """JPEG bytes of the source photo cropped and scaled by the entry's recipe."""
    # Step 1: open, crop.
    Image.MAX_IMAGE_PIXELS = MAX_PIXELS
    image = Image.open(io.BytesIO(data)).convert("RGB")
    image = image.crop(crop_box(image.size, source["crop"]))
    # Step 2: scale to the asked width, keep the aspect, encode.
    width = int(source["widthPx"])
    height = round(image.height * width / image.width)
    image = image.resize((width, height), Image.Resampling.LANCZOS)
    out = io.BytesIO()
    image.save(out, "JPEG", quality=int(source["quality"]), optimize=True, progressive=True)
    return out.getvalue()


def main(argv: list[str]) -> int:
    """Rebuilds the listed images (or only those named) and rewrites the manifest."""
    parser = argparse.ArgumentParser(description="Rebuild reference images.")
    parser.add_argument("root", nargs="?", type=Path, default=REFERENCE_DIR)
    parser.add_argument("--only", nargs="+", default=None, help="files to rebuild")
    args = parser.parse_args(argv)
    path = args.root / REFERENCE_MANIFEST
    manifest = json.loads(path.read_text(encoding="utf-8"))
    for entry in manifest["images"]:
        source = entry["source"]
        if "download" not in source or (args.only and entry["file"] not in args.only):
            continue
        image = derive(download(source["download"], source["md5"]), source)
        target = args.root / entry["file"]
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(image)
        entry["sha256"] = hashlib.sha256(image).hexdigest()
        print(f"{entry['file']}: {len(image)} bytes")
    path.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
