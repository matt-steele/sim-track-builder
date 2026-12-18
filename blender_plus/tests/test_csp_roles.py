"""Material roles for CSP, read from mesh names (FR-15)."""

from pathlib import Path

import pytest

from builders import DummySpec, MeshSpec, kn5_bytes, package_files, write_folder
from stb_plus.core import BUILTIN_SURFACES, load_package, read_kn5
from stb_plus.core.source import FolderSource
from stb_plus.csp import CLASS_ROLES, material_roles, mesh_class, surface_keys

KEYS = ("RUNOFF", "GRAVEL", *BUILTIN_SURFACES)
ALIASES = {"polish_road": "ROAD"}
TRIANGLE = ([[0, 0, 0], [1, 0, 0], [0, 0, 1]], [0, 1, 2])


def _kn5(meshes: list[tuple[str, int]], materials: tuple[str, ...]):
    """A kn5 with one triangle mesh per (name, material id)."""
    children = [MeshSpec(name, *TRIANGLE, material_id=m) for name, m in meshes]
    return read_kn5(kn5_bytes(DummySpec("root", children=children), materials))


@pytest.mark.parametrize(
    ("name", "expected"),
    [
        ("1ROAD0", "ROAD"),
        ("12RUNOFF_3", "RUNOFF"),
        ("0GRASS", "GRASS"),
        ("polish_road_007", "ROAD"),
        ("TREES_4", "TREES"),
        ("MARKS1", "MARKS"),
        ("0marks", "MARKS"),
        ("AC_START_0", None),
        ("AC_PIT_3", None),
        ("_hidden", None),
        ("", None),
    ],
)
def test_mesh_class_reads_surface_alias_or_leading_word(name, expected):
    assert mesh_class(name, KEYS, ALIASES) == expected


def test_mesh_class_prefers_the_surface_key_over_an_alias():
    assert mesh_class("1GRASS0", KEYS, {"1G": "ROAD"}) == "GRASS"


def test_class_roles_cover_every_builtin_surface_but_none_for_trees():
    assert set(BUILTIN_SURFACES) <= set(CLASS_ROLES)
    assert "TREES" not in CLASS_ROLES


def test_material_roles_from_meshes_across_models():
    first = _kn5([("1ROAD0", 0), ("1PIT", 0), ("2GRASS1", 1), ("MARKS1", 2)], ("tar", "g", "w"))
    second = _kn5([("polish_road_000", 0), ("3GRAVEL", 1)], ("polish", "stones"))
    assert material_roles([first, second], KEYS, ALIASES) == {
        "g": "grass",
        "polish": "asphalt",
        "stones": "loose",
        "tar": "asphalt",
        "w": "lines",
    }


def test_material_roles_leave_out_mixed_and_roleless_materials():
    kn5 = _kn5(
        [("1ROAD0", 0), ("2GRASS0", 0), ("2GRASS1", 1), ("TREES_0", 1), ("TREES_1", 2)],
        ("mixed", "grass_and_trees", "trees"),
    )
    assert material_roles([kn5], KEYS, ALIASES) == {}


def test_material_roles_ignore_markers_sharing_a_material():
    kn5 = _kn5([("1ROAD0", 0), ("AC_START_0", 0), ("AC_TIME_0_L", 0)], ("road",))
    assert material_roles([kn5], KEYS, ALIASES) == {"road": "asphalt"}


def test_a_pit_lane_bridge_shares_the_walls_concrete_role():
    # The editor draws its pit lane bridges (`BRIDGE1`) in the walls' concrete.
    kn5 = _kn5([("01WALL1", 0), ("BRIDGE1", 0)], ("wall_concrete",))
    assert material_roles([kn5], KEYS, ALIASES) == {"wall_concrete": "wall"}


def test_material_roles_skip_a_mesh_with_a_bad_material_id():
    kn5 = _kn5([("1ROAD0", 5), ("2GRASS0", 0)], ("g",))
    assert material_roles([kn5], KEYS, ALIASES) == {"g": "grass"}


def test_surface_keys_are_the_package_keys_then_builtins(tmp_path: Path):
    files = package_files()
    files["data/surfaces.ini"] = b"[SURFACE_0]\r\nKEY=RUNOFF\r\n[SURFACE_1]\r\nFRICTION=1\r\n"
    package = load_package(FolderSource(write_folder(tmp_path / "demo", files)))
    assert surface_keys(package) == ("RUNOFF", *BUILTIN_SURFACES)
