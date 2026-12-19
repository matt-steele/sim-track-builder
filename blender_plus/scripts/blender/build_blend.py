"""Blender entry point for the headless build (see scripts/blender/build.sh).

    blender -b --factory-startup --python scripts/blender/build_blend.py -- \
        --document DOC.json --package TRACK.zip --output OUT.blend [--no-bake] [--terrain DIR] \
        [--region R] [--preset P] [--skip STAGE,...] [--progress FILE] [--log FILE]

Exits 0 when the build passed its checks, 1 when a check failed, 2 on an error.
"""

from __future__ import annotations

import argparse
import json
import sys
import traceback
from pathlib import Path

SRC = Path(__file__).resolve().parents[2] / "src"
"""The repository's source folder, put on Blender's path so `stb_plus` imports."""
EXIT_OK, EXIT_FAILED, EXIT_ERROR = 0, 1, 2


def parse(argv: list[str]) -> argparse.Namespace:
    """Arguments after Blender's own `--` separator (the choices as `stb-plus export`'s)."""
    from stb_plus.cli_choices import add_choice_arguments  # noqa: PLC0415  why: SRC on path

    parser = argparse.ArgumentParser(prog="build_blend")
    parser.add_argument("--document", type=Path, required=True)
    parser.add_argument("--package", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--no-bake", action="store_true")
    parser.add_argument("--stbg", action="store_true", help="also write the .stbg handoff folder")
    parser.add_argument("--terrain", type=Path, help="ingest artefact folder for the terrain")
    parser.add_argument("--progress", type=Path, help="file that receives one line per step")
    parser.add_argument("--log", type=Path, help="file that receives everything the build prints")
    add_choice_arguments(parser)
    return parser.parse_args(argv[argv.index("--") + 1 :] if "--" in argv else [])


def main() -> int:
    """Runs the build and prints its report."""
    sys.path.insert(0, str(SRC))
    args = parse(sys.argv)
    from stb_plus.panel import log_tee  # noqa: PLC0415  why: needs SRC on the path
    from stb_plus.panel.progress_file import ProgressFile  # noqa: PLC0415  why: needs SRC

    progress = ProgressFile(args.progress) if args.progress else None
    log = log_tee.install(args.log) if args.log else None
    try:
        return build(args, progress)
    finally:
        if log is not None:
            log.close()


def build(args: argparse.Namespace, progress: "ProgressFile | None") -> int:  # noqa: F821, UP037
    """Runs the build for the parsed `args`, reporting to `progress`; returns the exit code."""
    from stb_plus.blender import BuildOptions, build_runner  # noqa: PLC0415  why: SRC on path
    from stb_plus.cli_choices import choices_from  # noqa: PLC0415  why: needs SRC on the path
    from stb_plus.panel.progress_file import run_with_progress  # noqa: PLC0415  why: SRC
    from stb_plus.panel.report_summary import failure_summary  # noqa: PLC0415  why: SRC

    try:
        from stb_plus.blender.runtime import running_version  # noqa: PLC0415  why: SRC on path
        from stb_plus.panel.blender_version import series_problem  # noqa: PLC0415  why: SRC on path

        # Step 1: refuse a Blender of another series before any work (clearer than the
        # attribute error it would hit deep in the build).
        wrong = series_problem(running_version())
        if wrong is not None:
            raise RuntimeError(wrong)
        options = BuildOptions(
            args.document,
            args.package,
            args.output,
            bake=not args.no_bake,
            stbg=args.stbg,
            terrain=args.terrain,
            choices=choices_from(args),
        )
        report = run_with_progress(build_runner(options), progress).report
    except Exception as error:  # why: any failure must reach the exit code, not hang Blender
        traceback.print_exc()
        if progress is not None and not progress.ended:
            progress.failed(f"{type(error).__name__}: {error}")
        return EXIT_ERROR
    print(json.dumps(report, indent=2))
    if progress is not None:
        if report["passed"]:
            progress.done(f"{args.output.stem}.report.json")
        else:
            progress.failed(failure_summary(report, f"{args.output.stem}.report.json"))
    return EXIT_OK if report["passed"] else EXIT_FAILED


if __name__ == "__main__":
    sys.exit(main())
