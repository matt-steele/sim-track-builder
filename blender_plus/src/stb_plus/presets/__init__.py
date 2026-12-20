"""Low, Medium and High presets: LOD distances and budgets from one config file (FR-16, FR-17).

Public entry point of the `presets` category; no Blender dependency.
"""

from stb_plus.presets.config import (
    PRESET_NAMES,
    PRESETS_FILE,
    Budgets,
    CarReserve,
    Preset,
    PresetError,
    PresetSet,
    default_preset,
    load_presets,
    parse_presets,
)
from stb_plus.presets.lods import ALWAYS_DRAWN, lod_out_m, with_lods
from stb_plus.presets.overrides import Overrides, parse_overrides, resolve_preset, with_overrides

__all__ = [
    "ALWAYS_DRAWN",
    "PRESETS_FILE",
    "PRESET_NAMES",
    "Budgets",
    "CarReserve",
    "Overrides",
    "Preset",
    "PresetError",
    "PresetSet",
    "default_preset",
    "load_presets",
    "lod_out_m",
    "parse_overrides",
    "parse_presets",
    "resolve_preset",
    "with_lods",
    "with_overrides",
]
