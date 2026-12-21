# Pit lane: box size is checked, not clamped

- **2026-12-19: Box size is range-checked (3 to 15 m long, 2 to 8 m wide) and a row spacing under length + 1 m is refused, not auto-adjusted.** Alternatives: stretch spacing to fit; keep the 0 = no outline setting. Why: the pitch says the card refuses overlap with a sentence; zero was a paint-only switch and the line width already turns painting off. Reverse: widen BOX_LENGTH_RANGE_M and drop the check.
