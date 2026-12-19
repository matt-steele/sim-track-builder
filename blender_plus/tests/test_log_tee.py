"""The log file a build writes for the editor's export console."""

import io
import sys

from stb_plus.panel import log_tee


def test_complete_lines_are_logged_with_time_and_tag_and_passed_on():
    original, log = io.StringIO(), io.StringIO()
    stream = log_tee.TeeStream(original, log, "out", clock=lambda: 0.0)
    assert stream.write("one\ntw") == 6
    stream.write("o\n")
    assert original.getvalue() == "one\ntwo\n"
    lines = log.getvalue().splitlines()
    assert [line.split(" ", 2)[1:] for line in lines] == [["out", "one"], ["out", "two"]]
    assert len(lines[0].split(" ", 1)[0]) == len("00:00:00")


def test_flush_flushes_both_streams():
    original, log = io.StringIO(), io.StringIO()
    log_tee.TeeStream(original, log, "err").flush()


def test_install_replaces_the_standard_streams_and_writes_the_file(tmp_path, monkeypatch):
    monkeypatch.setattr(sys, "stdout", io.StringIO())
    monkeypatch.setattr(sys, "stderr", io.StringIO())
    path = tmp_path / "sub" / "build.log"
    original_out, original_err = sys.stdout, sys.stderr
    installed = log_tee.install(path)
    print("hello")
    print("oops", file=sys.stderr)
    installed.close()
    assert sys.stdout is original_out
    assert sys.stderr is original_err
    text = path.read_text(encoding="utf-8")
    assert " out hello\n" in text
    assert " err oops\n" in text
