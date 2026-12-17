"""The build choices as command-line options, shared by `stb-plus export` and the .blend build.

    --region auto|arid|temperate  --bands auto|green|blue_red
    --preset low|medium|high      --skip STAGE[,STAGE...]   (terrain, edges, runoff, ...)

The offered values come from the core's registries (`build.choice_lists`), so the
command line, the Blender panel and the build agree on them (FR-29).
"""

from __future__ import annotations

import argparse

from stb_plus.build import AUTO, BuildChoices, ChoiceError, choice_lists

SKIP_SEPARATOR = ","
"""Separates stage ids in one `--skip` value."""


def add_choice_arguments(parser: argparse.ArgumentParser) -> None:
    """Adds `--region`, `--bands`, `--preset` and `--skip` to `parser`."""
    lists = choice_lists()
    parser.add_argument(
        "--region", choices=(AUTO, *lists.regions), default=AUTO,
        help="scatter and ground region (default: picked by the track's tags and land cover)",
    )  # fmt: skip
    parser.add_argument(
        "--bands", choices=(AUTO, *lists.bands), default=AUTO,
        help="run-off band scheme (default: picked by the track's tags)",
    )  # fmt: skip
    parser.add_argument(
        "--preset", choices=lists.presets,
        help=f"LOD distances and budgets (default: {lists.default_preset})",
    )  # fmt: skip
    parser.add_argument(
        "--skip", action="append", default=[], metavar="STAGE",
        help=f"leave out stages ({', '.join(stage for stage, _ in lists.stages)}); repeat or "
        "separate with commas",
    )  # fmt: skip


def choices_from(args: argparse.Namespace) -> BuildChoices:
    """The `BuildChoices` the parsed `args` ask for.

    Raises ChoiceError for an unknown stage (the other options are checked by argparse).
    """
    # Step 1: every --skip value, split on commas, blanks dropped.
    skip = frozenset(
        stage.strip() for value in args.skip for stage in value.split(SKIP_SEPARATOR)
    ) - {""}
    known = {stage for stage, _ in choice_lists().stages}
    unknown = sorted(skip - known)
    if unknown:
        raise ChoiceError(f"no stage {', '.join(unknown)} (have {', '.join(sorted(known))})")
    # Step 2: the choices themselves.
    return BuildChoices(region=args.region, bands=args.bands, preset=args.preset, skip=skip)


def choice_arguments(choices: BuildChoices) -> list[str]:
    """The command-line options that ask for `choices` (the inverse of `choices_from`).

    Shown by the panel so a panel build can be repeated from a terminal; defaults
    are left out.
    """
    args = []
    if choices.region != AUTO:
        args += ["--region", choices.region]
    if choices.bands != AUTO:
        args += ["--bands", choices.bands]
    if choices.preset is not None:
        args += ["--preset", choices.preset]
    if choices.skip:
        args += ["--skip", SKIP_SEPARATOR.join(sorted(choices.skip))]
    return args
