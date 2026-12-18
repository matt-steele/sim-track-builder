"""Library catalogue (T-43; FR-25, FR-13): stock-AC1 recipes load; broken entries are refused."""

import copy
import json
import shutil

import pytest

from checks import library as library_check
from checks import licences
from stb_plus.compat import PROFILES_DIR, load_profile
from stb_plus.library import (
    ANY_REGION,
    CATALOGUE,
    LIBRARY_DIR,
    SHADERS,
    catalogue_problems,
    load_catalogue,
)
from stb_plus.library.catalogue import pack_roles

BASE = {"ksAmbient": 0.6, "ksDiffuse": 0.6, "ksSpecular": 0.0, "ksSpecularEXP": 10.0,
        "ksEmissive": 0.0, "ksAlphaRef": 0.0}  # fmt: skip


def _flat_material(material_id="m", shader="ksPerPixel"):
    return {
        "id": material_id, "description": "d", "use": "paint", "shader": shader,
        "regions": ["any"], "tileM": 1.0,
        "samplers": {"txDiffuse": {"flat": [1, 2, 3, 255]}}, "properties": dict(BASE),
    }  # fmt: skip


def _write_pack(root, name, textures):
    folder = root / "packs" / name
    folder.mkdir(parents=True)
    (folder / "pack.json").write_text(json.dumps({"textures": textures}))


@pytest.fixture
def library(tmp_path):
    """A library folder with one pack (BC1 and BC3 roles) and a one-material catalogue."""
    _write_pack(tmp_path, "p", [{"role": "a", "format": "BC1"}, {"role": "b", "format": "BC3"}])

    def write(materials, regions=("temperate",)):
        raw = {"version": 1, "regions": list(regions), "materials": materials}
        (tmp_path / CATALOGUE).write_text(json.dumps(raw))
        return tmp_path

    write([_flat_material()])
    return write


def test_every_library_shader_is_a_stock_ac1_shader():
    ac1 = load_profile(PROFILES_DIR / "ac1.json")
    assert set(SHADERS) <= ac1.shaders.value


def test_the_repository_catalogue_loads_and_passes_its_gate(capsys):
    catalogue = load_catalogue()
    assert catalogue.materials
    assert library_check.main([]) == 0
    assert library_check.main([str(LIBRARY_DIR)]) == 0
    assert "0 problems" in capsys.readouterr().out
    for material in catalogue.materials.values():
        assert list(material.samplers) == list(SHADERS[material.shader].samplers)


def test_a_valid_catalogue_loads_typed(library):
    root = library([_flat_material(), _flat_material("ground", "ksPerPixel")])
    catalogue = load_catalogue(root)
    material = catalogue.materials["ground"]
    assert material.samplers["txDiffuse"].flat == (1, 2, 3, 255)
    assert material.properties["ksAmbient"] == 0.6
    assert catalogue.for_region("temperate") == tuple(catalogue.materials.values())
    assert catalogue.pack_folder("p") == root / "packs" / "p"
    assert catalogue.style_pack_folder("s") == root.parent / "packs" / "s"


def test_a_material_can_share_a_style_pack_beside_the_library(tmp_path):
    # T-62: props reuse the edges pack's steel instead of keeping a second copy.
    root = tmp_path / "library"
    _write_pack(root, "p", [])
    _write_pack(tmp_path, "edges", [{"role": "steel", "format": "BC1"}])
    material = _flat_material("steel")
    material["samplers"]["txDiffuse"] = {"stylePack": "edges", "role": "steel"}
    raw = {"version": 1, "regions": ["temperate"], "materials": [material]}
    (root / CATALOGUE).write_text(json.dumps(raw))
    source = load_catalogue(root).materials["steel"].samplers["txDiffuse"]
    assert (source.style_pack, source.pack, source.role) == ("edges", None, "steel")


def test_regions_filter_by_tag_and_any(library):
    temperate = _flat_material("t")
    temperate["regions"] = ["temperate"]
    arid = _flat_material("a")
    arid["regions"] = ["arid"]
    catalogue = load_catalogue(
        library([temperate, arid, _flat_material("both")], ("temperate", "arid"))
    )
    assert [m.id for m in catalogue.for_region("arid")] == ["a", "both"]
    assert ANY_REGION == "any"


def test_track_sources_name_a_texture_the_stage_bakes(library):
    material = _flat_material()
    material["samplers"] = {"txDiffuse": {"track": "macro"}}
    loaded = load_catalogue(library([material])).materials["m"]
    assert loaded.samplers["txDiffuse"].track == "macro"
    assert loaded.samplers["txDiffuse"].flat is None


def test_pack_sources_resolve_and_alpha_shaders_need_bc3(library):
    good = _flat_material("good", "ksPerPixelAT")
    good["samplers"] = {"txDiffuse": {"pack": "p", "role": "b"}}
    bad = _flat_material("bad", "ksPerPixelAT")
    bad["samplers"] = {"txDiffuse": {"pack": "p", "role": "a"}}
    assert catalogue_problems(library([good])) == []
    assert catalogue_problems(library([bad])) == [
        "bad: txDiffuse: an alpha shader needs a BC3 texture"
    ]
    assert load_catalogue(library([good])).materials["good"].samplers["txDiffuse"].role == "b"


@pytest.mark.parametrize(
    ("change", "expected"),
    [
        (lambda m: m.update(shader="ksCarPaint"), "shader 'ksCarPaint' is not a library shader"),
        (lambda m: m.update(regions=["moon"]), "regions ['moon'] are not among"),
        (lambda m: m.update(tileM=0), "tileM must be a positive number"),
        (lambda m: m.update(tileM=True), "tileM must be a positive number"),
        (lambda m: m.pop("description"), "needs a text description"),
        (lambda m: m["samplers"].update(txNormal={"flat": [0, 0, 0, 0]}), "samplers"),
        (lambda m: m.update(samplers=[]), "samplers [] must be exactly"),
        (lambda m: m["samplers"].update(txDiffuse={"flat": [0, 0, 300, 0]}), "whole numbers"),
        (lambda m: m["samplers"].update(txDiffuse={"flat": [0, 0]}), "whole numbers"),
        (
            lambda m: m["samplers"].update(txDiffuse={"pack": "nope", "role": "a"}),
            "pack 'nope' does not exist",
        ),
        (
            lambda m: m["samplers"].update(txDiffuse={"stylePack": "p", "role": "a"}),
            "stylePack 'p' does not exist",
        ),
        (lambda m: m["samplers"].update(txDiffuse={"pack": "p", "role": "z"}), "has no role 'z'"),
        (
            lambda m: m["samplers"].update(txDiffuse={"file": "x.dds"}),
            "must be {'pack' or 'stylePack', 'role'}, {'flat'}",
        ),
        (lambda m: m["samplers"].update(txDiffuse={"track": "sky"}), "track 'sky' is not one of"),
        (lambda m: m["properties"].pop("ksAmbient"), "properties"),
        (lambda m: m.update(properties=None), "properties None must be exactly"),
        (lambda m: m["properties"].update(ksAmbient=float("nan")), "ksAmbient must be a finite"),
        (lambda m: m["properties"].update(ksAmbient="0.6"), "ksAmbient must be a finite"),
    ],
)
def test_each_kind_of_broken_material_is_flagged(library, change, expected):
    material = _flat_material()
    change(material)
    problems = catalogue_problems(library([material]))
    assert any(expected in p for p in problems), problems
    with pytest.raises(ValueError, match="m: "):
        load_catalogue(library([material]))


def test_broken_files_and_shapes_are_flagged(library, tmp_path):
    assert catalogue_problems(tmp_path / "missing")[0].startswith("no readable catalogue.json")
    root = library([_flat_material(), _flat_material()])
    assert catalogue_problems(root) == ["m: id is used twice"]
    assert catalogue_problems(library(["x"])) == ["materials[0]: is not an object"]
    assert catalogue_problems(library([_flat_material()], regions=())) == [
        "catalogue.json: needs a list of region names and a list of materials"
    ]
    (tmp_path / CATALOGUE).write_text(json.dumps({"version": 99}))
    assert "expected an object with version 1" in catalogue_problems(tmp_path)[0]


def test_pack_roles_reads_each_manifest_once_and_treats_bad_ones_as_missing(tmp_path):
    _write_pack(tmp_path, "p", [{"role": "a", "format": "BC1"}])
    (tmp_path / "packs" / "broken").mkdir()
    (tmp_path / "packs" / "broken" / "pack.json").write_text("[1]")
    roles = pack_roles(tmp_path)
    assert roles("p", False) == {"a": "BC1"}
    (tmp_path / "packs" / "p" / "pack.json").unlink()
    assert roles("p", False) == {"a": "BC1"}  # cached
    assert roles("broken", False) is None
    assert roles("absent", False) is None
    assert roles("p", True) is None  # shared packs live beside the library, not in it


def test_the_licence_gate_also_checks_library_packs(tmp_path, monkeypatch, capsys):
    # NFR-5: with no argument the gate covers assets/packs and, if present, assets/library/packs.
    shutil.copytree(LIBRARY_DIR.parent / "packs", tmp_path / "assets" / "packs")
    monkeypatch.chdir(tmp_path)
    assert licences.main([]) == 0
    (tmp_path / "assets" / "library" / "packs" / "bad").mkdir(parents=True)
    assert licences.main([]) == 1
    assert "bad: no readable pack.json" in capsys.readouterr().out


def test_material_entries_are_not_changed_by_loading(library):
    material = _flat_material()
    before = copy.deepcopy(material)
    load_catalogue(library([material]))
    assert material == before
