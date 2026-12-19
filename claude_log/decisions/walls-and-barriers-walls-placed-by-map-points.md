# Walls and barriers: walls placed by map points

- **2026-12-19: Free walls are their own list: a `FreeWall` (saved as `freeWalls`; world x/z points, kind, height) rather than extra fields on `Wall`.** Alternatives: an optional `path` on `Wall`. Why: a free wall has no station, side, gap or fit check, so none of the `Wall` code (reverse, element removal, fit errors) applies and `Wall` stays unchanged.
- **2026-12-19: Free walls are not in the Blender intermediate JSON in this slice; the kn5 carries them.** Alternatives: schema 0.1.5 with a `freeWalls` list. Why: a published schema is never edited, so it is its own change; follow-up.
