<!-- Title: <Feature>: <outcome> (N/M): <what> -->

**Done when:** <!-- the slice's one-line done-when (first PR of a stack) -->

Merge after: <!-- #N, or "nothing" -->

## What and why

## How to try it

## Definition of done

- [ ] Changes the picture (tick only if the visual check should report differences from the base build and pass; editing the body does not rerun CI, so push after ticking, and the reviewer looks at the uploaded diffs)
- [ ] Linked to a requirement or brief goal and a tracker task
- [ ] Unit tests added or updated; `scripts/check-all.sh` passes and CI is green
- [ ] Every new function has a doc comment and step comments
- [ ] Code sits in the right category and uses others only through their entry point
- [ ] No hard-coded values; no new leaks
- [ ] Physics meshes untouched; no schema edits (CLAUDE.md hard rules 2 and 3)
- [ ] Self-review for bugs done and findings fixed
- [ ] Docs, slice note and docs/decisions/ updated as needed
