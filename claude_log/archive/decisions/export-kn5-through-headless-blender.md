# Export: kn5 through headless Blender

- **2026-12-18: Progress through a file: the editor follows Blender through a progress file the build script appends to (--progress), started with OS.create_process.** Alternatives: read the process pipes (blocks without a thread). Why: polling a file never blocks, and the last line (DONE or FAILED) tells a crash from an ending.
- **2026-12-18: One build writes both outputs: TP-143 and TP-144 share one Blender run, which writes the .blend, its report and the kn5 package.** Alternatives: a second kn5-only run. Why: the kn5 is exported from the reopened .blend, so a second run would redo the work.
- **2026-12-18: Finding Blender: STB_BLENDER, then usual install places; blender_plus/ from STB_BLENDER_PLUS, the repo root or the program folder.** Alternatives: a Preferences field. Why: keeps this slice small; a preference is a follow-up.
