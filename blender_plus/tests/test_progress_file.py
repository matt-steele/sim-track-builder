"""The progress file the editor polls while Blender builds."""

import pytest

from stb_plus.panel.progress_file import ProgressFile, run_with_progress
from stb_plus.panel.steps import Step, StepRunner


def lines(progress):
    return progress.path.read_text(encoding="utf-8").splitlines()


def test_a_new_file_is_empty_and_replaces_an_old_one(tmp_path):
    path = tmp_path / "sub" / "progress.txt"
    first = ProgressFile(path)
    first.step(1, 2, "Read")
    assert lines(ProgressFile(path)) == []
    assert not first.ended


def test_each_event_is_one_line_and_done_and_failed_end_it(tmp_path):
    progress = ProgressFile(tmp_path / "p.txt")
    progress.step(2, 5, "Planning")
    assert lines(progress) == ["STEP 2/5 Planning"]
    progress.failed("two\nlines")
    assert lines(progress)[-1] == "FAILED two lines"
    assert progress.ended
    done = ProgressFile(tmp_path / "q.txt")
    done.done("x.report.json")
    assert lines(done) == ["DONE x.report.json"]
    assert done.ended


def runner(*steps, skip=frozenset()):
    return StepRunner(steps, [], skip=skip)


def test_running_announces_steps_in_order_and_skips_left_out_ones(tmp_path):
    progress = ProgressFile(tmp_path / "p.txt")
    steps = (
        Step("a", "First", lambda s: s.append("a")),
        Step("b", "Second", lambda s: s.append("b"), "stage_b"),
        Step("c", "Third", lambda s: s.append("c")),
    )
    state = run_with_progress(runner(*steps, skip=frozenset({"stage_b"})), progress)
    assert state == ["a", "c"]
    assert lines(progress) == ["STEP 1/3 First", "STEP 3/3 Third"]


def test_running_without_a_progress_file_still_runs(tmp_path):
    assert run_with_progress(runner(Step("a", "A", lambda s: s.append(1))), None) == [1]


def test_a_failing_step_is_written_and_raised(tmp_path):
    progress = ProgressFile(tmp_path / "p.txt")

    def boom(_):
        raise ValueError("bad road")

    with pytest.raises(ValueError, match="bad road"):
        run_with_progress(runner(Step("a", "Road", boom)), progress)
    assert lines(progress) == ["STEP 1/1 Road", "FAILED Road: bad road"]
    with pytest.raises(ValueError, match="bad road"):
        run_with_progress(runner(Step("a", "Road", boom)), None)


def test_steps_are_printed_with_their_time(tmp_path, capsys):
    run_with_progress(runner(Step("a", "First", lambda s: s.append(1))), None)
    out = capsys.readouterr().out
    assert "[1/1] First ..." in out
    assert "took " in out
