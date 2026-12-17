"""The stb-plus command line."""

import io
import json
from pathlib import Path

import pytest

from builders import package_files, string, write_zip
from stb_plus import __version__
from stb_plus.build import BuildChoices, ExportOptions
from stb_plus.cli import EXIT_ERROR, EXIT_FAILED, EXIT_OK, main
from stb_plus.terrain import TerrainSources

CONTRACT = Path(__file__).resolve().parents[1] / "contract"
EXAMPLE = CONTRACT / "examples" / "example-minimal.json"


def run(*argv):
    out = io.StringIO()
    return main(list(argv), out), out.getvalue()


def test_validate_passes_the_example():
    code, text = run("validate", str(EXAMPLE), "--contract", str(CONTRACT))
    assert code == EXIT_OK
    assert "passes stb-intermediate 0.1.3" in text


def test_validate_lists_problems_and_fails(tmp_path):
    document = json.loads(EXAMPLE.read_text())
    document["meta"]["up"] = "Z"
    path = tmp_path / "bad.json"
    path.write_text(json.dumps(document))
    code, text = run("validate", str(path), "--contract", str(CONTRACT))
    assert code == EXIT_FAILED
    assert "error: meta/up:" in text
    assert "bad.json fails" in text


def test_inspect_summarises_a_package(tmp_path):
    code, text = run("inspect", str(write_zip(tmp_path / "demo_ac.zip", package_files())))
    assert code == EXIT_OK
    assert "track demo: 4 files" in text
    assert "demo.kn5: 1 materials, meshes: 1 marker, 1 physics, 1 visual" in text


def test_errors_exit_with_code_two(tmp_path):
    code, text = run("inspect", str(tmp_path / "missing"))
    assert code == EXIT_ERROR
    assert text.startswith("error:")


def test_version_flag(capsys):
    with pytest.raises(SystemExit):
        main(["--version"])
    assert __version__ in capsys.readouterr().out


def test_export_stops_on_an_invalid_document(tmp_path):
    document = json.loads(EXAMPLE.read_text())
    document["meta"]["up"] = "Z"
    path = tmp_path / "bad.json"
    path.write_text(json.dumps(document))
    package = write_zip(tmp_path / "demo_ac.zip", package_files())
    code, text = run(
        "export", str(path), str(package), str(tmp_path / "out"), "--contract", str(CONTRACT)
    )
    assert code == EXIT_FAILED
    assert "bad.json fails" in text
    assert not (tmp_path / "out").exists()


def test_export_prints_the_report_and_exits_by_its_verdict(tmp_path, monkeypatch):
    package = write_zip(tmp_path / "demo_ac.zip", package_files())
    argv = (
        "export",
        str(EXAMPLE),
        str(package),
        str(tmp_path / "out"),
        "--contract",
        str(CONTRACT),
    )
    # The minimal example has no road over the demo package, so conformance fails.
    code, text = run(*argv)
    assert code == EXIT_FAILED
    assert '"passed": false' in text
    monkeypatch.setattr("stb_plus.cli.export_track", lambda *_: {"passed": True})
    code, text = run(*argv)
    assert code == EXIT_OK
    assert '"passed": true' in text


def test_export_passes_replace_and_preset_through(tmp_path, monkeypatch):
    # T-17: `--replace` reaches export_track; without it the default is to refuse.
    # T-37 (FR-16): `--preset` reaches it too; without it the config's default is used.
    seen = []
    monkeypatch.setattr(
        "stb_plus.cli.export_track", lambda *args: seen.append(args[-1]) or {"passed": True}
    )
    package = write_zip(tmp_path / "demo_ac.zip", package_files())
    base = (
        "export",
        str(EXAMPLE),
        str(package),
        str(tmp_path / "out"),
        "--contract",
        str(CONTRACT),
    )
    assert run(*base)[0] == EXIT_OK
    assert run(*base, "--replace", "--preset", "low", "--no-terrain")[0] == EXIT_OK
    # T-103 (FR-29): the panel's choices are export options too.
    choices = ("--region", "arid", "--bands", "blue_red", "--skip", "props,scatter")
    assert run(*base, *choices, "--skip", "edges")[0] == EXIT_OK
    # T-49: terrain is built by default, from the document's heightmap (none here).
    chosen = BuildChoices("arid", "blue_red", None, frozenset({"props", "scatter", "edges"}))
    assert seen == [
        ExportOptions(terrain=TerrainSources()),
        ExportOptions(replace=True, choices=BuildChoices(preset="low")),
        ExportOptions(choices=chosen, terrain=TerrainSources()),
    ]


def test_export_refuses_an_unknown_stage_or_region(tmp_path):
    # T-103: argparse refuses a region not on offer; an unknown stage is an error line.
    package = write_zip(tmp_path / "demo_ac.zip", package_files())
    base = ("export", str(EXAMPLE), str(package), str(tmp_path / "out"))
    code, text = run(*base, "--skip", "terrain,lights")
    assert code == EXIT_ERROR
    assert "no stage lights" in text
    with pytest.raises(SystemExit):
        main([*base, "--region", "lunar"], io.StringIO())


def test_compat_passes_the_editors_export_against_every_profile():
    code, text = run("compat", str(CONTRACT / "fixtures" / "ac-export" / "cholla_ridge_ac.zip"))
    assert code == EXIT_OK
    assert "cholla_ridge_ac.zip passes ac1: 0 errors, 0 warnings" in text
    assert "cholla_ridge_ac.zip passes formula_libre: 0 errors, 0 warnings" in text


def test_compat_prints_unconfirmed_warnings_and_still_passes(tmp_path):
    # The demo meshes carry a LOD distance, which only the provisional profile flags.
    code, text = run("compat", str(write_zip(tmp_path / "demo_ac.zip", package_files())))
    assert code == EXIT_OK
    assert "warning: [formula_libre] lods: 3 meshes have LOD distances" in text
    assert "(unconfirmed)" in text
    assert "passes formula_libre: 0 errors, 1 warnings" in text


def test_compat_fails_on_a_shader_ac1_does_not_read(tmp_path):
    files = package_files()
    files["demo.kn5"] = files["demo.kn5"].replace(string("ksPerPixel"), string("ksCustomGlass"))
    path = write_zip(tmp_path / "demo_ac.zip", files)
    code, text = run("compat", str(path), "--profile", "ac1")
    assert code == EXIT_FAILED
    assert "error: [ac1] shaders: ksCustomGlass is not read" in text
    assert "demo_ac.zip fails ac1: 1 errors, 0 warnings" in text
    assert "formula_libre" not in text


def test_compat_refuses_an_unknown_profile(tmp_path):
    path = write_zip(tmp_path / "demo_ac.zip", package_files())
    code, text = run("compat", str(path), "--profile", "nope")
    assert code == EXIT_ERROR
    assert "error: no profile named nope" in text
