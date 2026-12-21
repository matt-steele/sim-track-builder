# Editor: user guide from install to export (T-286)

**Done when:** a guide in the repo covers every editor card and export option, and a new user can go from install to an exported track

**Status:** merged (PR to be numbered): write "merged" in the slice's last PR, so no docs PR follows the merge

## What exists now

`docs/user-guide/`: `README.md` (install, window tour, first track to export), `tools.md`
(every tool card, built from the labels in `godot/ui/*_panel.gd` and `*_inspector.gd`) and
`export.md` (the Export dialog, presets, Blender, Performance, Track details). It is linked
from `docs/TESTING-THE-APP.md`. Written from the code's labels without running the app, so a
tester should skim it against the real UI.

## Follow-ups

- Add screenshots (none are committed, per repo rules, so the guide is text only).
- Keep it current: when a card gains a field, add it to `tools.md`.
- Check the guide against a running build; unverified wording is mostly in Decor, Pit lane and Terrain.
