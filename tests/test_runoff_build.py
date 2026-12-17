"""The run-off build: visual copies with atlas UVs, library recipes and licences (T-58, NFR-5)."""

import numpy as np

from runoff_builders import square_area, straight_edges
from stb_plus.library import load_catalogue
from stb_plus.runoff import STYLES, build_runoff, style_for


def test_style_for_knows_the_run_off_surfaces_only():
    assert [s.surface for s in STYLES] == ["RUNOFF", "GRAVEL", "SAND"]
    assert style_for("GRAVEL").material == "runoff_gravel_trap"
    assert style_for("GRASS") is None
    # Every style names a catalogue material and a mesh prefix nothing else uses.
    catalogue = load_catalogue()
    assert all(s.material in catalogue.materials for s in STYLES)
    assert len({s.prefix for s in STYLES}) == len(STYLES)


def test_build_copies_each_mesh_with_new_uvs_only():
    areas = [
        square_area("1GRAVEL0", "GRAVEL", (6.0, 10.0), 12.0),
        square_area("2GRAVEL1", "GRAVEL", (-18.0, 10.0), 12.0),
        square_area("1SAND0", "SAND", (6.0, 40.0), 8.0),
        square_area("1GRASS0", "GRASS", (6.0, 60.0), 8.0),
    ]
    build = build_runoff(areas, straight_edges())
    assert [s.style.surface for s in build.surfaces] == ["GRAVEL", "SAND"]
    assert build.hidden == ("1GRAVEL0", "2GRAVEL1", "1SAND0")
    assert [m.name for m in build.meshes] == [
        "polish_gravel_1GRAVEL0",
        "polish_gravel_2GRAVEL1",
        "polish_sand_1SAND0",
    ]
    copy, area = build.meshes[0], areas[0]
    keep = [0, 1, 2, 3, 4, 5, 8, 9, 10]
    assert np.array_equal(copy.vertices[:, keep], area.vertices[:, keep].astype(np.float32))
    assert np.array_equal(copy.indices, area.indices)
    assert not np.array_equal(copy.vertices[:, 6:8], area.vertices[:, 6:8].astype(np.float32))
    assert ((copy.vertices[:, 6:8] > 0) & (copy.vertices[:, 6:8] < 1)).all()
    gravel = build.surfaces[0]
    assert set(gravel.packs) == {"surfaces_runoff"}
    assert gravel.macro.shape == (gravel.atlas.px, gravel.atlas.px, 4)


def test_licence_files_name_each_pack_once():
    areas = [
        square_area("1GRAVEL0", "GRAVEL", (6.0, 10.0), 4.0),
        square_area("1SAND0", "SAND", (6.0, 40.0), 4.0),
        square_area("1RUNOFF0", "RUNOFF", (-12.0, 40.0), 4.0),
    ]
    files = build_runoff(areas, straight_edges()).licence_files("LICENSES")
    assert sorted(files) == ["LICENSES/surfaces_asphalt.txt", "LICENSES/surfaces_runoff.txt"]
    assert all(b"CC0" in data for data in files.values())


def test_no_run_off_meshes_build_nothing():
    build = build_runoff([square_area("1GRASS0", "GRASS", (0.0, 0.0), 4.0)], straight_edges())
    assert build.surfaces == ()
    assert build.meshes == []
    assert build.licence_files("L") == {}
