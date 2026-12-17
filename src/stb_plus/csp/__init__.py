"""Custom Shaders Patch overlay: the additive `extension/` config of a polished package.

Public entry point of the `csp` category; no Blender dependency. Vanilla AC1 and
Formula Libre ignore `extension/`, so nothing here may change the base package.
"""

from stb_plus.csp.ini_text import IniSection, format_ini
from stb_plus.csp.roles import CLASS_ROLES, material_roles, mesh_class, surface_keys
from stb_plus.csp.track_config import (
    EXT_CONFIG,
    SKY_RELIEF_M,
    config_sections,
    csp_files,
    ext_config,
    relief_m,
)

__all__ = [
    "CLASS_ROLES",
    "EXT_CONFIG",
    "SKY_RELIEF_M",
    "IniSection",
    "config_sections",
    "csp_files",
    "ext_config",
    "format_ini",
    "material_roles",
    "mesh_class",
    "relief_m",
    "surface_keys",
]
