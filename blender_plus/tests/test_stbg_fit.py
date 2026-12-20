"""The `.stbg` handoff follows the preset's track budget and the kn5's auto-reduce cuts."""

from __future__ import annotations

import json
from dataclasses import replace
from pathlib import Path

import numpy as np
import pytest

from scatter_site import site
from stb_plus.core import Mesh, Node, load_package, open_source
from stb_plus.presets import Budgets, CarReserve, default_preset
from stb_plus.scatter import build_scatter, group_name
from stb_plus.stbg import Extras, build_handoff, write_handoff
from stb_plus.stbg.fit import (
    budget_entry,
    carried_kinds,
    fit_scatter,
    handoff_cost,
    handoff_report,
    lost_kinds,
    scatter_load,
    static_cost,
    without_kinds,
)
from test_stbg_scatter import FIXTURE, _grass_pack

HUGE = 10**9
"""A budget no test package reaches."""


def _loaded():  # type: ignore[no-untyped-def]
    """The fixture package, its document and its models, with and without a grass group."""
    loaded = load_package(open_source(FIXTURE / "cholla_ridge_ac.zip"))
    document = json.loads((FIXTURE / "cholla_ridge.stb-intermediate.json").read_text("utf-8"))
    model = loaded.models[0]
    vertices = np.zeros((3, 11), dtype=np.float32)
    vertices[:, 0:3] = [[0, 0, 0], [1, 0, 0], [0, 0, 1]]
    flag = Mesh(True, True, True, vertices, np.array([0, 1, 2]), 0, 0, 0.0, 0.0, (0, 0, 0, 1), True)
    group = Node(1, group_name("grass"), True, children=(Node(2, "grass_0", True, mesh=flag),))
    root = replace(model.kn5.root, children=(*model.kn5.root.children, group))
    with_group = [(model.file, replace(model.kn5, root=root))]
    return loaded, document, [(model.file, model.kn5)], with_group


def _preset(calls: int = HUGE):  # type: ignore[no-untyped-def]
    """The default preset with no car reserve and `calls` draw calls."""
    budgets = Budgets(HUGE, calls, HUGE, HUGE, HUGE, HUGE, HUGE)
    return replace(default_preset(), budgets=budgets, car_reserve=CarReserve(0, 0, 0))


def _scatter():  # type: ignore[no-untyped-def]
    """The grass stand-in pack placed on the shared test site."""
    return build_scatter(_grass_pack(), site())


def test_carried_kinds_lists_kinds_with_instances() -> None:
    """Only kinds with instances count; no scatter gives none."""
    assert carried_kinds(_scatter()) == ["grass"]
    assert carried_kinds(None) == []


def test_without_kinds_empties_a_kind_but_keeps_the_species_list() -> None:
    """The kind stays in rule order with no instances; its count is zero."""
    scatter = _scatter()
    emptied = without_kinds(scatter, {"grass"})
    assert [s.kind for s in emptied.layer.sets] == [s.kind for s in scatter.layer.sets]
    assert carried_kinds(emptied) == []
    assert emptied.counts["grass"] == 0
    assert without_kinds(scatter, set()) is scatter


def test_lost_kinds_are_those_whose_group_the_models_lack() -> None:
    """A kind is lost when no model has its group (the auto-reduce removed it)."""
    _, _, bare, with_group = _loaded()
    assert lost_kinds(_scatter(), bare) == {"grass"}
    assert lost_kinds(_scatter(), with_group) == set()


def test_scatter_load_counts_triangles_species_and_textures() -> None:
    """Triangles sum over instances; one draw call per used variant; one material per texture."""
    triangles, calls, materials = scatter_load(_scatter())
    assert triangles > 0
    assert calls >= 1
    assert materials == 1
    assert scatter_load(None) == (0, 0, 0)


def test_static_and_handoff_cost_add_the_scatter() -> None:
    """The handoff costs the static models plus the instances."""
    _, _, _, with_group = _loaded()
    scatter = _scatter()
    static = static_cost(with_group, scatter)
    total = handoff_cost(static, scatter)
    triangles, calls, materials = scatter_load(scatter)
    assert total.drawn_triangles == static.drawn_triangles + triangles
    assert total.draw_calls == static.draw_calls + calls
    assert total.materials == static.materials + materials
    # The grass group of the kn5 is not counted twice.
    assert static.drawn_triangles < static_cost(with_group, None).drawn_triangles


def test_a_cut_group_drops_its_instances_and_reports_it() -> None:
    """Parity: with the grass group gone from the models the instances go too."""
    _, _, bare, with_group = _loaded()
    kept, cuts = fit_scatter(_scatter(), with_group, _preset())
    assert carried_kinds(kept) == ["grass"]
    assert cuts == ()
    dropped, cuts = fit_scatter(_scatter(), bare, _preset())
    assert carried_kinds(dropped) == []
    assert [c.step for c in cuts] == ["drop lost scatter"]
    assert fit_scatter(None, bare, _preset()) == (None, ())


def test_an_over_budget_handoff_drops_kinds_least_noticeable_first() -> None:
    """With too few draw calls the grass kind is cut and the cut is listed."""
    _, _, _, with_group = _loaded()
    static = static_cost(with_group, _scatter())
    tight = _preset(calls=static.draw_calls)
    cut, cuts = fit_scatter(_scatter(), with_group, tight)
    assert carried_kinds(cut) == []
    assert [c.step for c in cuts] == ["drop polish_scatter_grass"]
    assert cuts[0].after["drawCalls"] < cuts[0].before["drawCalls"]


def test_the_handoff_report_names_the_budget_and_its_problems() -> None:
    """A handoff over its draw calls fails with a message naming the stbg and the preset."""
    loaded, document, _, with_group = _loaded()
    scatter = _scatter()
    extras = Extras(scatter=scatter, preset=_preset(calls=1))
    handoff = build_handoff(loaded, with_group, document, extras)
    assert handoff.report["passed"] is False
    assert handoff.report["problems"][0].startswith("stbg budget drawCalls")
    fine = build_handoff(loaded, with_group, document, replace(extras, preset=_preset()))
    assert fine.report["passed"]
    assert fine.report["problems"] == []
    assert fine.report["reduced"] == []
    cost = handoff_cost(static_cost(with_group, scatter), scatter)
    report = handoff_report(fine.document, fine.files, cost, _preset())
    assert report["rows"]["materials"]["used"] == len(fine.document["materials"])


def test_a_handoff_without_a_preset_has_no_report(tmp_path: Path) -> None:
    """No preset, no budget entry; with one, the written report carries the budget."""
    loaded, document, bare, _ = _loaded()
    plain = build_handoff(loaded, bare, document)
    assert plain.report == {}
    assert write_handoff(plain, "t", tmp_path)["budget"] == {}
    fitted = build_handoff(loaded, bare, document, Extras(preset=_preset()))
    assert write_handoff(fitted, "u", tmp_path)["budget"]["preset"] == default_preset().name


def test_stbg_reductions_follow_the_models_cuts() -> None:
    """Instances of a group the models lack are not in the handoff."""
    loaded, document, bare, with_group = _loaded()
    extras = Extras(scatter=_scatter(), preset=_preset())
    gone = build_handoff(loaded, bare, document, extras)
    there = build_handoff(loaded, with_group, document, extras)
    assert gone.document["instances"] == []
    assert there.document["instances"]
    assert [c["step"] for c in gone.report["reduced"]] == ["drop lost scatter"]
    with pytest.raises(KeyError):
        gone.document["nothing"]


def test_budget_entry_is_empty_without_a_preset_and_lists_the_cuts_with_one() -> None:
    """No preset gives no entry; a preset gives the budget and the cuts."""
    loaded, document, bare, _ = _loaded()
    handoff = build_handoff(loaded, bare, document)
    assert budget_entry(handoff.document, handoff.files, (bare, None, None), ()) == {}
    entry = budget_entry(handoff.document, handoff.files, (bare, None, _preset()), ())
    assert entry["reduced"] == []
    assert entry["passed"]
