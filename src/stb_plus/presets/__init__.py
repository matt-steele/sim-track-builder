"""Low, Medium and High presets: LOD distances and budgets from one config file (FR-16, FR-17).

Public entry point of the `presets` category; no Blender dependency.
"""

from stb_plus.presets.config import (
    PRESET_NAMES,
    PRESETS_FILE,
    Budgets,
    Preset,
    PresetError,
    PresetSet,
    default_preset,
    load_presets,
    parse_presets,
)
from stb_plus.presets.lods import ALWAYS_DRAWN, lod_out_m, with_lods

__all__ = [
    "ALWAYS_DRAWN",
    "PRESETS_FILE",
    "PRESET_NAMES",
    "Budgets",
    "Preset",
    "PresetError",
    "PresetSet",
    "default_preset",
    "load_presets",
    "lod_out_m",
    "parse_presets",
    "with_lods",
]
