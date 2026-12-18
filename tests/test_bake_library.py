"""The .blend library's record: hash, version and the slots groups' contracts (NFR-24, NFR-22)."""

from __future__ import annotations

import json
import shutil
from pathlib import Path

import pytest

from stb_plus.bake import (
    BLEND_DIR,
    LIBRARY_VERSION,
    STOCK_SLOTS,
    group_contract,
    group_name,
    group_outputs,
    library_problems,
    library_record,
    load_library,
    output_problems,
    template_name,
)
from stb_plus.bake.library import BLEND_FILE, LIBRARY_MANIFEST, file_sha256

TERRAIN = "ksMultilayer_fresnel_nm"


@pytest.fixture
def library(tmp_path: Path) -> Path:
    """A copy of the committed library to break."""
    root = tmp_path / "blend"
    shutil.copytree(BLEND_DIR, root)
    return root


def _edit(root: Path, change) -> None:
    """Rewrites `root`'s record after `change(record)`."""
    path = root / LIBRARY_MANIFEST
    record = json.loads(path.read_text(encoding="utf-8"))
    change(record)
    path.write_text(json.dumps(record), encoding="utf-8")


def test_the_committed_library_matches_its_record_and_the_contracts() -> None:
    assert library_problems() == []
    library = load_library()
    assert library.path == BLEND_DIR / BLEND_FILE
    assert library.version == LIBRARY_VERSION
    assert library.blender.startswith("5.")
    for shader in STOCK_SLOTS:
        assert library.groups[group_name(shader)] == group_contract(shader)
        assert library.outputs[group_name(shader)] == group_outputs(shader) == ("Shader",)
        assert library.templates[template_name(shader)] == shader


def test_the_record_of_a_written_file_reads_back(library: Path) -> None:
    record = library_record(library / BLEND_FILE, "5.2.6")
    assert record["sha256"] == file_sha256(library / BLEND_FILE)
    (library / LIBRARY_MANIFEST).write_text(json.dumps(record), encoding="utf-8")
    assert load_library(library).blender == "5.2.6"
    assert library_problems(library) == []


def test_a_file_changed_without_its_record_is_reported(library: Path) -> None:
    with (library / BLEND_FILE).open("ab") as blend:
        blend.write(b"edited")
    assert library_problems(library) == [
        f"{BLEND_FILE} does not match its recorded sha256 (rebuild it)"
    ]


def test_a_missing_file_or_record_is_reported(library: Path) -> None:
    (library / BLEND_FILE).unlink()
    assert library_problems(library) == [f"{BLEND_FILE} is missing"]
    (library / LIBRARY_MANIFEST).unlink()
    [problem] = library_problems(library)
    assert problem.startswith(f"{library / LIBRARY_MANIFEST} cannot be read")


def test_an_old_library_version_is_reported(library: Path) -> None:
    _edit(library, lambda record: record.update(version=LIBRARY_VERSION - 1))
    assert library_problems(library) == [
        f"library version {LIBRARY_VERSION - 1}, the code wants {LIBRARY_VERSION}"
    ]


def test_a_group_or_template_missing_from_the_record_is_reported(library: Path) -> None:
    _edit(library, lambda record: record["templates"].pop(template_name(TERRAIN)))
    assert library_problems(library) == [f"template {template_name(TERRAIN)} is not in the library"]
    _edit(library, lambda record: record["groups"].pop(group_name(TERRAIN)))
    assert library_problems(library) == [f"group {group_name(TERRAIN)} is not in the library"]


def test_a_group_that_drifts_from_its_contract_is_reported(library: Path) -> None:
    def drift(record: dict) -> None:
        record["groups"][group_name(TERRAIN)][0]["default"] = [0.5, 0.5, 0.5, 1.0]

    _edit(library, drift)
    [problem] = library_problems(library)
    assert problem.startswith(f"group {group_name(TERRAIN)}: input txDiffuse is GroupInput(")


def test_a_group_whose_outputs_drift_from_the_contract_is_reported(library: Path) -> None:
    _edit(library, lambda record: record["outputs"].update({group_name(TERRAIN): ["BSDF"]}))
    assert library_problems(library) == [
        f"group {group_name(TERRAIN)}: outputs are ['BSDF'], the contract says ['Shader']"
    ]


def test_outputs_are_checked_for_known_shaders_only() -> None:
    assert output_problems(TERRAIN, ("Shader",)) == []
    with pytest.raises(ValueError, match="no bake slots"):
        group_outputs("ksUnknown")
