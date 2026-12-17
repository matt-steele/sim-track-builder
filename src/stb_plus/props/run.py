"""One call from the document, the built road and a site to the merged props and their check."""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any

import numpy as np

from stb_plus.library import MODELS, Catalogue, build_model, load_catalogue
from stb_plus.props.check import board_problems, props_problems
from stb_plus.props.config import PropSettings, load_settings
from stb_plus.props.fit import Footprint
from stb_plus.props.meshes import PropsMesh, UvLayout, merge_props
from stb_plus.props.place import Placement, Sites, place_props, split
from stb_plus.props.shadows import SKIPPED, contact_shadows
from stb_plus.props.track import Track, track_from
from stb_plus.scatter import Site


@dataclass(frozen=True)
class PropsBuild:
    """The placed props, their merged meshes and what they were checked against.

    Attributes:
        placement: every placed prop and the skipped slots per rule.
        meshes: merged meshes, high and low variants, by group, chunk and material.
        catalogue: the library catalogue the meshes' materials come from.
        settings: the rules used.
        site: what placement read, kept so the output check probes the same surfaces.
        track: the road and corners placement read, kept so the board check measures on it.
        verge: the site braking boards stood on (run-off is ground for them).

    """

    placement: Placement
    meshes: list[PropsMesh]
    catalogue: Catalogue = field(repr=False)
    settings: PropSettings = field(repr=False)
    site: Site = field(repr=False)
    track: Track = field(repr=False)
    verge: Site = field(repr=False)

    def problems(self) -> list[str]:
        """The output check's findings (see `props_problems`); empty when it passes."""
        boards = (self.verge.keepout, self.placement.props)
        problems = props_problems(self.meshes, self.site.keepout, self.settings.overhead_m, boards)
        return problems + board_problems(self.placement.props, self.track, self.settings)


def footprints() -> dict[str, Footprint]:
    """Every library model's plan rectangle, from the bounds of its high variant."""
    out = {}
    for name in MODELS:
        low, high = build_model(name).bounds()
        out[name] = Footprint(float(low[0]), float(high[0]), float(low[2]), float(high[2]))
    return out


def build_props(
    document: dict[str, Any],
    s: np.ndarray,
    edges: np.ndarray,
    site: Site | Sites,
) -> PropsBuild:
    """The repository's rules placed on `site` and merged.

    A plain `site` serves every prop; `Sites` gives braking boards their own (T-107).

    `s` and `edges` describe the built road: per row its distance and (right, left)
    edge points in plan (n, 2, 2).
    """
    # Step 1: the rules, the track and the placement.
    settings = load_settings()
    track = track_from(document, s, edges, settings.kink_deg)
    main, verge = split(site)
    placement = place_props(settings, track, site, footprints())
    # Step 2: contact shadows draped on the same ground; left-out ones are counted.
    shadows, skipped = contact_shadows(placement.props, main, settings.contact_shadow)
    if skipped:
        placement.skipped[SKIPPED] = skipped
    # Step 3: library models and shadows merged per group, chunk and material.
    catalogue = load_catalogue()
    layout = UvLayout(lambda m: catalogue.materials[m].tile_m, catalogue.grid_of)
    meshes = merge_props(placement.props, settings.chunk_m, layout, shadows)
    return PropsBuild(placement, meshes, catalogue, settings, main, track, verge)
