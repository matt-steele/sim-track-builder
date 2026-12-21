# Dev tooling: installers build on every push to main

- **2026-12-21: Release workflow also runs on push to main (dry run, artifacts kept 14 days).** Alternatives: tags and manual runs only (no installer from main); nightly schedule. Why: the done-when says CI builds from main; the build is already a tested dry run, publish stays tag-only, and the coordinator approved it while Matt was away.
