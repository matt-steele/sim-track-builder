# Process: parallel-safe repo and CI

**Done when:** slices merge without conflicts on shared files, and main CI runs are never cancelled

**Tickets:** none (from `reports/dev-efficiency-review.md`, recommendations 1 to 6 and 10).

**Stack:** (1/3) decisions files, layout from docstrings, main CI group, LF endings,
files-only deliveries, process docs; (2/3) self-registering kn5 model stages;
(3/3) visual check against the base build.

## What changed

- 1/3: `docs/decisions/<slice-slug>.md`, one file per slice (37 migrated);
  `python -m stb_plus.chores layout` prints the source table; every `main` run has its
  own concurrency group; `* text=auto eol=lf` and a printed-path lint; `deliver.sh`
  draws pictures only with `--renders`; PROCESS and DEV-STANDARDS updated (cap of 4,
  Sonnet casting, one delivery per batch, reviewer cycling by context size).
- 2/3: kn5 model stages (`build/stage_<name>.py`, registered with `@model_stage` in
  `build/stages.py`); `export.py` no longer lists them.

## Status

Open. Not done from the review: `plan.py`'s dataclass fields, the re-export list in
`build/__init__.py` and `blender/pipeline.py`'s check calls are still hand-edited
(see Next).

## Next

- Same pattern for the Blender checks (`missing(plan)` per module) and the plan's
  stage fields, in a slice that can run the Blender job.
- Review recommendations 7 to 9, 11 to 14 (tracker writer, handoff outside the repo,
  review comment on merge, network hosts, size gate, pruning) are process or Matt's calls.
