# Track layout: trace a circuit from the photo (T-147)

**Done when:** Clicking along the road on the background photo and pressing Fit builds a closed layout of straights and corners (radii above 70 m allowed) that stays within a few metres of the clicks on the Laguna Seca reference.

**Status:** in progress

## What exists now

- **Radius past 70 m (1/4):** a corner's radius may be typed past the slider's fast end, up
  to `MAX_CORNER_RADIUS_M` (2,000 m). It is saved as a tightness below 0: the line from the
  medium to the fast anchor carries on (`layout::defaults`). Old saves load unchanged.

## Follow-ups

- None yet.
