"""The folder check against the base build's pictures (T-68; NFR-21): passes, failures, controls."""

import numpy as np
import pytest

from stb_plus.core import read_png
from stb_plus.visual import CheckOptions, check_pictures, encode_png, main
from stb_plus.visual.check import EXIT_ERROR, EXIT_FAILED, EXIT_OK, CheckReport


def write(folder, name, value=100, size=(8, 8)):
    """Writes a flat picture `name` into `folder`."""
    folder.mkdir(parents=True, exist_ok=True)
    (folder / name).write_bytes(encode_png(np.full((*size, 3), value, np.uint8)))


@pytest.fixture
def folders(tmp_path):
    """Actual and golden folders with a matching aerial and a wrong control."""
    actual, golden = tmp_path / "actual", tmp_path / "golden"
    write(actual, "aerial.png")
    write(actual, "control_aerial.png", value=0)
    write(golden, "aerial.png")
    return actual, golden


def test_matching_pictures_pass_and_control_is_rejected(folders):
    """A matching picture passes and the wrong control is rejected: the check passes."""
    report = check_pictures(*folders, CheckOptions())
    assert report.passed, report.lines
    assert any("rejected as it should be" in line for line in report.lines)


def test_changed_picture_fails_and_writes_a_diff(folders, tmp_path):
    """A changed picture fails and leaves a diff picture for the reviewer."""
    actual, golden = folders
    write(actual, "aerial.png", value=200)
    diff = tmp_path / "diff"
    report = check_pictures(actual, golden, CheckOptions(diff_dir=diff))
    assert not report.passed
    assert read_png((diff / "aerial.diff.png").read_bytes()).shape == (8, 8, 3)


def test_changed_picture_without_diff_folder_still_fails(folders):
    """No diff folder: the failure is reported, nothing is written."""
    actual, golden = folders
    write(actual, "aerial.png", value=200)
    assert not check_pictures(actual, golden, CheckOptions()).passed


def test_control_that_passes_means_a_blind_check(folders):
    """If the wrong picture matches the golden, the check fails as blind."""
    actual, golden = folders
    write(actual, "control_aerial.png")
    report = check_pictures(actual, golden, CheckOptions())
    assert not report.passed
    assert any("check is blind" in line for line in report.lines)


def test_control_without_its_view_fails(tmp_path):
    """A control with nothing to compare against cannot prove anything."""
    actual = tmp_path / "actual"
    write(actual, "control_aerial.png")
    report = check_pictures(actual, tmp_path / "none", CheckOptions(allow_missing=True))
    assert not report.passed


def test_missing_picture_fails(folders):
    """A golden with no rendered picture fails."""
    actual, golden = folders
    write(golden, "chase_1.png")
    report = check_pictures(actual, golden, CheckOptions())
    assert any("chase_1.png: no picture" in line for line in report.lines)
    assert not report.passed


def test_picture_without_golden_fails_unless_allowed(tmp_path):
    """Before goldens exist the check fails, unless missing goldens are allowed;
    the control is still checked against the fresh picture either way."""
    actual = tmp_path / "actual"
    write(actual, "aerial.png")
    write(actual, "control_aerial.png", value=0)
    golden = tmp_path / "golden"
    assert not check_pictures(actual, golden, CheckOptions()).passed
    allowed = check_pictures(actual, golden, CheckOptions(allow_missing=True))
    assert allowed.passed
    assert any("rejected as it should be" in line for line in allowed.lines)


def test_control_in_golden_folder_is_not_a_golden(folders):
    """A control copied among the goldens by hand is ignored, not compared as a golden."""
    actual, golden = folders
    write(golden, "control_aerial.png", value=0)
    report = check_pictures(actual, golden, CheckOptions())
    assert report.passed
    assert sum("control_aerial" in line for line in report.lines) == 1


def test_empty_actual_folder_fails(tmp_path):
    """No pictures at all is a failure, never a vacuous pass."""
    (tmp_path / "actual").mkdir()
    report = check_pictures(tmp_path / "actual", tmp_path / "g", CheckOptions(allow_missing=True))
    assert not report.passed


def test_allowed_changes_are_reported_but_pass_while_the_control_still_fails(folders):
    """A change that says it alters the picture passes; a blind control still fails."""
    actual, golden = folders
    write(actual, "aerial.png", value=200)
    allowed = CheckOptions(allow_changes=True)
    report = check_pictures(actual, golden, allowed)
    assert report.passed
    assert any(line.startswith("CHANGED  aerial.png") for line in report.lines)
    write(actual, "control_aerial.png", value=100)
    assert not check_pictures(actual, golden, allowed).passed


def test_a_new_view_passes_only_with_allow_changes(folders):
    """A picture with no base picture fails, unless the change says it alters the picture."""
    actual, golden = folders
    write(actual, "chase_9.png")
    assert not check_pictures(actual, golden, CheckOptions()).passed
    report = check_pictures(actual, golden, CheckOptions(allow_changes=True))
    assert report.passed
    assert any("CHANGED  chase_9.png: a new view" in line for line in report.lines)


def test_report_records_lines():
    """ok keeps the pass; fail flips it."""
    report = CheckReport()
    report.ok("a")
    assert report.passed
    report.fail("b")
    assert not report.passed
    assert report.lines == ["ok    a", "FAIL  b"]


def test_main_exit_codes(folders, tmp_path, capsys):
    """0 on a pass, 1 on a failure, 2 when the folder is missing; --allow-changes passes."""
    actual, golden = folders
    assert main([str(actual), str(golden)]) == EXIT_OK
    write(actual, "aerial.png", value=200)
    assert main([str(actual), str(golden), "--diff", str(tmp_path / "d")]) == EXIT_FAILED
    assert main([str(tmp_path / "missing"), str(golden)]) == EXIT_ERROR
    assert main([str(actual), str(golden), "--allow-changes"]) == EXIT_OK
    assert "CHANGED  aerial.png" in capsys.readouterr().out
    write(actual, "aerial.png")
    assert main([str(actual), str(golden), "--channel", "0", "--bad-share", "0"]) == EXIT_OK


def test_module_entry_point(tmp_path, monkeypatch):
    """`python -m stb_plus.visual` runs the check and exits with its code."""
    import runpy  # noqa: PLC0415  why: only this test runs the module as a script

    monkeypatch.setattr("sys.argv", ["stb_plus.visual", str(tmp_path / "missing"), str(tmp_path)])
    with pytest.raises(SystemExit) as stop:
        runpy.run_module("stb_plus.visual", run_name="__main__")
    assert stop.value.code == EXIT_ERROR
