"""The package check against loader profiles (FR-14, FR-22)."""

import dataclasses
from pathlib import Path

import pytest

from stb_plus.build import output_problems
from stb_plus.compat import (
    ERROR,
    WARNING,
    Finding,
    Usage,
    check_package,
    check_usage,
    load_profiles,
    package_usage,
    profile_problems,
)
from stb_plus.compat.check import (
    _quoted,
    colour_messages,
    extension_messages,
    kn5_messages,
    lod_messages,
    model_messages,
    shader_messages,
    texture_messages,
    uv_messages,
)
from stb_plus.core import TrackPackage, load_package, open_source
from stb_plus.core.package import FileEntry

FIXTURES = Path(__file__).resolve().parents[1] / "contract" / "fixtures" / "ac-export"
CHOLLA = FIXTURES / "cholla_ridge_ac.zip"


def usage(**changes):
    base = Usage(
        kn5_versions={"t.kn5": 6},
        shaders={"ksPerPixel": ("t.kn5/road",)},
        uv_sets=1,
        texture_sides={"t.kn5/road.dds": 2048},
        vertex_colours=False,
        lod_meshes=(),
        models=("t.kn5",),
        extension_files=(),
    )
    return dataclasses.replace(base, **changes)


def with_shader(package: TrackPackage, shader: str) -> TrackPackage:
    """`package` with its first model's first material switched to `shader`."""
    model = package.models[0]
    materials = (dataclasses.replace(model.kn5.materials[0], shader=shader),)
    kn5 = dataclasses.replace(model.kn5, materials=materials + model.kn5.materials[1:])
    return dataclasses.replace(package, models=(dataclasses.replace(model, kn5=kn5),))


@pytest.fixture(scope="module")
def cholla():
    return load_package(open_source(CHOLLA))


@pytest.fixture(scope="module")
def profiles():
    return load_profiles()


@pytest.mark.parametrize("fixture", sorted(FIXTURES.glob("*.zip")), ids=lambda p: p.name)
def test_the_editors_exports_pass_every_profile_without_findings(fixture, profiles):
    assert check_package(load_package(open_source(fixture)), profiles) == []


def test_package_usage_reads_the_cholla_export(cholla):
    found = package_usage(cholla)
    assert found.kn5_versions == {"cholla_ridge.kn5": 6}
    assert set(found.shaders) == {
        "ksPerPixel",
        "ksPerPixelMultiMap_NMDetail",
        "ksMultilayer_fresnel_nm",
        "ksTree",
    }
    assert all(name.startswith("cholla_ridge.kn5/") for name in found.shaders["ksTree"])
    assert found.uv_sets == 1
    # Every DDS has its longer side; a texture that is not a DDS is left out.
    assert found.texture_sides
    assert all(4 <= side <= 4096 for side in found.texture_sides.values())
    png = dataclasses.replace(cholla.models[0].kn5.textures[0], data=b"\x89PNG")
    kn5 = dataclasses.replace(cholla.models[0].kn5, textures=(png,))
    model = dataclasses.replace(cholla.models[0], kn5=kn5)
    assert package_usage(dataclasses.replace(cholla, models=(model,))).texture_sides == {}
    assert not found.vertex_colours
    assert found.lod_meshes == ()
    assert found.models == ("cholla_ridge.kn5",)
    assert found.extension_files == ()


def test_package_usage_sees_uv2_shaders_and_extension_files(cholla):
    package = with_shader(cholla, "ksPerPixelNM_UV2")
    extra = FileEntry("extension/ext_config.ini", 1, "0" * 64)
    package = dataclasses.replace(package, files=(*package.files, extra))
    found = package_usage(package)
    assert found.uv_sets == 2
    assert found.extension_files == ("extension/ext_config.ini",)


def test_a_non_stock_shader_is_an_ac1_error_and_a_formula_libre_warning(cholla, profiles):
    findings = check_package(with_shader(cholla, "ksCustomGlass"), profiles)
    assert [(f.profile, f.capability, f.severity) for f in findings] == [
        ("ac1", "shaders", ERROR),
        ("formula_libre", "shaders", WARNING),
    ]
    assert "ksCustomGlass is not read (used by cholla_ridge.kn5/" in findings[0].message


def test_a_stock_shader_past_the_editors_is_only_a_formula_libre_warning(cholla, profiles):
    findings = check_package(with_shader(cholla, "ksGrass"), profiles)
    assert [(f.profile, f.severity) for f in findings] == [("formula_libre", WARNING)]


def test_check_usage_flags_every_capability_for_formula_libre(profiles):
    libre = profiles[1]
    findings = check_usage(
        usage(
            kn5_versions={"t.kn5": 7},
            uv_sets=2,
            texture_sides={"t.kn5/big.dds": 8192},
            vertex_colours=True,
            lod_meshes=("t.kn5/far",),
            models=("t.kn5", "u.kn5"),
            extension_files=("extension/ext_config.ini",),
        ),
        libre,
    )
    assert [f.capability for f in findings] == [
        "kn5Versions",
        "uvSets",
        "maxTextureSide",
        "vertexColours",
        "lods",
        "multipleModels",
        "extensionFiles",
    ]
    assert all(f.severity == WARNING for f in findings)


def test_ac1_accepts_lods_models_and_extension_files(profiles):
    ac1 = profiles[0]
    found = usage(lod_meshes=("t.kn5/far",), models=("a", "b"), extension_files=("extension/x",))
    assert check_usage(found, ac1) == []


def test_finding_text_marks_unconfirmed_values():
    sure = Finding("ac1", "shaders", "x is not read", confirmed=True)
    guess = dataclasses.replace(sure, confirmed=False)
    assert (sure.severity, guess.severity) == (ERROR, WARNING)
    assert str(sure) == "[ac1] shaders: x is not read"
    assert str(guess) == "[ac1] shaders: x is not read (unconfirmed)"


def test_quoted_counts_names_past_the_limit():
    assert _quoted(["a", "b"]) == "a, b"
    assert _quoted(["a", "b", "c", "d", "e"]) == "a, b, c and 2 more"


def test_each_capability_check_passes_and_fails():
    assert kn5_messages(usage(), frozenset({6})) == []
    assert kn5_messages(usage(), frozenset({7})) == ["t.kn5 is kn5 version 6"]
    assert shader_messages(usage(), frozenset({"ksPerPixel"})) == []
    assert shader_messages(usage(), frozenset({"ksTree"})) == [
        "ksPerPixel is not read (used by t.kn5/road)"
    ]
    assert uv_messages(usage(uv_sets=2), 2) == []
    assert uv_messages(usage(uv_sets=2), 1) == ["shaders need 2 UV sets, at most 1"]
    assert texture_messages(usage(), 2048) == []
    assert texture_messages(usage(), 1024) == ["t.kn5/road.dds is 2048 texels a side, at most 1024"]
    assert colour_messages(usage(vertex_colours=True), True) == []
    assert colour_messages(usage(), False) == []
    assert colour_messages(usage(vertex_colours=True), False) == ["meshes carry vertex colours"]
    lods = usage(lod_meshes=("t.kn5/a", "t.kn5/b"))
    assert lod_messages(lods, True) == []
    assert lod_messages(usage(), False) == []
    assert lod_messages(lods, False) == ["2 meshes have LOD distances (t.kn5/a, t.kn5/b)"]
    two = usage(models=("a.kn5", "b.kn5"))
    assert model_messages(two, True) == []
    assert model_messages(usage(), False) == []
    assert model_messages(two, False) == ["models.ini lists 2 models (a.kn5, b.kn5)"]
    files = usage(extension_files=("extension/a.ini",))
    assert extension_messages(files, "ignored") == []
    assert extension_messages(usage(), "none") == []
    assert extension_messages(files, "none") == ["1 extension files present (extension/a.ini)"]


def test_profile_problems_keeps_errors_only(cholla):
    assert profile_problems(cholla) == []
    problems = profile_problems(with_shader(cholla, "ksCustomGlass"))
    assert len(problems) == 1
    assert problems[0].startswith("compatibility [ac1] shaders: ksCustomGlass")
    assert profile_problems(with_shader(cholla, "ksGrass")) == []


def test_output_problems_runs_the_profile_check(cholla):
    problems = output_problems(cholla, with_shader(cholla, "ksCustomGlass"), frozenset(), {})
    assert any(p.startswith("compatibility [ac1] shaders") for p in problems)
