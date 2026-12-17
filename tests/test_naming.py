"""AC1 naming rules for meshes and dummies."""

import pytest

from stb_plus.core.naming import BUILTIN_SURFACES, classify_marker, classify_mesh

KEYS = ("ROAD", "RUNOFF", "PIT", *BUILTIN_SURFACES)


@pytest.mark.parametrize(
    ("name", "role", "physics_id", "surface"),
    [
        ("01ROAD1", "physics", 1, "ROAD"),
        ("12RUNOFF3", "physics", 12, "RUNOFF"),
        ("01PIT5", "physics", 1, "PIT"),
        ("0ROAD", "visual", 0, "ROAD"),
        ("3BANNER", "visual", 3, None),
        ("TREES_0", "visual", None, None),
        ("MARKS4", "visual", None, None),
        ("AC_START_0", "marker", None, None),
    ],
)
def test_classify_mesh(name, role, physics_id, surface):
    result = classify_mesh(name, KEYS)
    assert (result.role, result.physics_id, result.surface) == (role, physics_id, surface)


@pytest.mark.parametrize(
    ("name", "kind", "index", "side"),
    [
        ("AC_START_3", "start", 3, None),
        ("AC_PIT_11", "pit", 11, None),
        ("AC_HOTLAP_START_0", "hotlap", 0, None),
        ("AC_TIME_2_R", "time", 2, "R"),
        ("AC_AB_START_L", "ab-start", None, "L"),
        ("AC_AB_FINISH_R", "ab-finish", None, "R"),
        ("AC_CREW_0", "other", None, None),
    ],
)
def test_classify_marker(name, kind, index, side):
    result = classify_marker(name)
    assert (result.kind, result.index, result.side) == (kind, index, side)
