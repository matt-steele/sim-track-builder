"""Loader compatibility: per-loader profiles and the package check against them (FR-14).

Public entry point of the `compat` category; no Blender dependency.
"""

from stb_plus.compat.profile import (
    PROFILES_DIR,
    Capability,
    Profile,
    ProfileError,
    load_profile,
    load_profiles,
    parse_profile,
)

__all__ = [
    "PROFILES_DIR",
    "Capability",
    "Profile",
    "ProfileError",
    "load_profile",
    "load_profiles",
    "parse_profile",
]
