"""Loader compatibility: per-loader profiles and the package check against them (FR-14).

Public entry point of the `compat` category; no Blender dependency.
"""

from stb_plus.compat.check import (
    ERROR,
    WARNING,
    Finding,
    check_package,
    check_usage,
    profile_problems,
)
from stb_plus.compat.profile import (
    PROFILES_DIR,
    Capability,
    Profile,
    ProfileError,
    load_profile,
    load_profiles,
    parse_profile,
)
from stb_plus.compat.usage import Usage, package_usage

__all__ = [
    "ERROR",
    "PROFILES_DIR",
    "WARNING",
    "Capability",
    "Finding",
    "Profile",
    "ProfileError",
    "Usage",
    "check_package",
    "check_usage",
    "load_profile",
    "load_profiles",
    "package_usage",
    "parse_profile",
    "profile_problems",
]
