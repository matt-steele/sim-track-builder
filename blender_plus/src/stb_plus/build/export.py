"""Writing the polished AC package: the editor's files, with the polished kn5 in place.

The output folder is named after the track id, as AC requires, and holds every file
of the source package. Only the models listed in `models.ini` are rewritten (by this
project's kn5 writer); `data/`, `ai/`, `ui/`, `map.png` and the rest are copied byte
for byte. The licence of every style pack the road and edges use goes in `LICENSES/`, and the
Custom Shaders Patch config in `extension/ext_config.ini`. The
written folder is then read back and checked (`output_problems`).
"""

from __future__ import annotations

import shutil
from dataclasses import dataclass, field, replace
from pathlib import Path
from typing import Any

from stb_plus.budgets import budget_problems, budget_report, package_cost
from stb_plus.build.choices import BuildChoices, check_choices, planned, preset_for
from stb_plus.build.export_notes import build_problems, build_warnings, service_note
from stb_plus.build.kn5_marks import KEPT_PREFIX
from stb_plus.build.kn5_road import ROAD_GROUP
from stb_plus.build.output_check import output_problems
from stb_plus.build.package_compose import ComposedPackage, compose_package
from stb_plus.build.plan import BuildPlan
from stb_plus.build.reduce import Reduction
from stb_plus.build.road_look import licence_files, wear_report
from stb_plus.build.terrain_check import terrain_problems, terrain_report
from stb_plus.core import PackageSource, TrackPackage, load_package, open_source, write_kn5
from stb_plus.csp import csp_files
from stb_plus.runoff import LANE, SERVICE, STYLES
from stb_plus.terrain import TerrainSources

MODELS_INI = "models.ini"
"""File an AC track folder may carry; with `<track id>.kn5` it marks an earlier export."""
KN5_SUFFIX = ".kn5"
"""Suffix of the main model, named after the track (and so after its folder)."""
CSP_ALIASES = (
    {
        ROAD_GROUP: "ROAD",
        "polish_kerb_": "KERB",
        "polish_barrier_": "WALL",
        KEPT_PREFIX: "MARKS",
    }
    | {style.prefix: style.surface for style in STYLES}
    | {SERVICE.prefix: "RUNOFF", LANE.prefix: "ROAD"}
)
"""For the CSP config: the polished road's chunks draw road, the edge meshes kerb and wall,
each run-off copy the surface of the physics mesh it draws for, the service roads paved
run-off (asphalt off the track), the lane copies (pit lane, joining roads) road, and the
kept off-road marks are lines."""


@dataclass(frozen=True)
class ExportOptions:
    """How `export_track` runs: whether to replace an earlier export, and the choices."""

    replace: bool = False
    """Remove an earlier export of the track in the output folder first."""
    choices: BuildChoices = field(default_factory=BuildChoices)
    """Region, preset and stages left out (`choices.BuildChoices`)."""
    terrain: TerrainSources | None = None
    """Sources of the terrain beyond the editor's ground; None builds no terrain."""


@dataclass(frozen=True)
class ExportReport:
    """What one export wrote and what its checks found."""

    folder: Path
    files: int
    road_chunks: int
    hidden: list[str] = field(default_factory=list)
    problems: list[str] = field(default_factory=list)
    ao_baked: bool = False
    """Whether the road's diffuse carries baked AO (the Blender build) or neutral white."""
    edge_meshes: int = 0
    """Kerb and barrier meshes added to the kn5."""
    preset: str = ""
    """The preset whose LOD distances (and budgets) the export used."""
    budget: dict[str, Any] = field(default_factory=dict)
    """The package's draw cost against the preset's budgets (`budget_report`)."""
    scatter: dict[str, int] = field(default_factory=dict)
    """Scatter instances placed per kind."""
    props: dict[str, int] = field(default_factory=dict)
    """Trackside props placed per rule."""
    runoff_meshes: int = 0
    """Run-off copies added to the kn5 (paved run-off, gravel and sand)."""
    scatter_pack: dict[str, str] = field(default_factory=dict)
    """The scatter pack the track's region picked, its region and why (empty: none)."""
    service: dict[str, Any] = field(default_factory=dict)
    """The service roads: pieces, meshes and length in metres (empty: none built)."""
    wear: dict[str, Any] = field(default_factory=dict)
    """What drove the road's rubber (`wear_report`; empty for an unworn road)."""
    warnings: list[str] = field(default_factory=list)
    """What the export left as the editor drew it, and why; never a failure."""

    @property
    def passed(self) -> bool:
        """True when the written package passed every output check."""
        return not self.problems

    def as_dict(self) -> dict[str, Any]:
        """The report as JSON-ready values (paths as their folder name only)."""
        return {
            "folder": self.folder.name,
            "files": self.files,
            "roadChunks": self.road_chunks,
            "hidden": self.hidden,
            "aoBaked": self.ao_baked,
            "edgeMeshes": self.edge_meshes,
            "preset": self.preset,
            "budget": self.budget,
            "scatter": self.scatter,
            "props": self.props,
            "runoffMeshes": self.runoff_meshes,
            "scatterPack": self.scatter_pack,
            "serviceRoads": self.service,
            "wear": self.wear,
            "warnings": self.warnings,
            "problems": self.problems,
            "passed": self.passed,
        }


def export_package(
    plan: BuildPlan, package: TrackPackage, source: PackageSource, out_root: Path
) -> ExportReport:
    """Composes the polished package and writes it under `out_root/<track id>/`."""
    return write_package(compose_package(plan, package, source), out_root)


def write_package(composed: ComposedPackage, out_root: Path) -> ExportReport:
    """Writes a composed package under `out_root/<track id>/` and checks it.

    The models are written as `composed` holds them (the scene's, in the Blender
    build). Raises FileExistsError when that folder already exists, so an earlier
    export is never mixed with this one or deleted without a word.
    """
    # Step 1: the kn5 bytes and the added files, before anything is written.
    plan, package, source = composed.plan, composed.package, composed.source
    folder = out_root / package.track_id
    if folder.exists():
        raise FileExistsError(f"{folder} already exists; remove it or pick another folder")
    models, look, preset = composed.models, composed.look, composed.preset
    written = {model.file: write_kn5(model.kn5) for model in models}
    # CSP config is additive (AC1 ignores `extension/`, FR-15); a source CSP file is kept.
    existing = set(source.paths())
    csp = csp_files(package, [m.kn5 for m in models], CSP_ALIASES)
    added = licence_files(look) | composed.dressing
    added |= {p: d for p, d in csp.items() if p not in existing}
    # Step 2: every source file (models swapped for their polished bytes), then the licences.
    for relative in source.paths():
        data = written[relative] if relative in written else source.read(relative)
        _write(folder / relative, data)
    for relative, data in added.items():
        _write(folder / relative, data)
    # Step 3: read the folder back from disk and check it against the source.
    after = load_package(open_source(folder))
    hidden = composed.hidden
    problems = output_problems(
        package, after, frozenset(hidden), added, overridden=composed.overridden
    )
    problems += build_problems(plan, composed.meshes)
    problems += terrain_problems(after, plan.terrain is not None)
    cost = package_cost(after, sum(len(data) for data in written.values()))
    problems += budget_problems(cost, preset)
    budget = budget_report(cost, preset) | size_report(
        written, composed.trimmed, composed.reductions
    )
    sizes = (len(after.files), len(plan.road))
    edges = len(plan.edges.meshes) if plan.edges else 0
    report = ExportReport(
        folder, *sizes, hidden, problems, look.ao is not None, edges, preset.name, budget,
        *dressing_counts(plan),
    )  # fmt: skip
    warnings = build_warnings(plan, composed.meshes, frozenset(hidden))
    return replace(with_dressing_notes(report, plan), wear=wear_report(look), warnings=warnings)


def size_report(
    written: dict[str, bytes], trimmed: int, reductions: tuple[Reduction, ...] = ()
) -> dict[str, Any]:
    """Each kn5's size, the texture bytes the trim saved (T-71) and the cuts made to fit."""
    return {
        "kn5Bytes": {file: len(data) for file, data in written.items()},
        "trimmedTextureBytes": trimmed,
        "reduced": [cut.as_dict() for cut in reductions],
    }


def with_dressing_notes(report: ExportReport, plan: BuildPlan) -> ExportReport:
    """`report` with the run-off copies' count, the scatter pack and the service roads."""
    runoff = len(plan.runoff.hidden) if plan.runoff else 0
    choice = plan.scatter.choice if plan.scatter else None
    pack = choice.summary() if choice else {}
    return replace(report, runoff_meshes=runoff, scatter_pack=pack, service=service_note(plan))


def dressing_counts(plan: BuildPlan) -> tuple[dict[str, int], dict[str, int]]:
    """(scatter instances per kind, props per rule) of the plan; empty when absent."""
    scatter = plan.scatter.counts if plan.scatter else {}
    return scatter, plan.props.placement.counts() if plan.props else {}


def _write(path: Path, data: bytes) -> None:
    """Writes `data` to `path`, making its folders first."""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def remove_earlier_export(out_root: Path, track_id: str, source: Path) -> bool:
    """Deletes `out_root/<track id>/` when it holds an earlier export of that track.

    `source` is the package being exported (folder or zip). Returns True when a
    folder was removed and False when there was none. Raises FileExistsError,
    deleting nothing, when the path is a link, a file, a folder with neither
    `<track id>.kn5` nor `models.ini` in it (not an export, so it may be something
    the person made), or when it is, holds or sits inside `source` (the input).
    """
    # Step 1: nothing there is the usual case.
    folder = out_root / track_id
    if not folder.exists() and not folder.is_symlink():
        return False
    # Step 2: never the input itself, a folder holding it, or one inside it.
    if folder.is_symlink() or not folder.is_dir():
        raise FileExistsError(f"{folder} is not an earlier export of {track_id}; not removing it")
    here, given = folder.resolve(), source.resolve()
    if here == given or here in given.parents or given in here.parents:
        raise FileExistsError(f"{folder} is or holds the source package; not removing it")
    # Step 3: only a folder that looks like an AC track of this id is removed.
    if not ((folder / f"{track_id}{KN5_SUFFIX}").is_file() or (folder / MODELS_INI).is_file()):
        raise FileExistsError(f"{folder} is not an earlier export of {track_id}; not removing it")
    shutil.rmtree(folder)
    return True


def export_track(
    document: dict[str, Any],
    package_path: Path,
    out_root: Path,
    options: ExportOptions | None = None,
) -> dict[str, Any]:
    """Loads, conforms and exports in one call (the `stb-plus export` command).

    Returns a JSON-ready report: the conformance result, the export report and an
    overall `passed`. Nothing is written when the road fails the conformance check.
    With `options.replace`, an earlier export of the track in `out_root` is removed
    first (see `remove_earlier_export`); without it, an existing folder is refused.
    Raises ChoiceError or PresetError for a choice not on offer, before anything is read.
    """
    # Step 1: the choices, the source package and the build plan they ask for.
    options = options or ExportOptions()
    check_choices(options.choices)
    preset_for(document, options.choices)
    source = open_source(package_path)
    package = load_package(source)
    plan = planned(document, package, options.choices, options.terrain)
    conform = plan.conform.summary()
    if not plan.conform.passed:
        return {"conform": conform, "export": None, "passed": False}
    # Step 2: clear an earlier export when asked, then write and check.
    if options.replace:
        remove_earlier_export(out_root, package.track_id, package_path)
    report = export_package(plan, package, source, out_root)
    terrain = terrain_report(plan.terrain, report.problems)
    return {
        "conform": conform,
        "export": report.as_dict(),
        "terrain": terrain,
        "passed": report.passed,
    }
