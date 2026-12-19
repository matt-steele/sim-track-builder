# Export: Blender status strip and one-click download

- **2026-12-19: Ask before downloading Blender, never inside a run.** Alternatives: keep the automatic first-run download. Why: Matt approved 'ask first' (19 Dec); the strip shows the button and size before any run, so a run never stalls on a large fetch.
- **2026-12-19: A wrong series set by STB_BLENDER offers no install button, only advice to repoint or unset it.** Alternatives: install beside it and override the variable (the mockup's wording). Why: an explicit variable always wins in the finder, so installing could not change the outcome.
- **2026-12-19: The editor's downloaded Blender is found before system installs.** Alternatives: leave the order. Why: it is the pinned, known-good build, and 'Install beside it' for a wrong system Blender only works if it wins.
- **2026-12-19: Run blender --version once per program when the dialog opens, blocking, for a Blender the editor did not install.** Alternatives: a worker thread. Why: about a second once, then cached; the editor's own install is trusted at its pin. An unreadable version counts as ready; the build script still refuses a wrong series.
