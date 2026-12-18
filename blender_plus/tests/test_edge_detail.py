"""The edge materials' relief values and the relief group's contract (T-120)."""

from __future__ import annotations

import json
from dataclasses import replace
from pathlib import Path

import pytest

from stb_plus.bake import GroupInput
from stb_plus.build import (
    KERB_CONTRACT,
    RELIEF_CONTRACT,
    EdgeDetail,
    contract_differences,
    load_edge_detail,
)
from stb_plus.build.edge_detail import detail_problems, value_problems


def _values() -> dict[str, float]:
    """Every relief input at its contract default."""
    return {i.name: i.default[0] for i in RELIEF_CONTRACT if i.kind != "GEOMETRY"}


def test_the_repositorys_file_loads_and_every_material_takes_a_normal_map() -> None:
    detail = load_edge_detail()
    assert set(detail.values) == {"polish_kerb", "polish_concrete", "polish_steel", "polish_tyres"}
    assert detail.reach_m > 0.0


def test_a_broken_file_is_refused_with_every_problem(tmp_path: Path) -> None:
    path = tmp_path / "edge_detail.json"
    bad = _values() | {"Level": 11.0, "Bumps": 1.0}
    path.write_text(json.dumps({"reachM": 0.04, "materials": {"polish_fence": bad}}))
    with pytest.raises(ValueError, match="polish_fence") as error:
        load_edge_detail(path)
    assert "Level 11.0 is outside" in str(error.value)
    assert "Bumps is not a relief input" in str(error.value)


def test_relief_deeper_than_the_reach_and_a_bad_reach_are_named() -> None:
    deep = _values() | {"Seam Depth": 0.03, "Grain Depth": 0.02}
    problems = detail_problems(EdgeDetail({"polish_kerb": deep}, 0.0))
    assert problems == ["reachM must be above 0", "polish_kerb: its relief reaches past reachM"]
    assert detail_problems(EdgeDetail({"polish_kerb": _values()}, 0.04)) == []


def test_values_must_be_whole_where_the_input_counts() -> None:
    values = _values()
    del values["Grain Scale"]
    assert value_problems(values | {"Seams U": 2.5}) == [
        "Grain Scale is missing",
        "Seams U 2.5 is not a whole number",
    ]


def test_a_group_differing_from_the_contract_is_described() -> None:
    assert contract_differences(RELIEF_CONTRACT) == []
    level = replace(RELIEF_CONTRACT[1], high=12.0)
    extra = GroupInput("Bumps", "VALUE", 0.0, 1.0, (0.0,))
    found = (RELIEF_CONTRACT[0], level, *RELIEF_CONTRACT[3:], extra)
    assert contract_differences(found) == [
        "input Seams U is missing",
        "input Bumps is not in the contract",
        f"input Level is {level}, the contract says {RELIEF_CONTRACT[1]}",
    ]
    swapped = (RELIEF_CONTRACT[1], RELIEF_CONTRACT[0], *RELIEF_CONTRACT[2:])
    assert contract_differences(swapped) == ["inputs are out of order"]


def test_any_contract_can_be_checked() -> None:
    assert contract_differences(KERB_CONTRACT, KERB_CONTRACT) == []
    assert contract_differences(KERB_CONTRACT[1:], KERB_CONTRACT) == ["input Geometry is missing"]
