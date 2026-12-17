# Road wear: real g-loads drive the rubber

**Done when:** The rubber follows the editor's measured per-point g-loads (schema 0.1.4 racingLine) when the document has them, the estimate from the racing line otherwise

**Tickets:** T-113.

**Stack:** not opened yet.

## What changed

## Status

## Next

## Status

- Schema pin 0.1.4; Cholla and Larkspur intermediates replaced with Matt's exports (Cholla's aerialPhoto block removed).
- `wear_loads.racing_loads` reads `racingLine`; `BuildPlan.loads`; `worn_look(..., WearExtras(markings, loads))`; estimate is the fallback.
- Follow-ups from #101 done: streak depth, decisions wording, braking weighted by speed.
- `stb-plus export` on the Cholla fixture runs and passes its checks (2m46s). The rubber was not looked at on the real wear map (textures live inside the kn5).
- The `.stbtrack` and AC zip fixtures are the older exports (STB needed to rebuild).
