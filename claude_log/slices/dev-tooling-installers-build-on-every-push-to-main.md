# Dev tooling: installers build on every push to main (T-285)

**Done when:** CI builds a Windows and a Linux installer from main, and the install steps are documented and linked from docs/user-guide/

**Status:** merged (this PR)

## What exists now

`.github/workflows/release.yml` builds, checks and installs the Windows setup .exe, Linux AppImage and
macOS .dmg on tags, on release-script PRs, on manual runs and now on every push to main. Non-tag builds
are versioned `<version>-dev.<sha>`, kept 14 days as run artifacts and never published. Install steps:
`docs/TESTING-THE-APP.md`, linked from `docs/user-guide/README.md`. Build notes: `docs/RELEASING.md`.
Installers are unsigned; no secrets are used.

## Follow-ups

- Matt to try an installer on a fresh Windows and Linux machine.
