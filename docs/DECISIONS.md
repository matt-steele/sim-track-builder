# Decisions

Reversible choices: date, choice, alternatives, why, and what would make us revisit it.

Each slice keeps its own file, `docs/decisions/<slice-slug>.md`, so slices that run in
parallel never edit the same file. Write them with `scripts/slice.sh decision "<Feature>: <outcome>" "<choice>.** <alternatives, why>"`;
list them with `scripts/slice.sh decisions` and search with `scripts/context.sh <word>`.
Do not add entries here.
