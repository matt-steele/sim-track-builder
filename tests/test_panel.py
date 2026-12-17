"""The panel's no-bpy side: steps, inputs and report lines (T-104, T-105, FR-29)."""

import shlex
from pathlib import Path

import pytest

from stb_plus.build import BuildChoices
from stb_plus.panel import (
    DONE,
    FAILED,
    SKIPPED,
    WAITING,
    BuildInputs,
    Step,
    StepRunner,
    command_line,
    default_output,
    find_package,
    missing_inputs,
    plan_lines,
    report_lines,
    report_problems,
    track_stem,
    wrapped,
)


def _steps(log):
    def add(name):
        return lambda state: (log.append(name), state.append(name))

    def boom(_state):
        raise ValueError("road missed the physics")

    return [
        Step("read", "Reading", add("read")),
        Step("props", "Props", add("props"), stage="props"),
        Step("plan", "Planning", add("plan")),
        Step("bad", "Checking", boom),
        Step("after", "Never", add("after")),
    ]


def _ticks():
    times = iter(range(100))
    return lambda: float(next(times))


def test_steps_run_one_at_a_time_and_skip_left_out_stages():
    log = []
    runner = StepRunner(_steps(log)[:3], [], skip=frozenset({"props"}), clock=_ticks())
    assert runner.upcoming.label == "Reading"
    assert runner.fraction == 0.0
    assert runner.advance()
    assert log == ["read"]
    assert runner.upcoming.id == "plan"  # the left-out step is passed over
    assert not runner.advance()
    assert log == ["read", "plan"]
    assert [r.status for r in runner.records] == [DONE, SKIPPED, DONE]
    assert runner.records[0].seconds == 1.0
    assert runner.finished
    assert runner.upcoming is None
    assert runner.fraction == 1.0
    assert runner.failure() is None
    assert not runner.advance()
    assert runner.run_all() == ["read", "plan"]


def test_a_failing_step_stops_the_run_and_says_why():
    log = []
    runner = StepRunner(_steps(log), [], clock=_ticks())
    while runner.advance():
        pass
    assert log == ["read", "props", "plan"]
    assert [r.status for r in runner.records] == [DONE, DONE, DONE, FAILED, WAITING]
    assert runner.failure() == "Checking: road missed the physics"
    assert runner.upcoming is None
    assert runner.fraction == 0.6
    with pytest.raises(ValueError, match="road missed"):
        runner.run_all()


def test_an_empty_run_is_finished():
    runner = StepRunner([], [])
    assert runner.finished
    assert runner.fraction == 1.0


def test_the_package_is_found_beside_the_document(tmp_path):
    document = tmp_path / "cholla_ridge.stb-intermediate.json"
    document.write_text("{}")
    assert track_stem(document) == "cholla_ridge"
    assert track_stem(tmp_path / "other.json") == "other"
    assert find_package(document) is None
    # A lone folder with a kn5 in it, then a lone zip, then the editor's own name.
    track = tmp_path / "cholla_ridge"
    track.mkdir()
    (track / "cholla_ridge.kn5").write_bytes(b"")
    assert find_package(document) == track
    lone = tmp_path / "export.zip"
    lone.write_bytes(b"")
    assert find_package(document) == lone
    (tmp_path / "other.zip").write_bytes(b"")
    assert find_package(document) == track
    named = tmp_path / "cholla_ridge_ac.zip"
    named.write_bytes(b"")
    assert find_package(document) == named
    assert default_output(document) == tmp_path / "polished" / "cholla_ridge.blend"


def test_missing_inputs_say_what_to_pick(tmp_path):
    document = tmp_path / "t.stb-intermediate.json"
    good = BuildInputs(document, tmp_path, tmp_path / "t.blend")
    assert missing_inputs(good) == ["Pick the editor's document: " + f"{document} is not a file."]
    document.write_text("{}")
    assert missing_inputs(good) == []
    bad = BuildInputs(document, tmp_path / "none.zip", tmp_path / "t.txt", tmp_path / "dem")
    assert len(missing_inputs(bad)) == 3


def test_the_command_line_repeats_the_panel_build():
    inputs = BuildInputs(Path("my track/t.json"), Path("t_ac.zip"), Path("out/t.blend"))
    line = command_line(inputs, BuildChoices())
    # why: paths print with the platform's separator (Windows gives out\\t.blend),
    # and shlex quotes them, so compare against the same paths quoted the same way.
    expected = shlex.join(
        ["scripts/blender/build.sh", str(inputs.document), str(inputs.package), str(inputs.output)]
    )
    assert line == expected
    chosen = BuildChoices(region="arid", skip=frozenset({"props"}))
    with_terrain = BuildInputs(inputs.document, inputs.package, inputs.output, Path("dem"))
    line = command_line(with_terrain, chosen, bake=False)
    assert shlex.split(line)[4:] == [
        "--no-bake",
        "--terrain",
        "dem",
        "--region",
        "arid",
        "--skip",
        "props",
    ]


def test_report_lines_lead_with_the_verdict_and_problems():
    report = {
        "passed": False,
        "seconds": 12.5,
        "roadChunks": 17,
        "edgeMeshes": 0,
        "conform": {"problems": ["The road missed at s 1201 to 1259 m."]},
        "problems": [f"problem {n}" for n in range(14)],
        "export": {
            "problems": ["export problem"],
            "folder": "cholla_ridge",
            "budget": {
                "preset": "high",
                "rows": {"drawCalls": {"used": 662, "budget": 3000}},
            },
        },
    }
    assert len(report_problems(report)) == 16
    lines = report_lines(report)
    assert lines[0] == "Failed in 12.5 s"
    assert lines[1] == "The road missed at s 1201 to 1259 m."
    assert lines[13] == "... and 4 more (see the report file)"
    assert lines[14:] == [
        "17 road chunks",
        "662 of 3,000 draw calls (high)",
        "AC package: cholla_ridge/",
    ]
    assert report_lines({"passed": True, "export": None}) == ["Passed in 0 s"]


def test_long_messages_wrap_at_spaces():
    assert wrapped("") == []
    assert wrapped("one two three", width=7) == ["one two", "three"]
    assert wrapped("unbreakablewordhere ok", width=5) == ["unbreakablewordhere", "ok"]
    assert all(len(line) <= 44 for line in wrapped("word " * 40))


def test_plan_lines_warn_as_soon_as_the_road_misses():
    assert plan_lines([]) == []
    lines = plan_lines([f"miss {n}" for n in range(13)])
    assert lines[0].startswith("The road does not fit the physics")
    assert lines[1:3] == ["miss 0", "miss 1"]
    assert lines[-1] == "... and 1 more"
