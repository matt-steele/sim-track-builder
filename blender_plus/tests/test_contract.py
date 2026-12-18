"""The pinned contract: hash check, schema validation and the extra rules."""

import copy
import json
import shutil
from pathlib import Path

import pytest

from stb_plus.contract import PinError, check_pin, load_pin, validate_document

CONTRACT = Path(__file__).resolve().parents[1] / "contract"
EXAMPLE = json.loads((CONTRACT / "examples" / "example-minimal.json").read_text())


@pytest.fixture
def pin():
    return load_pin(CONTRACT)


def test_the_schema_in_use_is_the_pinned_one(pin):
    # CLAUDE.md hard rule 2: fails if anyone edits the schema here instead of upstream.
    check_pin(pin)
    assert (pin.schema, pin.version, pin.major) == ("stb-intermediate", "0.1.4", 0)


def test_an_edited_schema_fails_the_pin(tmp_path):
    # Copy the pin and the one schema file it names into a scratch folder, then edit the copy.
    pinned = load_pin(CONTRACT)
    copy_dir = tmp_path / "contract"
    copy_dir.mkdir()
    shutil.copy(CONTRACT / "PIN.json", copy_dir / "PIN.json")
    schema = tmp_path / "schema.json"
    shutil.copy(pinned.path, schema)
    (copy_dir / "PIN.json").write_text(
        json.dumps({**json.loads((CONTRACT / "PIN.json").read_text()), "path": "../schema.json"})
    )
    schema.write_text(schema.read_text() + " ")
    with pytest.raises(PinError, match="differs from the pinned"):
        check_pin(load_pin(copy_dir))


def test_a_pin_without_required_keys_fails(tmp_path):
    (tmp_path / "PIN.json").write_text(json.dumps({"schema": "x"}))
    with pytest.raises(PinError, match="missing version, path, sha256"):
        load_pin(tmp_path)


def test_the_example_document_is_valid(pin):
    assert validate_document(EXAMPLE, pin) == []


def test_schema_errors_are_reported_with_their_path(pin):
    document = copy.deepcopy(EXAMPLE)
    document["meta"]["units"] = "ft"
    del document["centreline"]
    problems = validate_document(document, pin)
    assert any(p.startswith("(root):") and "centreline" in p for p in problems)
    assert any(p.startswith("meta/units:") for p in problems)


def test_another_major_version_is_refused(pin):
    document = copy.deepcopy(EXAMPLE)
    document["schema"]["version"] = "1.0.0"
    assert validate_document(document, pin) == ["schema/version: major 1 is not the pinned 0"]


def test_sample_rules(pin):
    document = copy.deepcopy(EXAMPLE)
    samples = document["centreline"]["samples"]
    samples[0]["s"] = 1.0
    samples[2]["s"] = 0.5
    samples[3]["forward"] = [2.0, 0.0, 0.0]
    samples[1]["side"] = [0.0, 0.5, 0.0]
    assert validate_document(document, pin) == [
        "centreline/samples/0/s: the first sample must be at 0",
        "centreline/samples/2/s: decreases from 10.0",
        "centreline/samples/1/side: not a unit vector",
        "centreline/samples/3/forward: not a unit vector",
    ]


def test_duplicate_ids_are_refused(pin):
    document = copy.deepcopy(EXAMPLE)
    document["kerbs"].append(copy.deepcopy(document["kerbs"][0]))
    assert validate_document(document, pin) == ["kerbs/1/id: 'k1' is used twice"]
