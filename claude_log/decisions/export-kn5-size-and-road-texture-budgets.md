# Export: kn5 size and road texture budgets

- **2026-12-20: Budget sizes are measured, kn5 192/256/384 MiB, road wear maps 8/24/64 MiB (Low/Medium/High).** Alternatives: one shared limit; derive from bake side. Why: QA measured 105 to 215 MB kn5 and 43 MB of 4096 px wear maps; each bake side's maps scale by four, and the limits leave room over them. The reducer skips the kn5 size (writing is slow and no cut targets it yet).
