# G-load lookup: safe at bridges and hairpins

**Done when:** Each road row reads the g-load of the right part of the lap at bridges, crossovers and hairpins, and tests prove plan and export pass measured loads through.

**Tickets:** T-125.

**Stack:** not opened yet.

## What changed

## Status

## Next

## Notes (T-125)

Follow-ups from the review of PR #104 (T-113): lookup tie-break (3D plus lap place), tests that plan and export pass measured loads through, even-window smoothing shift, braking weighting kept on both paths (see decisions). Touches only the road-wear stage and its tests plus new tests in `test_build_plan.py` and `test_build_export_loads.py`; no changes to `plan.py` or `export.py`.
