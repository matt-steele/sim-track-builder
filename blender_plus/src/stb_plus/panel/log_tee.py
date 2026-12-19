"""Copies what a build prints into a log file, with the time, for the editor's export console.

The editor starts Blender as a background process and cannot read its output without
blocking, so a build given `--log FILE` writes every line it prints (standard output and
standard error) to that file as it happens, each line flushed so the editor can follow it.
"""

from __future__ import annotations

import sys
import time
from collections.abc import Callable
from pathlib import Path
from typing import TextIO

TIME_FORMAT = "%H:%M:%S"
"""How the time at the start of each log line is written."""


class TeeStream:
    """A text stream that passes writes on and logs each complete line with the time."""

    def __init__(
        self,
        original: TextIO,
        log: TextIO,
        tag: str,
        clock: Callable[[], float] = time.time,
    ) -> None:
        """Wraps `original`; lines also go to `log`, marked with `tag` (`out` or `err`)."""
        self.original = original
        self.log = log
        self.tag = tag
        self.clock = clock
        self._partial = ""

    def write(self, text: str) -> int:
        """Passes `text` on, and logs every line it completes."""
        self.original.write(text)
        self._partial += text
        *lines, self._partial = self._partial.split("\n")
        for line in lines:
            stamp = time.strftime(TIME_FORMAT, time.localtime(self.clock()))
            self.log.write(f"{stamp} {self.tag} {line}\n")
        self.log.flush()
        return len(text)

    def flush(self) -> None:
        """Flushes both streams."""
        self.original.flush()
        self.log.flush()


def install(path: Path) -> TextIO:
    """Starts logging this process's standard output and error to `path` (replacing it).

    Returns the open log file; the caller closes it when the build ends.
    """
    path.parent.mkdir(parents=True, exist_ok=True)
    log = path.open("w", encoding="utf-8")
    sys.stdout = TeeStream(sys.stdout, log, "out")
    sys.stderr = TeeStream(sys.stderr, log, "err")
    return log
