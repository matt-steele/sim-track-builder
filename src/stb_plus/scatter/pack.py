"""The scatter pack: a style pack whose manifest also carries the scatter rules.

The pack is checked like every other (licence, listed files, checksums) by
`stb_plus.core.load_pack`; the rules come from the same `pack.json`.
"""

from __future__ import annotations

import json
from dataclasses import dataclass
from pathlib import Path

from stb_plus.core import MANIFEST, StylePack, load_pack
from stb_plus.scatter.rules import RuleError, ScatterSettings, settings_from

DEFAULT_PACK = Path(__file__).resolve().parents[3] / "assets" / "packs" / "tier2_scatter_desert"
"""The desert scatter pack in the repository checkout."""


@dataclass(frozen=True)
class ScatterPack:
    """A loaded scatter pack: its textures and licence, and its rules."""

    style: StylePack
    settings: ScatterSettings

    def tile_m(self, texture: str) -> float:
        """Metres per repeat of the texture with role `texture`."""
        return self.style.textures[texture].tile_m


def load_scatter_pack(folder: Path = DEFAULT_PACK) -> ScatterPack:
    """The scatter pack in `folder`.

    Raises ValueError when the pack may not ship, and RuleError (a ValueError) when
    its rules are bad or name a texture the pack does not have.
    """
    style = load_pack(folder)
    settings = settings_from(json.loads((folder / MANIFEST).read_text(encoding="utf-8")))
    missing = sorted({r.texture for r in settings.rules} - set(style.textures))
    if missing:
        raise RuleError(f"rules name textures the pack lacks: {missing}")
    return ScatterPack(style, settings)
