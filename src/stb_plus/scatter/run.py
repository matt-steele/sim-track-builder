"""One call from a site and a pack to the merged scatter and its check."""

from __future__ import annotations

from collections.abc import Sequence
from dataclasses import dataclass, field

from stb_plus.scatter.check import scatter_problems
from stb_plus.scatter.merge import ScatterMesh, merge
from stb_plus.scatter.pack import ScatterPack, load_scatter_pack
from stb_plus.scatter.place import Site, place
from stb_plus.scatter.region import PackChoice, Regions, choose_pack, load_regions


@dataclass(frozen=True)
class ScatterBuild:
    """The merged scatter meshes, the pack they draw with and the site they were checked on.

    Attributes:
        pack: textures, licence and rules.
        meshes: merged meshes, kind by kind in rule order, chunks in order.
        counts: instances placed per kind.
        site: what placement read, kept so the output check probes the same surfaces.
        choice: which pack the track's region picked and why; None when the pack
            was given directly.

    """

    pack: ScatterPack
    meshes: list[ScatterMesh]
    counts: dict[str, int]
    site: Site = field(repr=False)
    choice: PackChoice | None = None

    def problems(self) -> list[str]:
        """The output check's findings (see `scatter_problems`); empty when it passes."""
        return scatter_problems(self.meshes, self.site.keepout)


def build_scatter(pack: ScatterPack, site: Site, choice: PackChoice | None = None) -> ScatterBuild:
    """Places every rule of `pack` on `site` and merges the instances.

    `choice` records how the pack was picked (`choose_pack`), for the export report.
    """
    meshes: list[ScatterMesh] = []
    counts = {}
    for placement in place(pack.settings, site):
        meshes += merge(placement, pack.shapes(placement.rule))
        counts[placement.rule.kind] = len(placement.positions)
    return ScatterBuild(pack, meshes, counts, site, choice)


def regional_scatter(
    tags: Sequence[str], site: Site, regions: Regions | None = None
) -> ScatterBuild:
    """The scatter of the pack the track's region picks, placed on `site`.

    The region comes from the track's `tags`, then the land cover at the road edges
    (when the site has land cover), then the registry's default (`choose_pack`).
    `regions` is the registry; None reads the repository's.
    """
    # Step 1: the land cover right round the road, where the scatter grows.
    classes = None
    if site.classes_at is not None:
        classes = site.classes_at(site.edges[:, 0], site.edges[:, 1])
    # Step 2: the pack, then the scatter.
    choice = choose_pack(regions or load_regions(), tags, classes)
    return build_scatter(load_scatter_pack(choice.folder), site, choice)
