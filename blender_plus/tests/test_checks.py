"""Repository checks: size limits and function coverage."""

import json
from pathlib import Path

from checks import function_coverage, licences, limits

PACKS = Path(__file__).resolve().parents[1] / "assets" / "packs"

LONG_BODY = "\n".join(f"    x{i} = {i}" for i in range(limits.MAX_FUNCTION_LINES))


def test_code_lines_skip_blanks_comments_and_docstrings():
    source = '"""Module doc."""\n\n# comment\ndef f():\n    """Doc\n    more."""\n    return 1\n'
    assert limits.code_lines(source) == 2


def test_long_functions_are_found():
    source = f"def short():\n    pass\n\ndef long():\n{LONG_BODY}\n"
    assert list(limits.long_functions(source)) == [("long", limits.MAX_FUNCTION_LINES + 1)]


def test_printed_paths_must_use_as_posix():
    source = (
        "print(str(out_path))\nx = f'{str(folder)}'\ny = f'{out_path.as_posix()}'\nz = str(count)\n"
    )
    assert list(limits.printed_paths(source)) == [1, 2]


def test_problems_flag_long_files_and_functions_but_spare_tests(tmp_path, monkeypatch):
    monkeypatch.setattr(limits, "MAX_FILE_CODE_LINES", 3)
    source = f"def long():\n{LONG_BODY}\n"
    src = tmp_path / "src.py"
    src.write_text(source)
    test_dir = tmp_path / "tests"
    test_dir.mkdir()
    test_file = test_dir / "test_x.py"
    test_file.write_text(source)
    assert len(limits.problems(src)) == 2
    assert len(limits.problems(test_file)) == 1


def test_main_reports_and_sets_the_exit_code(tmp_path, capsys):
    good = tmp_path / "good.py"
    good.write_text("x = 1\n")
    bad = tmp_path / "pkg" / "bad.py"
    bad.parent.mkdir()
    bad.write_text(f"def long():\n{LONG_BODY}\n")
    assert limits.main([str(good)]) == 0
    assert limits.main([str(tmp_path)]) == 1
    assert "long spans" in capsys.readouterr().out


def report(covered):
    summary = {"num_statements": 2, "covered_lines": covered}
    other = {"num_statements": 0, "covered_lines": 0}
    functions = {"": {"summary": summary}, "f": {"summary": summary}, "empty": {"summary": other}}
    return {"files": {"a.py": {"functions": functions}, "b.py": {}}}


def test_untested_lists_functions_with_no_covered_statements():
    assert function_coverage.untested(report(0)) == ["a.py:f"]
    assert function_coverage.untested(report(1)) == []


def test_function_coverage_main(tmp_path, capsys):
    path = tmp_path / "coverage.json"
    path.write_text(json.dumps(report(0)))
    assert function_coverage.main([str(path)]) == 1
    path.write_text(json.dumps(report(2)))
    assert function_coverage.main([str(path)]) == 0
    assert "0 untested" in capsys.readouterr().out


def test_licence_check_passes_the_repository_packs_and_flags_bad_ones(tmp_path, capsys):
    # NFR-5: the CI licence check over assets/packs.
    assert licences.main([str(PACKS)]) == 0
    assert licences.problems(tmp_path / "none") == [f"no style packs under {tmp_path / 'none'}"]
    (tmp_path / "bad").mkdir()
    assert licences.main([str(tmp_path)]) == 1
    assert "no readable pack.json" in capsys.readouterr().out
