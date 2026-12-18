# Road wear: real g-loads drive the rubber

**Done when:** The rubber follows the editor's measured per-point g-loads (schema 0.1.4 racingLine) when the document has them, the estimate from the racing line otherwise

**Tickets:** T-113.

**Stack:** #104 (1/1).

## What changed

- Schema pin 0.1.4; Cholla and Larkspur intermediates replaced with Matt's exports. Both are byte for byte, Cholla's `aerialPhoto` metadata block included (Matt: transient inputs may be used, never committed; the image stays out of the repo).
- `wear_loads.racing_loads` reads `racingLine` (smoothed over 30 m, positions kept); `BuildPlan.loads`; `worn_look(..., WearExtras(markings, loads))`. Rows read the nearest line point by position, not by distance; the estimate is the fallback.
- Follow-ups from #101 done: streak depth, decisions wording, braking weighted by speed.

## Status

- `stb-plus export` on the Cholla fixture runs and passes its checks. The rubber was not looked at on the real wear map (textures live inside the kn5).
- The `.stbtrack` and AC zip fixtures are the older exports (STB needed to rebuild); `PIN.json` records both commits.

## Next

Look at the rubber on a real Cholla and Larkspur render; rebuild the other fixtures from STB.
