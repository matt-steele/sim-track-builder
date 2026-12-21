<!-- Keep the two attribution lines from the project instructions as the first lines of this body. -->

**Done when:** <!-- First PR of a slice: the slice's one-line acceptance criterion. Later PRs: repeat it or delete this line. -->

<!-- Title: "<Feature>: <outcome> (N/M): <what this PR does>", e.g. "Pit lane: reverse direction (2/3): turn the pit lane round". Stacked PR? Say "Merge after #N." here. -->

## Requirements

<!-- Every requirement id this PR covers and its tracker task, e.g. "TRK-1, TRK-4 (T-013)". -->

## What changed

<!-- A few sentences on what this PR does and why. Link the slice's decisions file in claude_log/archive/decisions/. -->

## How to check it

<!-- What a reviewer can run or look at: a command, a test name, a screenshot, a CI artifact. -->

## Definition of done

- [ ] `scripts/check-all.sh` passes locally (it adds the Godot and web gates when their files changed).
- [ ] Every new function has a unit test (Rust, GDScript and shell alike) and a doc comment; bodies are commented step by step (NFR-10, NFR-13).
- [ ] No hard-coded values: named constants or config; UI values come from the core (NFR-18).
- [ ] Bug review done on the diff before handoff; no leaks (freed Godot objects, closed files, cleaned temp files).
- [ ] Changes the picture: tick this when the editor or an exported track should look different. The visual check then reports the differences (as diffs in the `visual-checks` artifact) and passes; re-run the job after ticking. Leave it unticked otherwise.
- [ ] The slice's note in `claude_log/archive/slices/` is current, and decisions are in its `claude_log/archive/decisions/<slug>.md`.
