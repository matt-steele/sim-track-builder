"""The editor's trees: its tree bands for the scatter, and its tree cards to hide.

The editor draws its tree bands (the document's `scenery`) as `TREES_<n>` card meshes
of round green broadleaf trees and conifers. On a region whose scatter pack replaces
them (an arid pack, `editorTrees` "replace"), those meshes are hidden by their render
flags and the pack's band trees (rule `bands`) stand in the same bands instead: same
side of the road, same stretch of the lap, same distance out.
"""

from __future__ import annotations

from collections.abc import Mapping
from typing import Any

import numpy as np

from stb_plus.build.road import RoadGrid
from stb_plus.core import Node, TrackPackage
from stb_plus.scatter import SPECIES, BandLookup, BandMix, MixLookup, ScatterBuild

TREES_PREFIX = "TREES_"
"""Name prefix of the editor's tree card meshes (`TREES_4`)."""
RIGHT, LEFT = "right", "left"
"""Band sides; the site's road edges hold every row's right edge, then every left edge."""


def band_lookup(document: Mapping[str, Any], grid: RoadGrid) -> BandLookup | None:
    """The document's tree bands as a lookup on the scatter site's road edges; None if none.

    A point is in a band when its nearest road edge point is on the band's side, within
    its `sRange` (which wraps past the start line when it runs backwards on a closed
    lap), and it stands `fromRoadM` to `fromRoadM + depthM` from that edge.
    """
    # Step 1: each band as (side, s from, s to, nearest, farthest).
    bands = [
        (b["side"], *map(float, b["sRange"]), float(b["fromRoadM"]),
         float(b["fromRoadM"]) + float(b["depthM"]))
        for b in document.get("scenery", [])
        if isinstance(b, Mapping) and b.get("side") in (RIGHT, LEFT)
    ]  # fmt: skip
    if not bands:
        return None
    rows = len(grid.s)

    def in_band(edge: np.ndarray, distance: np.ndarray) -> np.ndarray:
        """Whether each point (nearest edge index, distance from it) is in any band."""
        # Step 2: side and lap distance of each point's nearest edge point.
        side = np.where(edge < rows, RIGHT, LEFT)
        s = grid.s[edge % rows]
        inside = np.zeros(len(edge), dtype=bool)
        for band_side, start, end, near, far in bands:
            along = (s >= start) & (s <= end) if start <= end else (s >= start) | (s <= end)
            inside |= (side == band_side) & along & (distance >= near) & (distance <= far)
        return inside

    return in_band


def replaces_editor_trees(scatter: ScatterBuild | None) -> bool:
    """Whether the scatter's band trees stand in for the editor's tree cards.

    Only when the pack replaces them and the document has tree bands for its trees to
    stand in: with no bands, hiding the editor's cards would leave no trees at all.
    """
    return scatter is not None and scatter.pack.replaces_trees and scatter.site.in_band is not None


def hidden_trees(scatter: ScatterBuild | None, package: TrackPackage) -> list[str]:
    """Names of the editor's tree meshes to hide: all of them when the pack replaces them."""
    if not replaces_editor_trees(scatter):
        return []
    return sorted(
        node.name
        for model in package.models
        for node, _ in model.kn5.root.walk()
        if node.mesh is not None and node.name.startswith(TREES_PREFIX)
    )


def hidden_drawn_problems(nodes: list[Node], hidden: frozenset[str]) -> list[str]:
    """Hidden editor tree meshes among `nodes` that still draw (render flags left set)."""
    return [
        f"editor tree mesh {node.name} is hidden but still drawn"
        for node in nodes
        if node.mesh is not None
        and node.name in hidden
        and node.name.startswith(TREES_PREFIX)
        and (node.mesh.visible or node.mesh.renderable)
    ]


def band_mix_lookup(document: Mapping[str, Any], grid: RoadGrid) -> MixLookup | None:
    """The document's tree bands as a density and species mix at each point; None if none.

    Where bands overlap the first in the document wins. Outside every band the density
    and the mix are zero. A band's mix is normalised to shares that add up to one.
    """
    # Step 1: each band's lookup, with its density and mix.
    bands = [b for b in document.get("scenery", []) if isinstance(b, Mapping)]
    inside = [band_lookup({"scenery": [b]}, grid) for b in bands]
    if not any(inside):
        return None
    mixes = [_shares(b.get("mix", {})) for b in bands]

    def mix_at(edge: np.ndarray, distance: np.ndarray) -> BandMix:
        """The density and mix of the band each point stands in."""
        density = np.zeros(len(edge))
        shares = np.zeros((len(edge), len(SPECIES)))
        free = np.ones(len(edge), dtype=bool)
        for band, there, share in zip(bands, inside, mixes, strict=True):
            hit = free & there(edge, distance) if there else np.zeros(len(edge), dtype=bool)
            density[hit] = float(band.get("densityPerHa", 0.0))
            shares[hit] = share
            free &= ~hit
        return BandMix(density, shares)

    return mix_at


def _shares(mix: Mapping[str, Any]) -> np.ndarray:
    """A band's mix as shares of its species in `SPECIES` order, adding up to one."""
    raw = np.array([max(float(mix.get(name, 0.0)), 0.0) for name in SPECIES])
    total = raw.sum()
    return raw / total if total > 0.0 else raw
