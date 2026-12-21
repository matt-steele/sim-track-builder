# Start, grid and pit boxes: grid box sizes

- **2026-12-20: Box sizes are four flat GridShape fields (slotLengthM, slotWidthM, boxLengthM, boxWidthM) with the old drawn sizes as defaults, and overlaps are refused when the design is checked.** Alternatives: a nested sizes object; clamping the neighbouring spacing instead of refusing. Why: flat fields match the other grid settings and the Grid card; refusing with a sentence keeps the user's own value and tells them what to change. Existing saves read unchanged because the fields default.
