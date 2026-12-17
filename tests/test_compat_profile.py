"""Loader compatibility profiles: the shipped files and the loader's refusals (FR-14, NFR-12)."""

import copy
import json
from pathlib import Path

import pytest

from stb_plus.build import STOCK_SHADERS
from stb_plus.compat import PROFILES_DIR, ProfileError, load_profile, load_profiles, parse_profile
from stb_plus.compat.profile import CAPABILITIES, _count, _flag, _ints, _mode, _names
from stb_plus.core import load_package, open_source

FIXTURES = Path(__file__).resolve().parents[1] / "contract" / "fixtures" / "ac-export"


def ac1_raw():
    return json.loads((PROFILES_DIR / "ac1.json").read_text())


def test_shipped_profiles_load_sorted_by_id():
    assert [p.id for p in load_profiles()] == ["ac1", "formula_libre"]


def test_ac1_profile_is_all_confirmed_and_kn5_v6():
    ac1 = load_profile(PROFILES_DIR / "ac1.json")
    capabilities = [getattr(ac1, field) for field, _ in CAPABILITIES.values()]
    assert all(c.confirmed and c.note for c in capabilities)
    assert ac1.kn5_versions.value == {6}
    assert ac1.uv_sets.value == 1
    assert not ac1.vertex_colours.value
    assert ac1.extension_files.value == "ignored"


def test_formula_libre_profile_is_provisional_and_no_wider_than_ac1():
    ac1, libre = load_profiles()
    capabilities = [getattr(libre, field) for field, _ in CAPABILITIES.values()]
    assert not any(c.confirmed for c in capabilities)
    assert libre.shaders.value <= ac1.shaders.value
    assert libre.uv_sets.value <= ac1.uv_sets.value
    assert not libre.lods.value
    assert not libre.multiple_models.value
    assert libre.extension_files.value == "none"


def test_road_shaders_the_output_check_accepts_are_all_in_ac1():
    assert load_profile(PROFILES_DIR / "ac1.json").shaders.value >= STOCK_SHADERS


@pytest.mark.parametrize("fixture", sorted(FIXTURES.glob("*.zip")), ids=lambda p: p.name)
def test_every_shader_the_editor_writes_is_in_the_formula_libre_profile(fixture):
    libre = load_profile(PROFILES_DIR / "formula_libre.json")
    package = load_package(open_source(fixture))
    used = {m.shader for model in package.models for m in model.kn5.materials}
    assert used <= libre.shaders.value


def test_parse_profile_reads_every_capability():
    profile = parse_profile(ac1_raw(), "ac1")
    assert profile.loader.startswith("Assetto Corsa 1")
    assert "ksPerPixel" in profile.shaders.value
    assert profile.multiple_models.value
    assert profile.lods.confirmed


def test_parse_profile_refuses_an_id_that_differs_from_the_file():
    with pytest.raises(ProfileError, match="does not match"):
        parse_profile(ac1_raw(), "other")


@pytest.mark.parametrize(
    ("change", "message"),
    [
        (lambda r: r.pop("loader"), "missing loader"),
        (lambda r: r.update(extra=1), "unknown extra"),
        (lambda r: r.update(loader=""), "loader must be"),
        (lambda r: r["capabilities"].pop("lods"), "capabilities: missing lods"),
        (lambda r: r["capabilities"].update(colour={}), "unknown colour"),
        (lambda r: r["capabilities"]["lods"].update(confirmed="yes"), "lods: confirmed"),
        (lambda r: r["capabilities"]["lods"].update(note=""), "lods: note"),
        (lambda r: r["capabilities"]["lods"].pop("note"), "lods: missing note"),
        (lambda r: r["capabilities"]["uvSets"].update(value=0), "uvSets: value must be"),
        (lambda r: r["capabilities"].update(shaders=[]), "shaders must be a JSON object"),
    ],
)
def test_parse_profile_names_the_bad_field(change, message):
    raw = copy.deepcopy(ac1_raw())
    change(raw)
    with pytest.raises(ProfileError, match=message):
        parse_profile(raw, "ac1")


def test_parse_profile_refuses_a_non_object():
    with pytest.raises(ProfileError, match="profile must be a JSON object"):
        parse_profile([], "ac1")


def test_ints_accepts_whole_numbers_only():
    assert _ints([6, 6, 7]) == {6, 7}
    for bad in ([], [True], [6.0], "6"):
        with pytest.raises(TypeError):
            _ints(bad)


def test_names_refuses_empty_repeated_or_non_text():
    assert _names(["a", "b"]) == {"a", "b"}
    for bad in ([], [""], [1], ["a", "a"], "a"):
        with pytest.raises(TypeError):
            _names(bad)


def test_count_is_at_least_one():
    assert _count(2) == 2
    for bad in (0, -1, True, 1.0):
        with pytest.raises(TypeError):
            _count(bad)


def test_flag_and_mode():
    assert _flag(False) is False
    with pytest.raises(TypeError):
        _flag(0)
    assert _mode("none") == "none"
    with pytest.raises(TypeError, match="read, ignored, none"):
        _mode("maybe")


def test_load_profile_reports_bad_json_by_file(tmp_path):
    path = tmp_path / "broken.json"
    path.write_text("{")
    with pytest.raises(ProfileError, match=r"broken\.json"):
        load_profile(path)


def test_load_profiles_reads_a_folder_and_refuses_an_empty_one(tmp_path):
    with pytest.raises(ProfileError, match="no profiles"):
        load_profiles(tmp_path)
    raw = ac1_raw()
    raw["id"] = "copy"
    (tmp_path / "copy.json").write_text(json.dumps(raw))
    assert [p.id for p in load_profiles(tmp_path)] == ["copy"]
