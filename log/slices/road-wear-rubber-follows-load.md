# Road wear: rubber follows load

**Done when:** Rubber is one outside-wheel strip in corners (narrower at higher load), a brake-point gradient in braking zones, a broad band on straights, from a pluggable g-load field estimated from the racing line

**Tickets:** T-113.

**Stack:** #101 (1/1).

## What changed


- Rubber rewritten in `wear_layers.rubber`; `wear_loads.py` adds the pluggable `LoadField`/`Drive` and the braking-point blur.
- Ticket T-113 (wrap-up thread registers): authoring tool exports per-point signed lateral and longitudinal g and speed by lap distance; build a `LoadField` from it and pass `Drive(line, loads)` to `road_wear` (wire into `worn_look` when the package carries the file).
- Not done: no real-package render yet (visual checked on a synthetic straight, braking zone, corner, exit).

## Next

Check a real Cholla and Larkspur render (CI output check, budget gates, bridges, pit lane) after merge; wire the T-113 export into `worn_look`.
