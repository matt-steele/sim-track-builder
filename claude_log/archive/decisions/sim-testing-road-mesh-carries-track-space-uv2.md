# Sim testing: road mesh carries track-space UV2

- **2026-12-21: Fix the layer texel order in Rust: TrackLayer::to_r8 now writes row by row.** Alternatives: swap width and height in the GDScript image, or transpose in the adapter. Why: the Texels type already says row by row and cells are stored column by column, so STBG-26 uploaded scrambled data (the first frame showed rubber as stripes); one fix at the source keeps every consumer right.
- **2026-12-21: One PR for STBG-27 and STBG-28, a commit each.** Alternatives: two stacked PRs. Why: this session may push only its own branch, and the flow says such a session opens one PR with one commit per step.
