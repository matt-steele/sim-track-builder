"""The build choices as command-line options, shared by `stb-plus export` and the .blend build.

    --region auto|arid|temperate
    --preset low|medium|high  --skip STAGE[,STAGE...]   (terrain, edges, runoff, ...)
    --erosion 0..3  --erosion-seed N

The offered values come from the core's registries (`build.choice_lists`), so the
command line, the Blender panel and the build agree on them (FR-29).
"""

from __future__ import annotations

import argparse

from stb_plus.build import AUTO, MAX_EROSION, BuildChoices, ChoiceError, choice_lists

SKIP_SEPARATOR = ","
"""Separates stage ids in one `--skip` value."""


def add_choice_arguments(parser: argparse.ArgumentParser) -> None:
    """Adds `--region`, `--preset`, `--skip`, `--erosion` and `--erosion-seed` to `parser`."""
    lists = choice_lists()
    parser.add_argument(
        "--region", choices=(AUTO, *lists.regions), default=AUTO,
        help="scatter and ground region (default: picked by the track's tags and land cover)",
    )  # fmt: skip
    parser.add_argument(
        "--preset", choices=lists.presets,
        help="LOD distances and budgets (default: the track's saved preset, else "
        f"{lists.default_preset})",
    )  # fmt: skip
    parser.add_argument(
        "--skip", action="append", default=[], metavar="STAGE",
        help=f"leave out stages ({', '.join(stage for stage, _ in lists.stages)}); repeat or "
        "separate with commas",
    )  # fmt: skip
    default = BuildChoices()
    parser.add_argument(
        "--erosion", type=float, default=default.erosion, metavar="STRENGTH",
        help=f"how hard the terrain is eroded, 0 (off) to {MAX_EROSION:g} "
        f"(default: {default.erosion:g})",
    )  # fmt: skip
    parser.add_argument(
        "--erosion-seed", type=int, default=default.erosion_seed, metavar="N",
        help="varies where the rain falls, so the same hills erode into other gullies "
        f"(default: {default.erosion_seed})",
    )  # fmt: skip


def choices_from(args: argparse.Namespace) -> BuildChoices:
    """The `BuildChoices` the parsed `args` ask for.

    Raises ChoiceError for an unknown stage (argparse checks the region and preset;
    `check_choices` the erosion's range, when the build starts).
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
    return BuildChoices(args.region, args.preset, skip, args.erosion, args.erosion_seed)


def choice_arguments(choices: BuildChoices) -> list[str]:
    """The command-line options that ask for `choices` (the inverse of `choices_from`).

    Shown by the panel so a panel build can be repeated from a terminal; defaults
    are left out.
    """
    args = []
    if choices.region != AUTO:
        args += ["--region", choices.region]
    if choices.preset is not None:
        args += ["--preset", choices.preset]
    if choices.skip:
        args += ["--skip", SKIP_SEPARATOR.join(sorted(choices.skip))]
    default = BuildChoices()
    if choices.erosion != default.erosion:
        args += ["--erosion", repr(float(choices.erosion))]
    if choices.erosion_seed != default.erosion_seed:
        args += ["--erosion-seed", str(choices.erosion_seed)]
    return args
