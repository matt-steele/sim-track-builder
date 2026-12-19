"""The decal dressing of a build: place on the footprints, drape, and keep as a scatter build."""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import replace

import numpy as np

from stb_plus.decals.mesh import KIND, decal_meshes
from stb_plus.decals.place import place_decals
from stb_plus.scatter import ScatterBuild


def decal_dressing(
    scatter: ScatterBuild, footprints: Mapping[str, np.ndarray], density_scale: float = 1.0
) -> ScatterBuild | None:
    """The decals round `footprints` as a scatter build holding only decal meshes.

    It shares `scatter`'s pack (the atlas and its look) and site (the ground the decals
    were draped on). None when the pack has no decal rules or no decal fits. The count
    of decals is under `counts["decal"]`.
    """
    # Step 1: the pack's rules and where they put decals.
    settings = scatter.pack.decals
    if settings is None:
        return None
    placement = place_decals(settings, footprints, scatter.site, density_scale)
    # Step 2: drape them and merge.
    meshes = decal_meshes(placement, settings, scatter.site.ground, scatter.site.keepout)
    if not meshes:
        return None
    counts = {KIND: sum(mesh.instances for mesh in meshes)}
    return replace(scatter, meshes=meshes, counts=counts, layer=None, placed=True)
