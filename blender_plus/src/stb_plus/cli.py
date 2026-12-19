"""The `stb-plus` command line: check a document, inspect a package, export a polished one.

    stb-plus validate DOCUMENT.json [--contract DIR]
    stb-plus inspect TRACK_FOLDER_OR_ZIP
    stb-plus export DOCUMENT.json TRACK_FOLDER_OR_ZIP OUT_DIR [--contract DIR] [--replace]
        [--region R] [--preset low|medium|high] [--skip STAGE,...]
        [--terrain ARTEFACT_DIR | --no-terrain]
    stb-plus ingest DOCUMENT.json [--cache DIR] [--spacing M] [--margin M]
    stb-plus compat TRACK_FOLDER_OR_ZIP [--profile ID ...] [--profiles DIR]
    stb-plus species OUT_DIR [--grid N] [--cell-px N]

Exit codes: 0 pass, 1 the input failed a check, 2 the command could not run.
"""

from __future__ import annotations

import argparse
import collections
import json
import sys
from collections.abc import Sequence
from pathlib import Path
from typing import TextIO

from stb_plus import __version__
from stb_plus.build import ExportOptions, export_track, terrain_sources
from stb_plus.cli_choices import add_choice_arguments, choices_from
from stb_plus.compat import ERROR, PROFILES_DIR, check_package, load_profiles
from stb_plus.contract import load_pin, validate_document
from stb_plus.core import BUILTIN_SURFACES, classify_mesh, load_package, open_source
from stb_plus.ingest import (
    DEFAULT_MARGIN_M,
    DEFAULT_SPACING_M,
    ArtefactCache,
    Fetcher,
    HttpFetcher,
    IngestOptions,
    run_ingest,
    summary,
)
from stb_plus.species import DEFAULT_CELL_PX, DEFAULT_GRID, AtlasSpec, build_library

EXIT_OK, EXIT_FAILED, EXIT_ERROR = 0, 1, 2
"""Process exit codes."""
DEFAULT_CONTRACT = Path("contract")
"""Contract folder used when `--contract` is not given (the repo's own)."""
DEFAULT_CACHE = Path(".cache/ingest")
"""Ingest cache folder used when `--cache` is not given (ignored by git)."""


def build_parser() -> argparse.ArgumentParser:
    """The argument parser for every subcommand."""
    parser = argparse.ArgumentParser(prog="stb-plus", description=__doc__.splitlines()[0])
    parser.add_argument("--version", action="version", version=f"stb-plus {__version__}")
    commands = parser.add_subparsers(dest="command", required=True)
    validate = commands.add_parser("validate", help="check a document against the contract")
    validate.add_argument("document", type=Path)
    validate.add_argument("--contract", type=Path, default=DEFAULT_CONTRACT)
    inspect = commands.add_parser("inspect", help="summarise an AC1 track folder or zip")
    inspect.add_argument("package", type=Path)
    export = commands.add_parser("export", help="write the polished AC package and check it")
    export.add_argument("document", type=Path)
    export.add_argument("package", type=Path)
    export.add_argument("out", type=Path, help="folder that receives <track id>/")
    export.add_argument("--contract", type=Path, default=DEFAULT_CONTRACT)
    export.add_argument(
        "--replace", action="store_true", help="remove an earlier export of the track first"
    )
    add_choice_arguments(export)
    terrain = export.add_mutually_exclusive_group()
    terrain.add_argument(
        "--terrain", type=Path, help="ingest artefact folder for real heights and land cover"
    )
    terrain.add_argument("--no-terrain", action="store_true", help="build no terrain")
    compat = commands.add_parser("compat", help="check a package against loader profiles")
    compat.add_argument("package", type=Path)
    compat.add_argument(
        "--profile", action="append", help="profile id to check (repeatable; default: all)"
    )
    compat.add_argument("--profiles", type=Path, default=PROFILES_DIR)
    add_ingest(commands)
    add_species(commands)
    return parser


def add_ingest(commands: argparse._SubParsersAction) -> None:  # type: ignore[type-arg]
    """Adds the `ingest` subcommand to `commands`."""
    ingest = commands.add_parser("ingest", help="fetch open heights and land cover round a track")
    ingest.add_argument("document", type=Path)
    ingest.add_argument("--cache", type=Path, default=DEFAULT_CACHE)
    ingest.add_argument("--spacing", type=float, default=DEFAULT_SPACING_M, help="metres")
    ingest.add_argument("--margin", type=float, default=DEFAULT_MARGIN_M, help="metres")


def add_species(commands: argparse._SubParsersAction) -> None:  # type: ignore[type-arg]
    """Adds the `species` subcommand to `commands`."""
    species = commands.add_parser("species", help="bake vegetation LOD chains and impostor atlases")
    species.add_argument("out", type=Path, help="new folder for the library")
    species.add_argument("--grid", type=int, default=DEFAULT_GRID, help="atlas cells per side")
    species.add_argument("--cell-px", type=int, default=DEFAULT_CELL_PX, help="pixels per cell")


def main(argv: Sequence[str] | None = None, out: TextIO = sys.stdout) -> int:
    """Runs the command in `argv` (default: the process arguments), writing to `out`."""
    args = build_parser().parse_args(argv)
    try:
        if args.command == "validate":
            return run_validate(args.document, args.contract, out)
        if args.command == "export":
            return run_export(args, out)
        if args.command == "ingest":
            return run_ingest_command(args, out, HttpFetcher())
        if args.command in SIMPLE_COMMANDS:
            return SIMPLE_COMMANDS[args.command](args, out)
        return run_inspect(args.package, out)
    except (OSError, ValueError) as error:
        # PinError, FormatError, PackageError, SourceError and IniError are ValueErrors.
        out.write(f"error: {error}\n")
        return EXIT_ERROR


def run_validate(document: Path, contract: Path, out: TextIO) -> int:
    """Validates `document` against the pin in `contract`; prints each problem."""
    pin = load_pin(contract)
    problems = validate_document(json.loads(document.read_text(encoding="utf-8")), pin)
    for problem in problems:
        out.write(f"error: {problem}\n")
    verdict = "fails" if problems else "passes"
    out.write(f"{document.name} {verdict} {pin.schema} {pin.version}\n")
    return EXIT_FAILED if problems else EXIT_OK


def run_inspect(package_path: Path, out: TextIO) -> int:
    """Prints the models, mesh counts by role and surfaces of a track package."""
    package = load_package(open_source(package_path))
    keys = tuple(s.values["KEY"] for s in package.surfaces if "KEY" in s.values) + BUILTIN_SURFACES
    out.write(f"track {package.track_id}: {len(package.files)} files\n")
    for model in package.models:
        roles = collections.Counter(
            classify_mesh(node.name, keys).role
            for node, _ in model.kn5.root.walk()
            if node.mesh is not None
        )
        summary = ", ".join(f"{count} {role}" for role, count in sorted(roles.items()))
        out.write(f"  {model.file}: {len(model.kn5.materials)} materials, meshes: {summary}\n")
    return EXIT_OK


def run_export(args: argparse.Namespace, out: TextIO) -> int:
    """Validates the document, then writes and checks the polished package.

    `args` carries `document`, `package`, `out`, `contract`, `replace`, the choices
    (`cli_choices`), `terrain` (artefact folder or None) and `no_terrain`. Prints the report as
    JSON; the exit code says whether the document, the road and the output passed.
    """
    # Step 1: an invalid document stops the export before anything is written.
    if run_validate(args.document, args.contract, out) != EXIT_OK:
        return EXIT_FAILED
    # Step 2: build, write and check; the report is the command's output.
    document = json.loads(args.document.read_text(encoding="utf-8"))
    sources = None
    if not args.no_terrain:
        sources = terrain_sources(document, args.document.parent, args.terrain)
    options = ExportOptions(replace=args.replace, choices=choices_from(args), terrain=sources)
    report = export_track(document, args.package, args.out, options)
    out.write(json.dumps(report, indent=2) + "\n")
    return EXIT_OK if report["passed"] else EXIT_FAILED


def run_compat(args: argparse.Namespace, out: TextIO) -> int:
    """Checks a package against loader profiles; prints each finding and a verdict per profile.

    `args` carries `package`, `profiles` (folder) and `profile` (ids, None for all).
    Fails only on errors (confirmed capabilities); warnings are printed and pass.
    Raises ValueError for an id that names no profile.
    """
    # Step 1: the profiles asked for (all by default); an unknown id is refused.
    profiles = load_profiles(args.profiles)
    wanted = args.profile or [p.id for p in profiles]
    unknown = sorted(set(wanted) - {p.id for p in profiles})
    if unknown:
        raise ValueError(f"no profile named {', '.join(unknown)}")
    chosen = [p for p in profiles if p.id in wanted]
    # Step 2: check, then print the findings and one verdict line per profile.
    findings = check_package(load_package(open_source(args.package)), chosen)
    for finding in findings:
        out.write(f"{finding.severity}: {finding}\n")
    for profile in chosen:
        mine = [f for f in findings if f.profile == profile.id]
        errors = sum(f.severity == ERROR for f in mine)
        verdict = "fails" if errors else "passes"
        out.write(f"{args.package.name} {verdict} {profile.id}: ")
        out.write(f"{errors} errors, {len(mine) - errors} warnings\n")
    return EXIT_FAILED if any(f.severity == ERROR for f in findings) else EXIT_OK


def run_species(args: argparse.Namespace, out: TextIO) -> int:
    """Bakes the species library into `args.out`; prints one line per species."""
    spec = AtlasSpec(grid=args.grid, cell_px=args.cell_px)
    for item in build_library(args.out, spec):
        out.write(
            f"{item.id}: {len(item.lods)} meshes, impostor {item.impostor_from_m is not None}\n"
        )
    return EXIT_OK


def run_ingest_command(args: argparse.Namespace, out: TextIO, fetcher: Fetcher) -> int:
    """Runs the ingest stage for `args.document` through `fetcher`; prints its summary.

    `args` carries `document`, `cache`, `spacing` and `margin`. A cached artefact is
    reused without touching the network.
    """
    document = json.loads(args.document.read_text(encoding="utf-8"))
    options = IngestOptions(spacing_m=args.spacing, margin_m=args.margin)
    result = run_ingest(document, ArtefactCache(args.cache), fetcher, options)
    out.write("".join(f"{line}\n" for line in summary(result)))
    return EXIT_OK


SIMPLE_COMMANDS = {"compat": run_compat, "species": run_species}
"""Commands that take only the parsed arguments and the output stream, by name."""
