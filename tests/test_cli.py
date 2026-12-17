"""The stb-plus command line."""

import io
import json
from pathlib import Path

import pytest

from builders import package_files, write_zip
from stb_plus import __version__
from stb_plus.cli import EXIT_ERROR, EXIT_FAILED, EXIT_OK, main

CONTRACT = Path(__file__).resolve().parents[1] / "contract"
EXAMPLE = CONTRACT / "examples" / "example-minimal.json"


def run(*argv):
    out = io.StringIO()
    return main(list(argv), out), out.getvalue()


def test_validate_passes_the_example():
    code, text = run("validate", str(EXAMPLE), "--contract", str(CONTRACT))
    assert code == EXIT_OK
    assert "passes stb-intermediate 0.1.0" in text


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
