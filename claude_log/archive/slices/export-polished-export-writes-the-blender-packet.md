# Export: polished export writes the Blender packet (TP-142)

**Done when:** Confirming File > Polished export writes the Blender packet into the chosen folder and reports where, or why it failed

**Status:** in progress (stacked on #470)

## What exists now

- `godot/ui/shell/polish_packet_runner.gd` replaces the stand-in runner in `main.gd`. `run(request)` calls the session's `start_blender_export(request.folder, track id)` (the same background export as Export to > Blender Toolkit), polls it, and sends `finished(ok, message)`. On success `packet_folder` holds `<folder>/<id>_blender/` for the next stage. `main.on_polish_finished` shows the result in the status card.
- Tests: `test_polish_packet_runner.gd` (stub session), `test_main.gd`.

## Pipeline order (Matt, 18 Dec)

editor export run, writes the Blender packet; CLI Blender picks the packet up and runs with the options, writing the ground-truth files; Blender then writes the kn5 and/or the Godot data; the Godot CLI picks that data up (the .stbg tool). So the stages after this one are: TP-143 headless Blender on `packet_folder`; TP-144 Blender writes the kn5 package; TP-145 Blender writes the Godot data and the Godot CLI tool writes .stbg; TP-146 fallback and errors. Each extends `run` in the packet runner (or a runner chain) behind the same `finished` signal.

## Follow-ups

- Progress beyond "done or failed" (a running indicator) comes with TP-146.
- Packet is not yet checked for Blender being installed (TP-143).

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
