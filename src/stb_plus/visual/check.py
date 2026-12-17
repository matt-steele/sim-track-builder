"""The visual check: compares a folder of rendered pictures with the committed goldens.

    python -m stb_plus.visual ACTUAL_DIR GOLDEN_DIR [--diff DIR] [--update] [--allow-missing]

Every golden must have a matching picture that passes `compare_images`, and every
picture must have a golden. Pictures named `control_<view>.png` are deliberately
wrong (the road hidden): each must FAIL against the golden of `<view>` (or, before
goldens exist, against the fresh `<view>.png`), so the check cannot silently pass.
`--update` copies the pictures over the goldens instead; goldens are only ever made
by CI's own runner (see `scripts/goldens.sh`), never on a developer's machine.

Exit codes: 0 pass, 1 a picture failed, 2 the check could not run.
"""

from __future__ import annotations

import argparse
import shutil
import sys
from collections.abc import Sequence
from dataclasses import dataclass, field
from pathlib import Path

import numpy as np

from stb_plus.core import read_png
from stb_plus.visual.compare import Tolerance, compare_images, diff_image
from stb_plus.visual.png_write import encode_png
from stb_plus.visual.views import CONTROL_PREFIX

EXIT_OK, EXIT_FAILED, EXIT_ERROR = 0, 1, 2
"""Process exit codes."""
PICTURE_GLOB = "*.png"
"""Pictures the check reads."""
DIFF_SUFFIX = ".diff.png"
"""Suffix of the diff picture written for a failed comparison."""


@dataclass
class CheckReport:
    """What the check found: one line per picture, and whether all passed."""

    lines: list[str] = field(default_factory=list)
    passed: bool = True

    def fail(self, line: str) -> None:
        """Records a failing line."""
        self.lines.append(f"FAIL  {line}")
        self.passed = False

    def ok(self, line: str) -> None:
        """Records a passing line."""
        self.lines.append(f"ok    {line}")


@dataclass(frozen=True)
class CheckOptions:
    """Where the diffs go, how strict the comparison is, and whether goldens may be missing."""

    diff_dir: Path | None = None
    tolerance: Tolerance = field(default_factory=Tolerance)
    allow_missing: bool = False


def check_pictures(actual_dir: Path, golden_dir: Path, options: CheckOptions) -> CheckReport:
    """Compares every picture in `actual_dir` with its golden in `golden_dir`."""
    report = CheckReport()
    actual = _pictures(actual_dir)
    # why: a control is never a golden, even if one was copied into the folder by hand.
    goldens = {n: p for n, p in _pictures(golden_dir).items() if not n.startswith(CONTROL_PREFIX)}
    # Step 1: every golden needs a passing picture.
    for name, golden_path in goldens.items():
        if name not in actual:
            report.fail(f"{name}: no picture was rendered")
            continue
        _compare_one(name, (actual[name], golden_path), options, report)
    # Step 2: every picture needs a golden (unless goldens are not made yet).
    for name in sorted(set(actual) - set(goldens)):
        if name.startswith(CONTROL_PREFIX):
            continue
        if options.allow_missing:
            report.ok(f"{name}: no golden yet (allowed until goldens are adopted)")
        else:
            report.fail(f"{name}: no golden; make one with scripts/goldens.sh")
    # Step 3: the deliberately wrong pictures must fail.
    for name in sorted(n for n in actual if n.startswith(CONTROL_PREFIX)):
        _check_control(name, (actual, goldens), options, report)
    if not actual:
        report.fail(f"no pictures in {actual_dir}")
    return report


def update_goldens(actual_dir: Path, golden_dir: Path) -> list[str]:
    """Replaces the goldens with the pictures (controls left out); returns the names written."""
    golden_dir.mkdir(parents=True, exist_ok=True)
    for stale in golden_dir.glob(PICTURE_GLOB):
        stale.unlink()
    written = []
    for name, path in _pictures(actual_dir).items():
        if not name.startswith(CONTROL_PREFIX):
            shutil.copyfile(path, golden_dir / name)
            written.append(name)
    return written


def main(argv: Sequence[str] | None = None) -> int:
    """Runs the check (or the update) and prints one line per picture."""
    args = _parser().parse_args(argv)
    if not args.actual.is_dir():
        print(f"error: {args.actual} is not a folder", file=sys.stderr)
        return EXIT_ERROR
    if args.update:
        for name in update_goldens(args.actual, args.goldens):
            print(f"golden {name}")
        return EXIT_OK
    tolerance = Tolerance(args.channel, args.bad_share)
    options = CheckOptions(args.diff, tolerance, args.allow_missing)
    report = check_pictures(args.actual, args.goldens, options)
    for line in report.lines:
        print(line)
    return EXIT_OK if report.passed else EXIT_FAILED


def _parser() -> argparse.ArgumentParser:
    """The command line arguments."""
    parser = argparse.ArgumentParser(prog="python -m stb_plus.visual")
    parser.add_argument("actual", type=Path)
    parser.add_argument("goldens", type=Path)
    parser.add_argument("--diff", type=Path, default=None)
    parser.add_argument("--update", action="store_true")
    parser.add_argument("--allow-missing", action="store_true")
    parser.add_argument("--channel", type=int, default=Tolerance().channel)
    parser.add_argument("--bad-share", type=float, default=Tolerance().bad_share)
    return parser


def _compare_one(
    name: str, paths: tuple[Path, Path], options: CheckOptions, report: CheckReport
) -> None:
    """Compares one picture with its golden; writes a diff picture when it fails."""
    actual, golden = (read_png(path.read_bytes()) for path in paths)
    result = compare_images(actual, golden, options.tolerance)
    if result.passed:
        report.ok(f"{name}: {result.summary()}")
        return
    report.fail(f"{name}: {result.summary()}")
    if options.diff_dir is not None:
        _write_diff(options.diff_dir / (Path(name).stem + DIFF_SUFFIX), actual, golden, options)


def _check_control(
    name: str, pictures: tuple[dict[str, Path], dict[str, Path]], options: CheckOptions,
    report: CheckReport,
) -> None:  # fmt: skip
    """The control picture must fail against its view's golden (or fresh picture).

    `pictures` holds the rendered pictures and the goldens, each by file name.
    """
    actual, goldens = pictures
    base = name.removeprefix(CONTROL_PREFIX)
    reference = goldens.get(base) or actual.get(base)
    if reference is None:
        report.fail(f"{name}: no {base} to compare the control with")
        return
    control = read_png(actual[name].read_bytes())
    result = compare_images(control, read_png(reference.read_bytes()), options.tolerance)
    if result.passed:
        report.fail(f"{name}: a deliberately wrong picture passed, so the check is blind")
    else:
        report.ok(f"{name}: rejected as it should be ({result.summary()})")


def _write_diff(path: Path, actual: np.ndarray, golden: np.ndarray, options: CheckOptions) -> None:
    """Writes the diff picture for a failed comparison."""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(encode_png(diff_image(actual, golden, options.tolerance)))


def _pictures(folder: Path) -> dict[str, Path]:
    """The pictures in `folder` by file name, sorted; empty when the folder is missing."""
    if not folder.is_dir():
        return {}
    return {path.name: path for path in sorted(folder.glob(PICTURE_GLOB))}
