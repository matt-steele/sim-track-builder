"""The panel's settings, stored on the scene so they are saved with the `.blend`.

Enum items and stage toggles come from the core (`build.choice_lists`), never typed
here, so the panel offers exactly what the command line offers (dev bible: UI ids
come from the core).
"""

from __future__ import annotations

from pathlib import Path

import bpy

from stb_plus.build import AUTO, MAX_EROSION, MAX_SEED, BuildChoices, choice_lists
from stb_plus.panel import BuildInputs, default_output, find_package

PROPERTY = "track_polish"
"""Name of the settings on `bpy.types.Scene`."""
BAKE_STAGE = "bake"
"""The panel's extra toggle: the AO bake, which only the Blender build has."""
DEFAULTS = BuildChoices()
"""The core's default choices, which the settings start at."""
EROSION_DECIMALS = 2
"""Decimals of the erosion strength kept (Blender stores the slider as a 32-bit float)."""
AUTO_LABEL = "From the track"
"""How `AUTO` reads in the region menu."""


def _items(names: tuple[str, ...], auto: bool) -> list[tuple[str, str, str]]:
    """Enum items for `names`, with the `AUTO` item first when `auto`."""
    items = [(AUTO, AUTO_LABEL, "Picked by the track's tags, then its land cover")] if auto else []
    return items + [(name, name.replace("_", " ").title(), "") for name in names]


LISTS = choice_lists()
"""The offered values, read once when the add-on loads."""
REGION_ITEMS = _items(LISTS.regions, auto=True)
PRESET_ITEMS = _items(LISTS.presets, auto=False)
"""Enum items, kept at module level so Blender's references to their strings stay valid."""


def _document_changed(settings: TrackPolishSettings, _context: bpy.types.Context) -> None:
    """Fills in the package and the output from a newly picked document, when found."""
    document = Path(bpy.path.abspath(settings.document))
    if not document.is_file():
        return
    package = find_package(document)
    if package is not None:
        settings.package = str(package)
    settings.output = str(default_output(document))


class TrackPolishSettings(bpy.types.PropertyGroup):
    """What the person picked: the editor export, the output and the build choices."""

    document: bpy.props.StringProperty(
        name="Document", subtype="FILE_PATH", update=_document_changed,
        description="The editor's intermediate document (<track>.stb-intermediate.json)",
    )  # fmt: skip
    package: bpy.props.StringProperty(
        name="AC package", subtype="FILE_PATH",
        description="The editor's AC export, zipped or a folder (found beside the document)",
    )  # fmt: skip
    output: bpy.props.StringProperty(
        name="Output .blend", subtype="FILE_PATH",
        description="The .blend to write; the AC package goes in a folder beside it",
    )  # fmt: skip
    terrain: bpy.props.StringProperty(
        name="Terrain data", subtype="FILE_PATH",
        description="Optional ingest artefact (stb-plus ingest) for real heights and land cover",
    )  # fmt: skip
    region: bpy.props.EnumProperty(name="Region", items=REGION_ITEMS)
    preset: bpy.props.EnumProperty(name="Preset", items=PRESET_ITEMS, default=LISTS.default_preset)
    erosion: bpy.props.FloatProperty(
        name="Erosion", min=0.0, max=MAX_EROSION, default=DEFAULTS.erosion,
        precision=EROSION_DECIMALS,
        description="How hard water and slumping wear the terrain: 0 none, 1 natural, 2 badland",
    )  # fmt: skip
    erosion_seed: bpy.props.IntProperty(
        name="Erosion seed", min=0, max=MAX_SEED, default=DEFAULTS.erosion_seed,
        description="Another seed erodes the same hills into other gullies",
    )  # fmt: skip


def _add_stage_toggles() -> None:
    """Adds one on-by-default toggle per stage (and the bake) to the settings' annotations."""
    stages = (*LISTS.stages, (BAKE_STAGE, "Bake road shadows (AO)"))
    for stage, description in stages:
        TrackPolishSettings.__annotations__[f"use_{stage}"] = bpy.props.BoolProperty(
            name=description, default=True
        )


_add_stage_toggles()


def stage_ids() -> list[str]:
    """Ids of the stages with a toggle, the bake last."""
    return [stage for stage, _ in LISTS.stages] + [BAKE_STAGE]


def build_inputs(settings: TrackPolishSettings) -> BuildInputs:
    """The files the settings name, with Blender's relative paths made absolute."""
    terrain = bpy.path.abspath(settings.terrain) if settings.terrain else None
    return BuildInputs(
        Path(bpy.path.abspath(settings.document)),
        Path(bpy.path.abspath(settings.package)),
        Path(bpy.path.abspath(settings.output)),
        Path(terrain) if terrain else None,
    )


def build_choices(settings: TrackPolishSettings) -> BuildChoices:
    """The choices the settings ask for (stages switched off are left out)."""
    skip = {stage for stage, _ in LISTS.stages if not getattr(settings, f"use_{stage}")}
    erosion = round(settings.erosion, EROSION_DECIMALS)
    seed = settings.erosion_seed
    return BuildChoices(settings.region, settings.preset, frozenset(skip), erosion, seed)
