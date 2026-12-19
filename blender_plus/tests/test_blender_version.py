"""The check that the running Blender is the series the build is written for."""

from stb_plus.panel.blender_version import REQUIRED_SERIES, WRONG_SERIES_TEXT, series_problem


def test_the_required_series_passes_whatever_its_patch_level():
    assert series_problem((*REQUIRED_SERIES, 0)) is None
    assert series_problem((*REQUIRED_SERIES, 6)) is None


def test_another_series_is_refused_with_both_versions_named():
    problem = series_problem((4, 5, 1))
    assert problem == WRONG_SERIES_TEXT.format(found="4.5.1", needed="5.2")
    assert series_problem((5, 1, 0)) is not None
    assert series_problem((6, 0, 0)) is not None
