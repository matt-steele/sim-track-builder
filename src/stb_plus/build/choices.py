"""The choices a person makes before a build: region, run-off bands, preset and stages.

One model for every front end (FR-29): the Blender panel and the command line both
turn their inputs into a `BuildChoices`, and both build through `planned`, so the
same choices give the same package whichever was used.

The region and the band scheme are picked from the track's tags (`scatter.region`,
`runoff.bands`), so a choice is applied by rewriting those tags on a copy of the
document: the pick then runs as it always does, with no second code path. The stage
toggles drop a dressing stage's output from the finished plan.
"""

from __future__ import annotations

import copy
from dataclasses import dataclass, field, replace
from typing import TYPE_CHECKING, Any

from stb_plus.build.plan import BuildPlan, prepare
from stb_plus.build.scatter_terrain import terrain_and_scatter
from stb_plus.presets import PRESET_NAMES, load_presets
from stb_plus.runoff import SCHEMES
from stb_plus.scatter import load_regions, track_tags

if TYPE_CHECKING:
    from stb_plus.core import TrackPackage
    from stb_plus.terrain import TerrainSources

AUTO = "auto"
"""The choice that leaves the pick to the track (its tags, land cover, the default)."""
STAGES = {
    "terrain": "Terrain beyond the editor's ground",
    "edges": "Kerbs and barriers",
    "runoff": "Run-off surfaces, painted bands and service roads",
    "scatter": "Scatter: rocks, shrubs, grass and band trees",
    "props": "Trackside props: boards, posts, hoardings, gantry",
}
"""Dressing stages a build can leave out, by id, with what each adds."""
PLAN_FIELDS = ("edges", "runoff", "scatter", "props")
"""Stages whose output is a `BuildPlan` field of the same name (terrain has its sources)."""


class ChoiceError(ValueError):
    """A choice names a region, scheme, preset or stage that does not exist."""


@dataclass(frozen=True)
class BuildChoices:
    """What one build is asked for; the defaults reproduce a plain build.

    Attributes:
        region: scatter and ground region name (`arid`, `temperate`) or `AUTO`.
        bands: run-off band scheme name (`green`, `blue_red`) or `AUTO`.
        preset: `low`, `medium` or `high`; None means the presets file's default.
        skip: ids of `STAGES` to leave out.

    """

    region: str = AUTO
    bands: str = AUTO
    preset: str | None = None
    skip: frozenset[str] = field(default_factory=frozenset)


@dataclass(frozen=True)
class ChoiceLists:
    """Every value a front end may offer, read from the core's own registries.

    Attributes:
        regions: region names in the registry's trial order.
        bands: band scheme names in trial order.
        presets: preset names, and `default_preset` the one used when none is picked.
        stages: (id, description) of each stage that can be left out.

    """

    regions: tuple[str, ...]
    bands: tuple[str, ...]
    presets: tuple[str, ...]
    default_preset: str
    stages: tuple[tuple[str, str], ...]


def choice_lists() -> ChoiceLists:
    """The values the panel and the command line offer (UI ids come from the core)."""
    regions = tuple(region.name for _, region in load_regions().packs)
    return ChoiceLists(
        regions=regions,
        bands=tuple(scheme.name for scheme in SCHEMES),
        presets=PRESET_NAMES,
        default_preset=load_presets().get().name,
        stages=tuple(STAGES.items()),
    )


def check_choices(choices: BuildChoices) -> None:
    """Raises ChoiceError naming the first region, scheme or stage not on offer.

    The preset is checked where it is read (`PresetSet.get` raises PresetError).
    """
    lists = choice_lists()
    if choices.region not in (AUTO, *lists.regions):
        raise ChoiceError(f"no region {choices.region!r} (have {', '.join(lists.regions)})")
    if choices.bands not in (AUTO, *lists.bands):
        raise ChoiceError(f"no band scheme {choices.bands!r} (have {', '.join(lists.bands)})")
    unknown = sorted(choices.skip - set(STAGES))
    if unknown:
        raise ChoiceError(f"no stage {', '.join(unknown)} (have {', '.join(STAGES)})")


def chosen_document(document: dict[str, Any], choices: BuildChoices) -> dict[str, Any]:
    """A copy of `document` whose tags pick the chosen region and band scheme.

    Every tag that would pick another region (or scheme) is taken out and one that
    picks the chosen one is put first; `AUTO` leaves that kind of tag alone. The
    original document is not changed. Raises ChoiceError for an unknown name.
    """
    # Step 1: nothing to rewrite when both picks stay with the track.
    check_choices(choices)
    if choices.region == AUTO and choices.bands == AUTO:
        return document
    # Step 2: the tags each kind of choice owns, and the tag that picks the choice.
    tags = list(track_tags(document))
    added: list[str] = []
    if choices.region != AUTO:
        owned, tag = _region_tags(choices.region)
        tags, added = [t for t in tags if t.lower() not in owned], [*added, tag]
    if choices.bands != AUTO:
        owned, tag = _scheme_tags(choices.bands)
        tags, added = [t for t in tags if t.strip().lower() not in owned], [*added, tag]
    # Step 3: the copy, with the tags written where `track_tags` reads them.
    chosen = copy.deepcopy(document)
    details = chosen.setdefault("meta", {}).setdefault("details", {})
    details["tags"] = added + tags
    return chosen


def _region_tags(name: str) -> tuple[frozenset[str], str]:
    """(every region's tags, the chosen region's tag that no other region has)."""
    regions = [region for _, region in load_regions().packs]
    owned = frozenset().union(*(region.tags for region in regions))
    chosen = next(region for region in regions if region.name == name)
    others = frozenset().union(*(r.tags for r in regions if r.name != name))
    unique = sorted(chosen.tags - others)
    if not unique:
        raise ChoiceError(f"region {name!r} has no tag of its own to pick it by")
    return owned, name if name in unique else unique[0]


def _scheme_tags(name: str) -> tuple[frozenset[str], str]:
    """(every band scheme's tags, the chosen scheme's first tag)."""
    owned = frozenset(tag for scheme in SCHEMES for tag in scheme.tags)
    chosen = next(scheme for scheme in SCHEMES if scheme.name == name)
    return owned, chosen.tags[0]


def without_stages(plan: BuildPlan, skip: frozenset[str]) -> BuildPlan:
    """`plan` without the output of the dressing stages in `skip`.

    The other stages keep what they did with the left-out one in place (the scatter
    still keeps clear of prop spots), so a toggle removes a stage's meshes without
    moving anything else. The editor's own meshes a stage covered stay drawn.
    """
    dropped: dict[str, Any] = {name: None for name in PLAN_FIELDS if name in skip}
    return replace(plan, **dropped) if dropped else plan


def planned(
    document: dict[str, Any],
    package: TrackPackage,
    choices: BuildChoices,
    terrain: TerrainSources | None = None,
) -> BuildPlan:
    """The build plan for `document` with `choices` applied: what every build builds.

    `terrain` gives the terrain's sources; None, or "terrain" in `choices.skip`,
    builds none. Raises ChoiceError or PresetError for a choice that is not on offer.
    """
    # Step 1: the choices that act through the document, then the plan and preset.
    chosen = chosen_document(document, choices)
    preset = load_presets().get(choices.preset)
    plan = replace(prepare(chosen, package), preset=preset)
    # Step 2: the terrain (with the scatter placed again on it), then the toggles.
    if terrain is not None and "terrain" not in choices.skip:
        plan = terrain_and_scatter(plan, package, terrain)
    return without_stages(plan, choices.skip)
