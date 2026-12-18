"""The high-resolution relief each edge material bakes to its normal map (Matt's bake rule).

Every edge mesh draws a tiled material whose UVs count texture tiles (`edge_look`),
so one tile of relief, baked from real high-resolution geometry onto a flat tile,
serves every kerb or barrier drawn with that material. The geometry comes from one
Geometry Nodes group, `RELIEF_GROUP`, whose inputs are the contract `RELIEF_CONTRACT`
(name, type, range, default; checked in CI, dev bible). Each material's values for it
are in `assets/library/edge_detail.json`, with the bake's reach.

The relief is a function of the UVs that repeats once per tile along both axes: seams
(grooves on whole-number lines), flutes (cosine ridges) and grain (noise on a torus),
so the baked map tiles without a seam.
"""

from __future__ import annotations

import json
from dataclasses import dataclass
from pathlib import Path

from stb_plus.bake import GroupInput
from stb_plus.build.edge_look import EDGE_MATERIALS

DETAIL_FILE = Path(__file__).resolve().parents[3] / "assets" / "library" / "edge_detail.json"
"""Each edge material's relief values and the bake's reach."""
RELIEF_GROUP = "STB Edge Relief"
"""Name of the Geometry Nodes group that turns a tile into its high-resolution relief."""
GEOMETRY = GroupInput("Geometry", "GEOMETRY", 0.0, 0.0, ())
"""The group's geometry input and output: the tile in, its relief out."""
RELIEF_CONTRACT: tuple[GroupInput, ...] = (
    GEOMETRY,
    GroupInput("Level", "INT", 0.0, 10.0, (8.0,)),
    GroupInput("Seams U", "INT", 0.0, 64.0, (0.0,)),
    GroupInput("Seams V", "INT", 0.0, 64.0, (0.0,)),
    GroupInput("Seam Width", "VALUE", 0.0, 0.5, (0.01,)),
    GroupInput("Seam Depth", "VALUE", 0.0, 0.05, (0.0,)),
    GroupInput("Flutes U", "INT", 0.0, 128.0, (0.0,)),
    GroupInput("Flute Depth U", "VALUE", 0.0, 0.05, (0.0,)),
    GroupInput("Flutes V", "INT", 0.0, 128.0, (0.0,)),
    GroupInput("Flute Depth V", "VALUE", 0.0, 0.05, (0.0,)),
    GroupInput("Grain Scale", "VALUE", 0.0, 256.0, (16.0,)),
    GroupInput("Grain Depth", "VALUE", 0.0, 0.05, (0.0,)),
)
"""The relief group's inputs in order: subdivision level, then the relief's parts.

Counts are per tile (whole numbers, so the relief repeats per tile); widths are in
tiles; depths in metres. Seams sink, flutes and grain lift and sink about the tile.
"""
NORMAL_SAMPLER = "txNormal"
"""The sampler a material needs to take a baked normal map."""


@dataclass(frozen=True)
class EdgeDetail:
    """The relief values of every edge material that has them, and the bake's reach.

    Attributes:
        values: by kn5 material, the relief group's input values by input name.
        reach_m: how far from the tile the bake looks for the relief, metres.

    """

    values: dict[str, dict[str, float]]
    reach_m: float


def load_edge_detail(path: Path = DETAIL_FILE) -> EdgeDetail:
    """The edge detail file. Raises ValueError naming every problem in it."""
    raw = json.loads(path.read_text(encoding="utf-8"))
    detail = EdgeDetail(
        {name: dict(values) for name, values in raw["materials"].items()}, float(raw["reachM"])
    )
    problems = detail_problems(detail)
    if problems:
        raise ValueError(f"{path.name}: " + "; ".join(problems))
    return detail


def detail_problems(detail: EdgeDetail) -> list[str]:
    """Why `detail` cannot be baked: unknown materials, missing, extra or out-of-range values."""
    problems = []
    if detail.reach_m <= 0.0:
        problems.append("reachM must be above 0")
    for material, values in detail.values.items():
        spec = EDGE_MATERIALS.get(material)
        if spec is None or NORMAL_SAMPLER not in dict(spec.samplers):
            problems.append(f"{material} is not an edge material with a {NORMAL_SAMPLER}")
        problems += [f"{material}: {p}" for p in value_problems(values)]
        # why: relief beyond the reach would be cut off flat in the bake.
        if _deepest(values) >= detail.reach_m:
            problems.append(f"{material}: its relief reaches past reachM")
    return problems


def value_problems(values: dict[str, float]) -> list[str]:
    """Inputs of the contract that `values` lacks, has extra, or holds out of range."""
    inputs = {item.name: item for item in RELIEF_CONTRACT if item is not GEOMETRY}
    problems = [f"{name} is missing" for name in inputs if name not in values]
    problems += [f"{name} is not a relief input" for name in values if name not in inputs]
    for name, value in values.items():
        item = inputs.get(name)
        if item is None:
            continue
        if not item.low <= value <= item.high:
            problems.append(f"{name} {value} is outside {item.low}..{item.high}")
        elif item.kind == "INT" and value != int(value):
            problems.append(f"{name} {value} is not a whole number")
    return problems


def _deepest(values: dict[str, float]) -> float:
    """The furthest the relief of `values` can move a point from the tile, metres."""
    depths = ("Seam Depth", "Flute Depth U", "Flute Depth V", "Grain Depth")
    return sum(abs(float(values.get(name, 0.0))) for name in depths)


def contract_differences(
    found: tuple[GroupInput, ...], contract: tuple[GroupInput, ...] = RELIEF_CONTRACT
) -> list[str]:
    """How the inputs `found` on a node group differ from `contract`; empty if equal.

    One sentence per missing, extra or differing input, then one if the order differs.
    """
    wanted = {item.name: item for item in contract}
    have = {item.name: item for item in found}
    problems = [f"input {name} is missing" for name in wanted if name not in have]
    problems += [f"input {name} is not in the contract" for name in have if name not in wanted]
    problems += [
        f"input {name} is {have[name]}, the contract says {item}"
        for name, item in wanted.items()
        if name in have and have[name] != item
    ]
    if not problems and [i.name for i in found] != [i.name for i in contract]:
        problems.append("inputs are out of order")
    return problems
