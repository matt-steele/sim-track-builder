"""Build: the model stages register themselves and run in order."""

import pytest

from stb_plus.build import stages
from stb_plus.build.stages import StageContext, model_stage, run_stages, stage_names


def test_every_stage_module_is_found_and_ordered():
    assert stage_names() == [
        "edges",
        "barriers",
        "marks",
        "hidden",
        "scatter",
        "terrain",
        "runoff",
        "props",
        "decals",
    ]


def test_a_taken_name_or_order_is_refused():
    stage_names()
    with pytest.raises(ValueError, match="already registered"):
        model_stage("edges", order=999)(lambda models, context: (models, {}))
    with pytest.raises(ValueError, match="already registered"):
        model_stage("other", order=10)(lambda models, context: (models, {}))


def test_run_stages_threads_models_and_collects_licences(monkeypatch):
    calls = []

    def first(models, context):
        calls.append("first")
        return [*models, "a"], {"x": b"1"}

    def second(models, context):
        calls.append("second")
        return [*models, "b"], {"y": b"2"}

    monkeypatch.setattr(stages, "_REGISTRY", {"s2": (2, second), "s1": (1, first)})
    monkeypatch.setattr(stages, "stage_names", lambda: ["s1", "s2"])
    models, files = run_stages([], StageContext(None, None, frozenset()))  # type: ignore[arg-type]
    assert (calls, models, files) == (["first", "second"], ["a", "b"], {"x": b"1", "y": b"2"})
