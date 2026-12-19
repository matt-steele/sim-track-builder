"""One call from the document, the built road and a site to the merged props and their check."""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any

import numpy as np

from stb_plus.library import Catalogue, load_catalogue
from stb_plus.props.check import props_problems, props_warnings
from stb_plus.props.decor import decor_placement
from stb_plus.props.meshes import PropsMesh, UvLayout, merge_props
from stb_plus.props.placed import Placement
from stb_plus.props.settings import CHUNK_M, CONTACT_SHADOW
from stb_plus.props.shadows import SKIPPED, contact_shadows
from stb_plus.scatter import Site


@dataclass(frozen=True)
class PropsBuild:
    """The placed props, their merged meshes and what they were checked against.

    Attributes:
        placement: every placed prop and the decor items left as the editor drew them.
        meshes: merged meshes, high and low variants, by group, chunk and material.
        catalogue: the library catalogue the meshes' materials come from.
        site: what the props stand on, kept so the output check probes the same surfaces.

    """

    placement: Placement
    meshes: list[PropsMesh]
    catalogue: Catalogue = field(repr=False)
    site: Site = field(repr=False)

    def problems(self) -> list[str]:
        """The output check's errors (see `props_problems`); empty when it passes."""
        return props_problems(self.meshes)

    def warnings(self) -> list[str]:
        """Props low over a drivable surface (see `props_warnings`); the editor placed them."""
        return props_warnings(self.meshes, self.site.keepout)

    def replaced_meshes(self) -> list[str]:
        """The editor's drawn meshes the placed props replace, in list order."""
        return [name for prop in self.placement.props for name in prop.meshes]


def build_props(
    document: dict[str, Any],
    s: np.ndarray,
    edges: np.ndarray,
    site: Site,
) -> PropsBuild:
    """The document's decor items that have library art, placed on `site` and merged.

    `s` and `edges` describe the built road: per row its distance and (right, left)
    edge points in plan (n, 2, 2); they only give each prop its chunk along the track.
    """
    # Step 1: the decor list as placed props; the editor decided where each stands.
    placement = decor_placement(document, s, edges)
    # Step 2: contact shadows draped on the ground; left-out ones are counted.
    shadows, skipped = contact_shadows(placement.props, site, CONTACT_SHADOW)
    if skipped:
        placement.skipped[SKIPPED] = skipped
    # Step 3: library models and shadows merged per group, chunk and material.
    catalogue = load_catalogue()
    layout = UvLayout(lambda m: catalogue.materials[m].tile_m, catalogue.grid_of)
    meshes = merge_props(placement.props, CHUNK_M, layout, shadows)
    return PropsBuild(placement, meshes, catalogue, site)
