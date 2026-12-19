"""One call from a site and a pack to the merged scatter and its check.

A build that adds terrain after the editor's ground knows the pack (and the site's
bands) early but places only once, on the final ground: `regional_scatter(...,
deferred=True)` makes the choice and keeps the site, `placed` places it later.
"""

from __future__ import annotations

from collections.abc import Sequence
from dataclasses import dataclass, field, replace

from stb_plus.scatter.check import scatter_problems
from stb_plus.scatter.grass_maps import build_grass_maps
from stb_plus.scatter.layer import PlacementLayer, layer_of
from stb_plus.scatter.lods import FAR_SUFFIX, far_card
from stb_plus.scatter.merge import ScatterMesh, merge
from stb_plus.scatter.pack import ScatterPack, load_scatter_pack
from stb_plus.scatter.place import Placement, Site, place
from stb_plus.scatter.region import PackChoice, Regions, choose_pack, load_regions
from stb_plus.scatter.shapes import Shape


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
        placed: False while the pack is chosen but nothing is placed yet (no meshes).
        layer: the placement layer the meshes were merged from, which the `.stbg` handoff
            writes from too; None while nothing is placed.
        density_scale: the preset's share of each rule's density, kept so the handoff can
            draw the grass maps again on the terrain's grid.

    """

    pack: ScatterPack
    meshes: list[ScatterMesh]
    counts: dict[str, int]
    site: Site = field(repr=False)
    choice: PackChoice | None = None
    placed: bool = True
    layer: PlacementLayer | None = None
    density_scale: float = 1.0

    def shapes(self, kind: str) -> list[Shape]:
        """The variants of `kind`'s meshes: its rule's shapes, or their far cards for `<kind>_lod1`.

        Raises KeyError for a kind the pack has no rule for.
        """
        near = kind.removesuffix(FAR_SUFFIX)
        rule = next((r for r in self.pack.settings.rules if r.kind == near), None)
        if rule is None:
            raise KeyError(f"no scatter rule for kind {kind!r}")
        shapes = self.pack.shapes(rule)
        return shapes if near == kind else [far_card(shape) for shape in shapes]

    def problems(self) -> list[str]:
        """The output check's findings (see `scatter_problems`); empty when it passes."""
        return scatter_problems(self.meshes, self.site.keepout)


def build_scatter(
    pack: ScatterPack, site: Site, choice: PackChoice | None = None, density_scale: float = 1.0
) -> ScatterBuild:
    """Places every rule of `pack` on `site` and merges the instances.

    `choice` records how the pack was picked (`choose_pack`), for the export report;
    `density_scale` is the share of each rule's placements kept (a preset's density).
    """
    # Step 1: place once; the layer is what every writer reads.
    layer = layer_of(
        place(pack.settings, site, density_scale),
        build_grass_maps(pack.settings, site, density_scale),
    )
    # Step 2: the kn5's merged meshes, from the layer.
    meshes = kn5_meshes(layer, pack)
    return ScatterBuild(
        pack, meshes, layer.counts, site, choice, layer=layer, density_scale=density_scale
    )


def kn5_meshes(layer: PlacementLayer, pack: ScatterPack) -> list[ScatterMesh]:
    """The merged meshes of every instance set of `layer`, kind by kind in rule order."""
    meshes: list[ScatterMesh] = []
    for instances in layer.sets:
        shapes = pack.shapes(instances.placement.rule)
        meshes += merge(instances.placement, shapes) + far_meshes(instances.placement, shapes)
    return meshes


def far_meshes(placement: Placement, shapes: list[Shape]) -> list[ScatterMesh]:
    """The far cards of `placement`'s instances, as kind `<kind>_lod1`; none without a far band.

    They stand where the near cards do and draw from the rule's `lod_out_m` to its
    `far_lod_out_m`.
    """
    rule = placement.rule
    if rule.far_lod_out_m <= rule.lod_out_m:
        return []
    far_rule = replace(rule, kind=rule.kind + FAR_SUFFIX, lod_out_m=rule.far_lod_out_m)
    far = [far_card(shape) for shape in shapes]
    return merge(replace(placement, rule=far_rule), far, lod_in_m=rule.lod_out_m)


def placed(scatter: ScatterBuild, density_scale: float = 1.0) -> ScatterBuild:
    """`scatter` placed on its own site with its own pack, if it is not placed yet.

    `density_scale` is the share of each rule's placements kept (a preset's density).
    """
    if scatter.placed:
        return scatter
    return build_scatter(scatter.pack, scatter.site, scatter.choice, density_scale)


def regional_scatter(
    tags: Sequence[str], site: Site, regions: Regions | None = None, *, deferred: bool = False
) -> ScatterBuild:
    """The scatter of the pack the track's region picks, placed on `site`.

    The region comes from the track's `tags`, then the land cover at the road edges
    (when the site has land cover), then the registry's default (`choose_pack`).
    `regions` is the registry; None reads the repository's. When `deferred`, the
    pack is chosen and the site kept, but nothing is placed yet (see `placed`).
    """
    # Step 1: the land cover right round the road, where the scatter grows.
    classes = None
    if site.classes_at is not None:
        classes = site.classes_at(site.edges[:, 0], site.edges[:, 1])
    # Step 2: the pack, then the scatter.
    choice = choose_pack(regions or load_regions(), tags, classes)
    pack = load_scatter_pack(choice.folder)
    if deferred:
        return ScatterBuild(pack, [], {}, site, choice, placed=False)
    return build_scatter(pack, site, choice)
