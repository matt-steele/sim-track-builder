# Dev tooling: Rust tests run in a fraction of the time (T-266)

**Done when:** the stb-core unit tests finish in under a minute on 4 threads, down from 200 s, with no test skipped

**Status:** merged (PR #N, set on merge). Measured: stb-core unit tests 200 s to 34 s (4 threads) with opt-level 1; the 15 s tests only pay the first shared fixture build. Follow-up: ground_material and golden_pit_areas integration tests (about 60 s each before) build their own tracks.

## What exists now

<A few lines a later thread needs: what the feature does, where the code lives
(modules, scripts, tests), and how it is saved or exported.>

## Follow-ups

- <Anything left open, or "None".>
