# Dev tooling: Rust tests run in a fraction of the time

- **2026-12-19: Set opt-level = 1 in [profile.dev] (used by tests).** Alternatives: more fixture sharing (already via OnceLock; the 15 s tests only pay the first build); opt-level 2/3 (slower compile); nextest (extra tool). Why: debug-mode exports dominate test time; level 1 cut stb-core tests 200 s to 34 s.
