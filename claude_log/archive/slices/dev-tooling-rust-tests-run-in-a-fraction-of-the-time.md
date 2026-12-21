# Dev tooling: Rust tests run in a fraction of the time (T-266)

**Done when:** the stb-core unit tests finish in under a minute on 4 threads, down from 200 s, with no test skipped

**Status:** merged (PR #510)

## What exists now

`[profile.dev]` in the root `Cargo.toml` sets `opt-level = 1`, which tests use. Overflow checks and debug assertions stay on. Measured on 4 threads: stb-core unit tests 200 s to 34 s (2925 pass); `cargo test --workspace` passes. The tests that look 15 s slow only pay the first build of a shared `OnceLock` fixture in `export/intermediate/test_support.rs`, so more sharing there gains little.

## Follow-ups

- The `ground_material` and `golden_pit_areas` integration tests took about 60 s each before this change and build their own tracks; re-time them and share fixtures if still slow.
- Watch the coverage job: llvm-cov builds with the dev profile and inlining could change which functions count as covered.
