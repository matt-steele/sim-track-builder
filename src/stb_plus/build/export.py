"""Writing the polished AC package: the editor's files, with the polished kn5 in place.

The output folder is named after the track id, as AC requires, and holds every file
of the source package. Only the models listed in `models.ini` are rewritten (by this
project's kn5 writer); `data/`, `ai/`, `ui/`, `map.png` and the rest are copied byte
for byte. The written folder is then read back and checked (`output_problems`).
"""

from __future__ import annotations

from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

from stb_plus.build.kn5_export import polished_models, replaced_meshes
from stb_plus.build.output_check import output_problems
from stb_plus.build.physics import physics_meshes
from stb_plus.build.plan import BuildPlan, prepare
from stb_plus.core import PackageSource, TrackPackage, load_package, open_source, write_kn5


@dataclass(frozen=True)
class ExportReport:
    """What one export wrote and what its checks found."""

    folder: Path
    files: int
    road_chunks: int
    hidden: list[str] = field(default_factory=list)
    problems: list[str] = field(default_factory=list)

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
            "problems": self.problems,
            "passed": self.passed,
        }


def export_package(
    plan: BuildPlan, package: TrackPackage, source: PackageSource, out_root: Path
) -> ExportReport:
    """Writes the polished package under `out_root/<track id>/` and checks it.

    Raises FileExistsError when that folder already exists, so an earlier export is
    never mixed with this one or deleted without a word.
    """
    # Step 1: the polished kn5 files, built and encoded before anything is written.
    folder = out_root / package.track_id
    if folder.exists():
        raise FileExistsError(f"{folder} already exists; remove it or pick another folder")
    meshes = physics_meshes(package)
    hidden = sorted(m.node.name for m in replaced_meshes(meshes))
    models = polished_models({m.file: m.kn5 for m in package.models}, meshes, plan.grid)
    written = {model.file: write_kn5(model.kn5) for model in models}
    # Step 2: every source file, with the models swapped for their polished bytes.
    for relative in source.paths():
        target = folder / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        data = written[relative] if relative in written else source.read(relative)
        target.write_bytes(data)
    # Step 3: read the folder back and check it against the source.
    after = load_package(open_source(folder))
    problems = output_problems(package, after, frozenset(hidden))
    chunks = len(plan.road)
    return ExportReport(folder, len(after.files), chunks, hidden, problems)


def export_track(document: dict[str, Any], package_path: Path, out_root: Path) -> dict[str, Any]:
    """Loads, conforms and exports in one call (the `stb-plus export` command).

    Returns a JSON-ready report: the conformance result, the export report and an
    overall `passed`. Nothing is written when the road fails the conformance check.
    """
    # Step 1: the source package and the build plan.
    source = open_source(package_path)
    package = load_package(source)
    plan = prepare(document, package)
    conform = {"afterMaxM": plan.conform.after_max_m, "passed": plan.conform.passed}
    if not plan.conform.passed:
        return {"conform": conform, "export": None, "passed": False}
    # Step 2: write and check.
    report = export_package(plan, package, source, out_root)
    return {"conform": conform, "export": report.as_dict(), "passed": report.passed}
