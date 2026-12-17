"""The CSP track config of a polished package (FR-15, FR-11)."""

from pathlib import Path

import pytest

from builders import DummySpec, MeshSpec, kn5_bytes, package_files, translation, write_folder
from stb_plus.core import load_package, open_source, parse_ini, read_kn5
from stb_plus.core.source import FolderSource
from stb_plus.csp import (
    EXT_CONFIG,
    SKY_RELIEF_M,
    config_sections,
    csp_files,
    ext_config,
    relief_m,
)

CHOLLA = Path(__file__).resolve().parents[1] / "contract" / "fixtures" / "cholla_ridge_r2"
ALIASES = {"polish_road": "ROAD"}
EVERY_ROLE = {
    "tar": "asphalt",
    "apron": "paved",
    "kerb": "kerb",
    "grass": "grass",
    "sand": "loose",
    "wall": "wall",
    "paint": "lines",
}


def _values(sections):
    """{section: {key: value}} for comparing."""
    return {s.name: dict(s.values) for s in sections}


def test_config_sections_fill_every_list_from_the_roles():
    found = _values(config_sections(EVERY_ROLE, SKY_RELIEF_M))
    assert found["GRASS_FX"]["GRASS_MATERIALS"] == "grass"
    assert found["GRASS_FX"]["OCCLUDING_MATERIALS"] == "apron, kerb, paint, tar"
    assert found["GRASS_FX"]["OCCLUDING_MATERIALS_ALPHA"] == "sand"
    assert found["GRASS_FX"]["MASK_MAIN_THRESHOLD"] == "-1"
    assert found["RAIN_FX"] == {
        "PUDDLES_MATERIALS": "apron, tar",
        "SOAKING_MATERIALS": "apron, tar",
        "SMOOTH_MATERIALS": "kerb, wall",
        "ROUGH_MATERIALS": "grass, sand",
        "LINES_MATERIALS": "paint",
    }
    assert found["WEATHER_FX"] == {"SKY_BELOW_HORIZON": "1"}


def test_config_sections_skip_grass_fx_without_grass_and_flat_sky():
    found = _values(config_sections({"tar": "asphalt", "sand": "loose"}, SKY_RELIEF_M - 0.1))
    assert set(found) == {"RAIN_FX"}


def test_config_sections_are_empty_without_roles():
    assert config_sections({}, 0.0) == []


def test_config_sections_leave_out_names_csp_cannot_list():
    roles = {"grass": "grass", "bad,name": "grass", "two words": "grass", "wild?": "grass"}
    found = _values(config_sections(roles, 0.0))
    assert found["GRASS_FX"]["GRASS_MATERIALS"] == "grass"


def test_relief_uses_world_heights_of_every_mesh():
    low = MeshSpec("1ROAD0", [[0, -2, 0], [1, 0, 0], [0, 0, 1]], [0, 1, 2])
    high = MeshSpec("TREES_0", [[0, 1, 0], [1, 0, 0], [0, 0, 1]], [0, 1, 2])
    moved = DummySpec("up", translation(0, 60, 0), [high])
    kn5 = read_kn5(kn5_bytes(DummySpec("root", children=[low, moved])))
    assert relief_m([kn5]) == pytest.approx(63.0)


def test_relief_without_meshes_is_zero():
    assert relief_m([read_kn5(kn5_bytes(DummySpec("root")))]) == 0.0
    assert relief_m([]) == 0.0


def test_csp_files_for_the_demo_package(tmp_path):
    package = load_package(FolderSource(write_folder(tmp_path / "demo", package_files())))
    files = csp_files(package, [m.kn5 for m in package.models], ALIASES)
    assert list(files) == [EXT_CONFIG] == ["extension/ext_config.ini"]
    text = files[EXT_CONFIG].decode("ascii")
    assert text.startswith("; Custom Shaders Patch track config")
    # The demo's one material draws road and trees, so no list may name it.
    assert parse_ini(text) == []


def test_ext_config_for_cholla_names_its_materials_and_full_sky():
    package = load_package(open_source(CHOLLA / "cholla_ridge_ac.zip"))
    kn5s = [m.kn5 for m in package.models]
    text = ext_config(package, kn5s, ALIASES)
    found = {s.name: s.values for s in parse_ini(text)}
    assert found["GRASS_FX"]["GRASS_MATERIALS"] == "grass"
    assert (
        found["GRASS_FX"]["OCCLUDING_MATERIALS"] == "kerb, paint_white, paint_yellow, road, runoff"
    )
    assert found["RAIN_FX"]["SMOOTH_MATERIALS"] == (
        "kerb, wall_armco, wall_catchfence, wall_concrete, wall_tyrewall"
    )
    assert found["RAIN_FX"]["ROUGH_MATERIALS"] == "grass, gravel, sand"
    assert found["WEATHER_FX"] == {"SKY_BELOW_HORIZON": "1"}
    assert "trees" not in text
    # The same package always gives the same bytes.
    assert ext_config(package, kn5s, ALIASES) == text
