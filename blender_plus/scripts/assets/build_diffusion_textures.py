"""Draws the energy diffusion layer and urethane sheet textures of the edges pack.

    python scripts/assets/build_diffusion_textures.py assets/packs/tier2_edges

Unlike the pack's other textures these have no downloaded source: they are drawn here
from flat colours, a little grain and generic shapes (no brand, no lettering), encoded
to BC1 DDS beside the manifest, and their sha256 is written into the manifest entries
that carry a `procedural` block. Run it after changing a drawing; commit the result
with the manifest.
"""

from __future__ import annotations

import hashlib
import json
import sys
from collections.abc import Callable
from pathlib import Path

import numpy as np

from stb_plus.core import MANIFEST
from stb_plus.core.dds_encode import encode_dds

SIDE_PX = 256
"""Side of every drawn texture, a power of two as AC1 wants."""
GRAIN = 6.0
"""Strength of the per-pixel grain, 0..255 levels."""
SEED = 20261221
"""Seed of the grain, so a rebuild writes the same bytes."""
CRASH_GREY = (150, 152, 154)
"""The crash layers' uninterrupted grey urethane."""
STANDOFF_RED = (178, 34, 28)
"""The standoff blocks' red."""
URETHANE_BLACK = (28, 28, 30)
"""The tyre wall's bolted urethane sheet."""
BOLT_GREY = (120, 122, 126)
"""A bolt head on the sheet."""
SEAM_PX = 2
"""Width of a panel joint or edge line, pixels."""
BOLT_RADIUS_PX = 7
"""Radius of a bolt head, pixels."""
BOLTS_PER_SIDE = 2
"""Bolts along and across one tile of the sheet."""
AD_BLUE = (30, 70, 150)
"""The generic advertising panel's colour."""
AD_WHITE = (236, 236, 232)
"""The generic advertising panel's stripe."""
AD_STRIPES = 4
"""Stripes across the generic advertising panel."""


def base(colour: tuple[int, int, int], rng: np.random.Generator) -> np.ndarray:
    """A square of `colour` with per-pixel grain, uint8 (height, width, 3)."""
    flat = np.broadcast_to(np.array(colour, dtype=np.float64), (SIDE_PX, SIDE_PX, 3))
    grain = rng.normal(0.0, GRAIN, (SIDE_PX, SIDE_PX, 1))
    return np.clip(flat + grain, 0, 255).astype(np.uint8)


def crash(rng: np.random.Generator) -> np.ndarray:
    """Plain grey urethane with a joint line along the tile's top and bottom edge."""
    image = base(CRASH_GREY, rng)
    image[:SEAM_PX] = image[-SEAM_PX:] = np.array(CRASH_GREY) // 2
    return image


def standoff(rng: np.random.Generator) -> np.ndarray:
    """Red urethane with a darker rim round the tile."""
    image = base(STANDOFF_RED, rng)
    rim = np.array(STANDOFF_RED) * 6 // 10
    image[:SEAM_PX] = image[-SEAM_PX:] = rim
    image[:, :SEAM_PX] = image[:, -SEAM_PX:] = rim
    return image


def bolts(image: np.ndarray) -> None:
    """Round bolt heads, `BOLTS_PER_SIDE` across and along `image`, drawn in place."""
    rows, cols = np.mgrid[0:SIDE_PX, 0:SIDE_PX]
    step = SIDE_PX // BOLTS_PER_SIDE
    for r in range(BOLTS_PER_SIDE):
        for c in range(BOLTS_PER_SIDE):
            centre = (r * step + step // 2, c * step + step // 2)
            inside = (rows - centre[0]) ** 2 + (cols - centre[1]) ** 2 <= BOLT_RADIUS_PX**2
            image[inside] = BOLT_GREY


def urethane(rng: np.random.Generator) -> np.ndarray:
    """Black urethane sheet, a panel joint on its edge and bolt heads in a repeating grid."""
    image = base(URETHANE_BLACK, rng)
    image[:SEAM_PX] = image[-SEAM_PX:] = np.array(URETHANE_BLACK) * 2
    bolts(image)
    return image


def crash_ad(rng: np.random.Generator) -> np.ndarray:
    """Grey urethane with a generic blue and white striped panel: no brand, no lettering."""
    image = base(CRASH_GREY, rng)
    band = SIDE_PX // (2 * AD_STRIPES)
    top, bottom = SIDE_PX // 4, 3 * SIDE_PX // 4
    for stripe in range(AD_STRIPES):
        left = SIDE_PX // 8 + stripe * band * 3 // 2
        colour = AD_BLUE if stripe % 2 == 0 else AD_WHITE
        image[top:bottom, left : left + band] = colour
    return image


DRAWINGS: dict[str, Callable[[np.random.Generator], np.ndarray]] = {
    "crash": crash,
    "standoff": standoff,
    "crashAd": crash_ad,
    "urethane": urethane,
}
"""Each procedural pack role and the function that draws it."""


def build(entry: dict, folder: Path) -> bytes:
    """Draws the texture of manifest `entry` (a role of `DRAWINGS`), writes and returns its DDS."""
    rng = np.random.default_rng(SEED)
    data = encode_dds(np.ascontiguousarray(DRAWINGS[entry["role"]](rng)), entry["format"])
    (folder / entry["file"]).write_bytes(data)
    return data


def main(argv: list[str]) -> int:
    """Redraws every procedural texture of the pack folder `argv[0]`; returns the exit code."""
    folder = Path(argv[0])
    manifest = json.loads((folder / MANIFEST).read_text(encoding="utf-8"))
    for texture in manifest["textures"]:
        if "procedural" not in texture:
            continue
        data = build(texture, folder)
        texture["sha256"] = hashlib.sha256(data).hexdigest()
        print(f"{texture['file']}: {len(data)} bytes")
    (folder / MANIFEST).write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
