"""Chores: the delivery record and its comparison with the last delivery."""

import json

from stb_plus.chores import changes, make_record, summary, write_record
from stb_plus.chores.record import latest_record, sha256

REPORT = {
    "passed": True,
    "seconds": 190.5,
    "conform": {"after_max_m": 0.002},
    "problems": [],
    "export": {
        "budget": {
            "rows": {"drawCalls": {"used": 663, "budget": 3000}},
            "kn5Bytes": {"cholla_ridge.kn5": 162_000_000},
        },
        "scatter": {"grass": 10, "rock": 5},
        "props": {"cone": 3},
        "problems": ["one"],
    },
}
HEADER = {"slice": "Chores: x y", "fixture": "cholla", "ref": "main", "commit": "abcdef0123"}


def test_summary_flattens_the_report():
    assert summary(REPORT) == {
        "passed": True,
        "buildSeconds": 190.5,
        "conformAfterMaxM": 0.002,
        "kn5Bytes": 162_000_000,
        "drawCalls": 663,
        "scatter": 15,
        "props": 3,
        "problems": ["one"],
    }
    assert summary({})["kn5Bytes"] == 0


def test_changes_list_moved_numbers_but_not_time():
    before = {"kn5Bytes": 1, "drawCalls": 5, "buildSeconds": 3, "passed": True}
    now = {"kn5Bytes": 2, "drawCalls": 5, "buildSeconds": 9, "passed": True, "new": 1}
    assert changes(now, before) == ["kn5Bytes: 1 -> 2"]


def test_records_hash_files_and_write_json_and_markdown(tmp_path):
    delivered = tmp_path / "f.zip"
    delivered.write_bytes(b"x" * 10)
    record = make_record(HEADER, [delivered], REPORT)
    assert record["files"] == [{"name": "f.zip", "bytes": 10, "sha256": sha256(delivered)}]
    baseline = {**record, "commit": "1111111", "summary": {**record["summary"], "drawCalls": 600}}
    lines = write_record(tmp_path, record, baseline)
    assert "- drawCalls: 600 -> 663" in lines
    assert "- one" in lines
    written = json.loads((tmp_path / "delivery-cholla.json").read_text())
    assert written["changedSince"] == "1111111"
    assert (tmp_path / "delivery-cholla.md").read_text().startswith("# Chores: x y\n")


def test_without_a_baseline_nothing_is_compared(tmp_path):
    record = make_record(HEADER, [], {**REPORT, "export": {}})
    lines = write_record(tmp_path, record, None)
    assert not any("Changed since" in line for line in lines)
    assert json.loads((tmp_path / "delivery-cholla.json").read_text())["changes"] == []


def test_the_latest_record_of_the_fixture_is_found_outside_this_folder(tmp_path):
    assert latest_record(tmp_path, "cholla", tmp_path / "a") is None
    for folder in ("a", "b"):
        (tmp_path / folder).mkdir()
        (tmp_path / folder / "delivery-cholla.json").write_text(json.dumps({"commit": folder}))
    (tmp_path / "b" / "delivery-larkspur.json").write_text("{}")
    found = latest_record(tmp_path, "cholla", tmp_path / "a")
    assert found == {"commit": "b"}
