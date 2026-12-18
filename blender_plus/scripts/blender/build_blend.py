"""Blender entry point for the headless build (see scripts/blender/build.sh).

    blender -b --factory-startup --python scripts/blender/build_blend.py -- \
        --document DOC.json --package TRACK.zip --output OUT.blend [--no-bake] [--terrain DIR] \
        [--region R] [--preset P] [--skip STAGE,...] [--progress FILE]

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
    parser.add_argument("--terrain", type=Path, help="ingest artefact folder for the terrain")
    parser.add_argument("--progress", type=Path, help="file that receives one line per step")
    add_choice_arguments(parser)
    return parser.parse_args(argv[argv.index("--") + 1 :] if "--" in argv else [])


def main() -> int:
    """Runs the build and prints its report."""
    sys.path.insert(0, str(SRC))
    args = parse(sys.argv)
    from stb_plus.blender import (  # noqa: PLC0415  why: needs SRC on the path
        BuildOptions,
        build_runner,
    )
    from stb_plus.cli_choices import choices_from  # noqa: PLC0415  why: needs SRC on the path
    from stb_plus.panel.progress_file import (  # noqa: PLC0415  why: SRC
        ProgressFile,
        run_with_progress,
    )

    progress = ProgressFile(args.progress) if args.progress else None

    try:
        options = BuildOptions(
            args.document,
            args.package,
            args.output,
            bake=not args.no_bake,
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
            progress.failed("the build's checks failed; see the report")
    return EXIT_OK if report["passed"] else EXIT_FAILED


if __name__ == "__main__":
    sys.exit(main())
