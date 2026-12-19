# Export: upgrade safety (Godot canary, format migrations) (STBG-20)

**Done when:** a non-blocking weekly CI canary runs the runtime add-on on the newest Godot beta or rc, and the runtime upgrades any older minor .stbg manifest to the current one through a tested migration chain

**Status:** in review (one PR)

## What exists now

- Canary: `.github/workflows/godot-canary.yml` (weekly and by hand, `continue-on-error`, never a required check). `scripts/godot-canary-tag.sh` picks the newest beta/rc/dev newer than the pinned runtime Godot, `scripts/fetch-godot-canary.sh` downloads it checked against that release's `SHA512-SUMS.txt`, then the runtime suite runs on it. Helpers: `scripts/lib/canary.sh`, tests `scripts/tests/test-canary-lib.sh`.
- Migrations: `godot/addons/stbg_runtime/loader/manifest_migrations.gd` upgrades an older minor manifest one step at a time; `package_reader.gd` calls it after the compatibility check. Add a `_from_0_N` step with each new minor version. Tests: `godot/tests/unit/test_manifest_migrations.gd`.
- Decision: `claude_log/decisions/export-canary-resolves-its-own-tag.md`.

## Follow-ups

- The canary has not run on a real beta yet (none newer than 4.8 existed when written); read its first run summary.
