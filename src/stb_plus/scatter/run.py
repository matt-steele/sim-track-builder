"""One call from a site and a pack to the merged scatter and its check."""

from __future__ import annotations

from dataclasses import dataclass, field

from stb_plus.scatter.check import scatter_problems
from stb_plus.scatter.merge import ScatterMesh, merge
from stb_plus.scatter.pack import ScatterPack
from stb_plus.scatter.place import Site, place


@dataclass(frozen=True)
class ScatterBuild:
    """The merged scatter meshes, the pack they draw with and the site they were checked on.

    Attributes:
        pack: textures, licence and rules.
        meshes: merged meshes, kind by kind in rule order, chunks in order.
        counts: instances placed per kind.
        site: what placement read, kept so the output check probes the same surfaces.

    """

    pack: ScatterPack
    meshes: list[ScatterMesh]
    counts: dict[str, int]
    site: Site = field(repr=False)

    def problems(self) -> list[str]:
        """The output check's findings (see `scatter_problems`); empty when it passes."""
        return scatter_problems(self.meshes, self.site.keepout)


def build_scatter(pack: ScatterPack, site: Site) -> ScatterBuild:
    """Places every rule of `pack` on `site` and merges the instances."""
    meshes: list[ScatterMesh] = []
    counts = {}
    for placement in place(pack.settings, site):
        meshes += merge(placement, pack.tile_m(placement.rule.texture))
        counts[placement.rule.kind] = len(placement.positions)
    return ScatterBuild(pack, meshes, counts, site)
