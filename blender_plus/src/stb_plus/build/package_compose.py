"""Composing the polished package before anything is written: its finished kn5 models.

`compose_package` runs every model stage, the preset's LODs and the texture trim, and
gathers the files the stages add. The Blender build realises the composed models in
the scene's Game collection and writes the package from the reopened .blend
(`ComposedPackage.with_models`); `stb-plus export` writes them as composed. Both go
through `export.write_package`, so the two packages can only differ in their models.
"""

from __future__ import annotations

from dataclasses import dataclass, replace

from stb_plus.build.editor_trees import hidden_trees
from stb_plus.build.kn5_export import PolishedModel, polished_models
from stb_plus.build.kn5_trim import trim_undrawn
from stb_plus.build.physics import PhysicsMesh, physics_meshes
from stb_plus.build.plan import BuildPlan
from stb_plus.build.road_cover import covered_road, grid_cover
from stb_plus.build.road_look import RoadLook, WearExtras, default_look, worn_look
from stb_plus.build.stages import StageContext, run_stages
from stb_plus.core import Kn5, PackageSource, TrackPackage
from stb_plus.presets import Preset, default_preset, with_lods


@dataclass(frozen=True)
class ComposedPackage:
    """The finished models of a package and what writing it needs besides the source."""

    plan: BuildPlan
    package: TrackPackage
    source: PackageSource
    models: list[PolishedModel]
    """Every kn5 of the package, finished (stages, LODs, trim), in models.ini order."""
    dressing: dict[str, bytes]
    """Files the stages add (licences of the dressing packs)."""
    hidden: list[str]
    """Names of the physics meshes the export hides."""
    look: RoadLook
    preset: Preset
    trimmed: int
    """Texture bytes the trim saved."""
    meshes: list[PhysicsMesh]
    """The source package's physics meshes."""
    overridden: frozenset[str] = frozenset()
    """Names of the graphics nodes a hand edit replaced (exempt from the unchanged check)."""

    def with_models(self, models: list[tuple[str, Kn5]]) -> ComposedPackage:
        """The package with its models replaced by (file, kn5) pairs, such as the scene's.

        Raises ValueError unless the files are the composed ones, in the same order.
        """
        files = [file for file, _ in models]
        if files != [model.file for model in self.models]:
            raise ValueError(f"models {files} are not the package's {self.model_files}")
        return replace(self, models=[PolishedModel(file, kn5) for file, kn5 in models])

    @property
    def model_files(self) -> list[str]:
        """The models' file names, in order."""
        return [model.file for model in self.models]


def compose_package(
    plan: BuildPlan, package: TrackPackage, source: PackageSource
) -> ComposedPackage:
    """The package's finished models: road, every model stage, LODs and trimmed textures."""
    # Step 1: what the export hides, and the road's look.
    meshes = physics_meshes(package)
    hidden = hidden_meshes(plan, meshes, package)
    look = road_look(plan, source)
    kn5s = {m.file: m.kn5 for m in package.models}
    polished = polished_models(kn5s, meshes, plan.grid, look)
    # Step 2: every registered stage, then the preset's LODs and the trim.
    # why: the stages register themselves (`stages`), so a new one never edits this file.
    models, dressing = run_stages(polished, StageContext(plan, look, frozenset(hidden)))
    preset = plan.preset or default_preset()
    models, trimmed = finished_models(models, preset)
    return ComposedPackage(
        plan, package, source, models, dressing, hidden, look, preset, trimmed, meshes
    )


def finished_models(models: list[PolishedModel], preset: Preset) -> tuple[list[PolishedModel], int]:
    """`models` with the preset's LODs and unused textures shrunk, and the bytes saved.

    The textures no drawn mesh samples become one-block stand-ins (`trim_undrawn`).
    """
    trimmed = [(model, *trim_undrawn(with_lods(model.kn5, preset))) for model in models]
    return [replace(m, kn5=kn5) for m, kn5, _ in trimmed], sum(saved for *_, saved in trimmed)


def road_look(plan: BuildPlan, source: PackageSource) -> RoadLook:
    """The plan's road look (the default pack when it has none), with wear maps added if missing."""
    look = plan.look or default_look()
    if look.wear is not None:
        return look
    return worn_look(look, plan.grid, source, WearExtras(plan.markings, plan.loads))


def hidden_meshes(plan: BuildPlan, meshes: list[PhysicsMesh], package: TrackPackage) -> list[str]:
    """Names of the meshes the export hides.

    The road that polished road covers, the edges' and run-off's cover, the marks, and
    the editor's trees when the scatter pack replaces them (`package` holds those) and the
    decor boxes the library props replace.
    """
    covered = set(plan.edges.hidden) if plan.edges else set()
    covered |= set(plan.runoff.hidden) if plan.runoff else set()
    covered |= set(plan.marks.hidden) if plan.marks else set()
    covered |= set(hidden_trees(plan.scatter, package))
    # The drawn boxes of decor items Blender draws with library art (T-273).
    covered |= set(plan.props.replaced_meshes()) if plan.props else set()
    # The road only where polished road covers it: the lap road, or a copy (in `runoff`).
    return sorted(set(covered_road(meshes, grid_cover(plan.grid))) | covered)
