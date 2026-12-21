# Godot generated files in git

Choices made on 2026-12-15 (reviewer flag: Godot commits generated `.uid` and `.png.import` files).

| Date | Choice | Alternatives | Why |
|---|---|---|---|
| 2026-12-15 | Keep committing `*.uid` files. | Ignore them in `.gitignore`. | Godot 4.4 and later store each script's and shader's UID in a `.uid` file beside it, and scenes and resources refer to them as `uid://`. Godot's own version control guide says to commit them; ignoring them makes every clone mint new UIDs and breaks or rewrites references. |
| 2026-12-15 | Add `godot/tests/golden/.gdignore` and remove the 9 `*.png.import` files there. | Ignore `*.import` repo-wide; keep them. | The goldens are read as plain files (`Image.load_from_file`) by the visual checks, never as resources, so importing them only adds files and editor work. A repo-wide ignore would be wrong for real imported assets, whose `.import` files Godot also says to commit. |
