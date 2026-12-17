# Visual check goldens

One folder per fixture (`cholla_ridge/`), one PNG per view (`aerial.png`, `chase_1.png`,
`chase_2.png`), drawn by `stb_plus.blender.snapshot` with flat colours, no AA, 640x360.

Goldens are made on CI's runner only, never on a developer's machine:

1. `scripts/goldens.sh request <pr>` starts the "Visual goldens" workflow for the PR.
2. A few minutes later, `scripts/goldens.sh adopt <pr>` copies the pictures it pushed to
   `goldens/pr-<pr>` into this folder.
3. Look at every picture, then commit and push them with the change that needs them.

The CI job "Blender build (Linux)" compares fresh pictures with these and uploads the
pictures and diffs as the `visual-check` artifact. It also renders `control_aerial.png`
(the road hidden), which must fail; if it passes, the check is blind and CI fails.
