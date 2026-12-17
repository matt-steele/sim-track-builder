"""The `stb-plus` command line: check a document against the contract, inspect a package.

    stb-plus validate DOCUMENT.json [--contract DIR]
    stb-plus inspect TRACK_FOLDER_OR_ZIP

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
from stb_plus.contract import load_pin, validate_document
from stb_plus.core import BUILTIN_SURFACES, classify_mesh, load_package, open_source

EXIT_OK, EXIT_FAILED, EXIT_ERROR = 0, 1, 2
"""Process exit codes."""
DEFAULT_CONTRACT = Path("contract")
"""Contract folder used when `--contract` is not given (the repo's own)."""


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
    return parser


def main(argv: Sequence[str] | None = None, out: TextIO = sys.stdout) -> int:
    """Runs the command in `argv` (default: the process arguments), writing to `out`."""
    args = build_parser().parse_args(argv)
    try:
        if args.command == "validate":
            return run_validate(args.document, args.contract, out)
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
