"""The registry of kn5 model stages: each dressing stage registers itself.

A stage is a function from the polished models and a `StageContext` to the changed
models and the licence files it adds. It lives in its own `stage_<name>.py` module and
registers with `@model_stage(name, order)`; `run_stages` imports every `stage_*` module
(found by name) and runs the stages in `order`. A new stage is one new file, so the
export never edits a shared list (that list took 13 conflicted merges).
"""

from __future__ import annotations

import importlib
import pkgutil
from collections.abc import Callable
from dataclasses import dataclass

from stb_plus.build.kn5_export import PolishedModel
from stb_plus.build.plan import BuildPlan
from stb_plus.build.road_look import RoadLook

STAGE_PREFIX = "stage_"
"""Module name prefix by which stage modules are found."""


@dataclass(frozen=True)
class StageContext:
    """What a stage may read: the plan, the road's look and the meshes the export hides."""

    plan: BuildPlan
    look: RoadLook
    hidden: frozenset[str]


Stage = Callable[[list[PolishedModel], StageContext], tuple[list[PolishedModel], dict[str, bytes]]]
"""A stage: (models, context) to (models, licence files added)."""
_REGISTRY: dict[str, tuple[int, Stage]] = {}


def model_stage(name: str, order: int) -> Callable[[Stage], Stage]:
    """Decorator registering a stage under `name`, run in ascending `order`.

    Raises ValueError for a name or an order already taken, so two stages never
    swap places silently.
    """

    def register(stage: Stage) -> Stage:
        """Adds `stage` to the registry."""
        if name in _REGISTRY or any(order == taken for taken, _ in _REGISTRY.values()):
            raise ValueError(f"stage {name!r} or its order {order} is already registered")
        _REGISTRY[name] = (order, stage)
        return stage

    return register


def stage_names() -> list[str]:
    """Registered stage names in run order, after importing every `stage_*` module."""
    # Step 1: import every module named `stage_*`; importing registers its stage.
    package = importlib.import_module(__package__ or "stb_plus.build")
    for info in pkgutil.iter_modules(package.__path__):
        if info.name.startswith(STAGE_PREFIX):
            importlib.import_module(f"{package.__name__}.{info.name}")
    # Step 2: the names, by order number.
    return [name for name, _ in sorted(_REGISTRY.items(), key=lambda item: item[1][0])]


def run_stages(
    models: list[PolishedModel], context: StageContext
) -> tuple[list[PolishedModel], dict[str, bytes]]:
    """Runs every registered stage in order; returns the models and all licence files."""
    # Step 1: each stage gets the models the one before it made.
    files: dict[str, bytes] = {}
    for name in stage_names():
        models, added = _REGISTRY[name][1](models, context)
        # Step 2: licence files add up across stages.
        files |= added
    return models, files
