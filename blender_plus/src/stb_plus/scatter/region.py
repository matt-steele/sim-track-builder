"""Which scatter pack a track gets: picked by its region, from its tags or its land cover.

Each scatter pack says in its `pack.json` which region it dresses (`region`: a name,
the track tags that ask for it and the WorldCover classes it belongs on). The
registry (`assets/packs/scatter_regions.json`) lists the packs in the order they are
tried and names the default. A track's own tags (`meta.details.tags`, set by its
author) decide first; then the land cover round the road, when the terrain brought
it; then the default. So a fictional desert track tagged "desert" keeps the desert
pack wherever its coordinates fall, and an untagged real track follows its ground.
"""

from __future__ import annotations

import json
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import Any

import numpy as np

from stb_plus.core import MANIFEST
from stb_plus.scatter.rules import RuleError

PACKS_ROOT = Path(__file__).resolve().parents[3] / "assets" / "packs"
"""The folder holding every pack in the repository checkout."""
REGISTRY = PACKS_ROOT / "scatter_regions.json"
"""The registry of scatter packs by region."""
REGION_KEY = "region"
"""Key of a scatter pack's region in its manifest."""
UNKNOWN_CLASS = 0
"""WorldCover's no-data code: such samples say nothing about the region."""
BY_TAGS, BY_LAND_COVER, BY_DEFAULT = "tags", "land cover", "default"
"""How a pack was chosen, as the export report says it."""
BIOME_KEY = "biome"
"""Key of the editor's saved biome in `meta.details`; empty or missing is Auto."""
KEEP_TREES, REPLACE_TREES = "keep", "replace"
"""What a region does with the editor's tree cards (`editorTrees`): keep them drawn, or
hide them because the pack's own band trees stand in for them."""


@dataclass(frozen=True)
class Region:
    """What a scatter pack dresses.

    Attributes:
        name: the region's name (arid, temperate, ...).
        tags: track tags (lower case) that ask for this pack.
        land_cover: WorldCover classes this region's ground is made of.
        replaces_trees: whether the editor's tree cards are hidden for the pack's own
            (`editorTrees` "replace"; the default is "keep").

    """

    name: str
    tags: frozenset[str]
    land_cover: frozenset[int]
    replaces_trees: bool = False


@dataclass(frozen=True)
class Regions:
    """The registry: every scatter pack in trial order, with its region, and the default.

    Attributes:
        packs: (folder, region) of each pack, in the order ties go.
        default: folder of the pack used when neither tags nor land cover decide.
        min_share: share of the known land-cover samples a region needs to win.

    """

    packs: tuple[tuple[Path, Region], ...]
    default: Path
    min_share: float


@dataclass(frozen=True)
class PackChoice:
    """The pack a track gets and why.

    Attributes:
        folder: the scatter pack's folder.
        region: its region's name.
        reason: BY_TAGS, BY_LAND_COVER or BY_DEFAULT.
        tags: the track's tags it was chosen with, kept so a later choice
            (with land cover) gives tags the same precedence.

    """

    folder: Path
    region: str
    reason: str
    tags: tuple[str, ...] = ()

    def summary(self) -> dict[str, str]:
        """The choice as the export report shows it: pack, region and reason."""
        return {"pack": self.folder.name, "region": self.region, "reason": self.reason}


def region_from(manifest: Mapping[str, Any]) -> Region:
    """The region of a scatter pack `manifest`. Raises RuleError if it is missing or bad."""
    section = manifest.get(REGION_KEY)
    if not isinstance(section, Mapping):
        raise RuleError(f"the pack has no {REGION_KEY!r} section")
    name, tags, cover = section.get("name"), section.get("tags"), section.get("landCover")
    if not isinstance(name, str) or not name:
        raise RuleError(f"region name must be a name, got {name!r}")
    if not isinstance(tags, list) or not all(isinstance(t, str) and t for t in tags):
        raise RuleError(f"region tags must be a list of names, got {tags!r}")
    if not isinstance(cover, list) or not all(_is_class(c) for c in cover):
        raise RuleError(f"region landCover must be land-cover codes 1 to 255, got {cover!r}")
    trees = section.get("editorTrees", KEEP_TREES)
    if trees not in (KEEP_TREES, REPLACE_TREES):
        raise RuleError(f"region editorTrees must be {KEEP_TREES!r} or {REPLACE_TREES!r}")
    lowered = frozenset(t.lower() for t in tags)
    return Region(name, lowered, frozenset(cover), trees == REPLACE_TREES)


def load_regions(path: Path = REGISTRY) -> Regions:
    """The registry at `path`, each pack's region read from its manifest.

    Raises RuleError when the registry or a pack's region is bad, or the default is
    not one of the listed packs.
    """
    # Step 1: the registry itself.
    registry = json.loads(path.read_text(encoding="utf-8"))
    names, default = registry.get("packs"), registry.get("default")
    share = registry.get("minLandCoverShare")
    if not isinstance(names, list) or not names or len(set(names)) != len(names):
        raise RuleError(f"packs must be one or more unique pack names, got {names!r}")
    if default not in names:
        raise RuleError(f"default {default!r} is not one of the packs {names}")
    if isinstance(share, bool) or not isinstance(share, int | float) or not 0 < share <= 1:
        raise RuleError(f"minLandCoverShare must be above 0 and at most 1, got {share!r}")
    # Step 2: each pack's region, from its own manifest.
    packs = []
    for name in names:
        folder = path.parent / str(name)
        manifest = json.loads((folder / MANIFEST).read_text(encoding="utf-8"))
        packs.append((folder, region_from(manifest)))
    return Regions(tuple(packs), path.parent / str(default), float(share))


def choose_pack(
    regions: Regions, tags: Sequence[str], classes: np.ndarray | None = None
) -> PackChoice:
    """The pack for a track with `tags` and land-cover `classes` sampled round its road.

    Tags decide first: the first pack (registry order) one of whose tags the track
    has. Then land cover: the region holding the largest share of the known samples,
    if that share reaches `min_share` (ties go to the earlier pack). Else the default.
    """
    # Step 1: the author's tags.
    wanted = tuple(t.lower() for t in tags)
    for folder, region in regions.packs:
        if region.tags & set(wanted):
            return PackChoice(folder, region.name, BY_TAGS, wanted)
    # Step 2: the ground round the road, ignoring places with no data.
    known = np.asarray(classes if classes is not None else (), dtype=np.int64)
    known = known[known != UNKNOWN_CLASS]
    if len(known):
        shares = [float(np.isin(known, sorted(r.land_cover)).mean()) for _, r in regions.packs]
        best = int(np.argmax(shares))
        if shares[best] >= regions.min_share:
            folder, region = regions.packs[best]
            return PackChoice(folder, region.name, BY_LAND_COVER, wanted)
    # Step 3: nothing decided.
    region = dict(regions.packs)[regions.default]
    return PackChoice(regions.default, region.name, BY_DEFAULT, wanted)


def track_tags(document: Mapping[str, Any]) -> tuple[str, ...]:
    """The track's tags from its document (`meta.details.tags`); empty when it has none."""
    meta = document.get("meta")
    details = meta.get("details") if isinstance(meta, Mapping) else None
    tags = details.get("tags") if isinstance(details, Mapping) else None
    if not isinstance(tags, list):
        return ()
    return tuple(t for t in tags if isinstance(t, str) and t)


def track_biome(document: Mapping[str, Any]) -> str:
    """The biome the author picked in the editor (`meta.details.biome`), lower case.

    Empty when the track has none (the editor's Auto). The name is not checked against
    the registry here: a save may name a biome this build has no pack for.
    """
    meta = document.get("meta")
    details = meta.get("details") if isinstance(meta, Mapping) else None
    biome = details.get(BIOME_KEY) if isinstance(details, Mapping) else None
    return biome.strip().lower() if isinstance(biome, str) else ""


def _is_class(code: Any) -> bool:
    """Whether `code` is a WorldCover class code (a whole number 1 to 255, not no-data)."""
    return isinstance(code, int) and not isinstance(code, bool) and 0 < code <= 255
