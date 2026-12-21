"""The choices a person makes before a build: region, preset, erosion and stages.

One model for every front end (FR-29): the Blender panel and the command line both
turn their inputs into a `BuildChoices`, and both build through `planned`, so the
same choices give the same package whichever was used.

The region is picked from the track's tags (`scatter.region`), so a choice is applied
by rewriting those tags on a copy of the document: the pick then runs as it always
does, with no second code path. The stage
toggles drop a dressing stage's output from the finished plan. The erosion strength
and seed are the terrain stage's own parameters (`terrain.ErosionOptions`).
"""

from __future__ import annotations

import copy
from dataclasses import dataclass, field, replace
from typing import TYPE_CHECKING, Any

from stb_plus.build.ground_stamps import grounded
from stb_plus.build.plan import BuildPlan, prepare
from stb_plus.build.scatter_terrain import terrain_and_scatter
from stb_plus.presets import PRESET_NAMES, Preset, load_presets, resolve_preset
from stb_plus.scatter import load_regions, placed, track_biome, track_tags
from stb_plus.terrain import ErosionOptions, TerrainOptions

if TYPE_CHECKING:
    from stb_plus.core import TrackPackage
    from stb_plus.terrain import TerrainSources

AUTO = "auto"
"""The choice that leaves the pick to the track (its tags, land cover, the default)."""
STAGES = {
    "terrain": "Terrain",
    "edges": "Kerbs and barriers",
    "runoff": "Run-off and service roads",
    "scatter": "Rocks, plants and trees",
    "props": "Trackside props",
    "decals": "Ground decals",
}
"""Dressing stages a build can leave out, by id, with a short name for each."""
MAX_EROSION = 3.0
"""Strongest erosion on offer (0 is none, 1 the default look, 2 a badland)."""
MAX_SEED = 2**31 - 1
"""Largest erosion seed on offer (what a Blender integer setting holds)."""
PLAN_FIELDS = ("edges", "runoff", "scatter", "props")
"""Stages whose output is a `BuildPlan` field of the same name (terrain has its sources)."""


class ChoiceError(ValueError):
    """A choice names a region, preset or stage that does not exist, or is out of range."""


@dataclass(frozen=True)
class BuildChoices:
    """What one build is asked for; the defaults reproduce a plain build.

    Attributes:
        region: scatter and ground region name (`arid`, `temperate`) or `AUTO`.
        preset: `low`, `medium` or `high`; None means the presets file's default.
        skip: ids of `STAGES` to leave out.
        erosion: how hard the terrain is eroded, 0 (not at all) to `MAX_EROSION`.
        erosion_seed: varies where the rain falls, so the same hills erode into other
            gullies; 0 to `MAX_SEED`.

    """

    region: str = AUTO
    preset: str | None = None
    skip: frozenset[str] = field(default_factory=frozenset)
    erosion: float = ErosionOptions().strength
    erosion_seed: int = ErosionOptions().seed


@dataclass(frozen=True)
class ChoiceLists:
    """Every value a front end may offer, read from the core's own registries.

    Attributes:
        regions: region names in the registry's trial order.
        presets: preset names, and `default_preset` the one used when none is picked.
        stages: (id, description) of each stage that can be left out.

    """

    regions: tuple[str, ...]
    presets: tuple[str, ...]
    default_preset: str
    stages: tuple[tuple[str, str], ...]


def choice_lists() -> ChoiceLists:
    """The values the panel and the command line offer (UI ids come from the core)."""
    regions = tuple(region.name for _, region in load_regions().packs)
    return ChoiceLists(
        regions=regions,
        presets=PRESET_NAMES,
        default_preset=load_presets().get().name,
        stages=tuple(STAGES.items()),
    )


def check_choices(choices: BuildChoices) -> None:
    """Raises ChoiceError naming the first region, stage or erosion value not on offer.

    The preset is checked where it is read (`PresetSet.get` raises PresetError).
    """
    lists = choice_lists()
    if choices.region not in (AUTO, *lists.regions):
        raise ChoiceError(f"no region {choices.region!r} (have {', '.join(lists.regions)})")
    unknown = sorted(choices.skip - set(STAGES))
    if unknown:
        raise ChoiceError(f"no stage {', '.join(unknown)} (have {', '.join(STAGES)})")
    if not 0.0 <= choices.erosion <= MAX_EROSION:
        raise ChoiceError(f"erosion {choices.erosion} is not from 0 to {MAX_EROSION:g}")
    if not 0 <= choices.erosion_seed <= MAX_SEED:
        raise ChoiceError(f"erosion seed {choices.erosion_seed} is not from 0 to {MAX_SEED}")


def preset_for(document: dict[str, Any], choices: BuildChoices) -> Preset:
    """The preset a build of `document` uses: the one picked, else the track's saved one.

    The track's saved overrides apply either way (`presets.resolve_preset`). Raises
    PresetError for an unknown name or a bad override.
    """
    return resolve_preset(load_presets(), document, choices.preset)


def terrain_options(choices: BuildChoices, preset: Preset | None = None) -> TerrainOptions:
    """The terrain's options: the chosen erosion strength and seed, the preset's relief map cap.

    `preset` is the build's resolved preset; None reads the one `choices` names.
    """
    erosion = ErosionOptions(strength=choices.erosion, seed=choices.erosion_seed)
    options = TerrainOptions(erosion=erosion)
    relief_px = (preset or load_presets().get(choices.preset)).relief_px
    return options if relief_px is None else replace(options, relief_px=relief_px)


def chosen_document(document: dict[str, Any], choices: BuildChoices) -> dict[str, Any]:
    """A copy of `document` whose tags pick the chosen region.

    Every tag that would pick another region is taken out and one that picks the
    chosen one is put first; `AUTO` leaves the tags alone, unless the editor saved a
    biome (`meta.details.biome`), which then stands in for the choice. A saved biome
    this build has no pack for counts as Auto. The original document is not changed.
    Raises ChoiceError for an unknown name.
    """
    # Step 1: nothing to rewrite when the pick stays with the track.
    check_choices(choices)
    region = choices.region if choices.region != AUTO else saved_region(document)
    if region == AUTO:
        return document
    # Step 2: the tags the regions own, and the tag that picks the choice.
    owned, tag = _region_tags(region)
    tags = [t for t in track_tags(document) if t.lower() not in owned]
    # Step 3: the copy, with the tags written where `track_tags` reads them.
    chosen = copy.deepcopy(document)
    details = chosen.setdefault("meta", {}).setdefault("details", {})
    details["tags"] = [tag, *tags]
    return chosen


def saved_region(document: dict[str, Any]) -> str:
    """The region the editor's saved biome names, or `AUTO` when none or not on offer."""
    biome = track_biome(document)
    names = [region.name for _, region in load_regions().packs]
    return biome if biome in names else AUTO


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
    preset = preset_for(document, choices)
    plan = replace(prepare(chosen, package, place_scatter=False), preset=preset)
    # Step 2: the terrain (with the scatter placed on it), then the toggles.
    if terrain is not None and "terrain" not in choices.skip:
        plan = terrain_and_scatter(plan, package, terrain, terrain_options(choices, preset))
    plan = without_stages(plan, choices.skip)
    # Step 3: the scatter is placed once, on the final ground (the terrain when there is one).
    if plan.scatter is not None:
        plan = replace(plan, scatter=placed(plan.scatter, preset.scatter_density))
    # Step 4: everything that now stands on the ground stamps it (`ground_stamps`).
    return grounded(plan, decals="decals" not in choices.skip)
