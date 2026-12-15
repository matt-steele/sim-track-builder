# Track id decisions (T-069)

Reversible choices made while enforcing AC's track id rule, for Matt's review. Kept in its own file so parallel threads don't conflict in `DECISIONS.md`.

## 2026-12-15: one naming rule, enforced on export (Track id 1/3 to 3/3)

- **Export refuses a bad id instead of quietly fixing it.** The scene build, which both `stb-export` and the app go through, checks the track id against the AC track guide's rule (a-z, 0-9 and _, at most 32 characters) and fails with what is wrong and the id to use instead (`try "my_track"`). Why: the id is the folder name and the `.kn5` name, so silently renaming would write a folder the user didn't ask for and leave the old one in `content/tracks`. Alternative: normalise and export with a note. Reverse: `scene/validate.rs`.
- **One rule in `stb-core::naming`** (`NameRule` with `TRACK_ID` and `LAYOUT_NAME`, 15 characters, ready for multi-layout export in T-048). The exporter, `stb-validate` and the app's Export card all call it, so the 32-character limit is no longer written in two places.
- **`stb-validate` keeps it a warning**, now with the suggested id. Why: the validator also reads third-party tracks, and AC may still load a folder that breaks the guide's rule.
- **Suggestions**: lowercase, any other character becomes `_`, runs of `_` merge, `_` is trimmed from both ends, then the text is cut to the limit (and trimmed again); `my_track` when nothing is left. A name that already follows the rule is kept exactly, even with doubled underscores. Non-ASCII letters become `_` (`Brünnchen` gives `br_nnchen`) rather than being transliterated, to avoid a lookup table for one hint.
- **The Export card checks as you type**: a warning-coloured hint, a `Use "<id>"` button, and Export greyed out until the id is fixed. The field doesn't cap its length, so a pasted long name is flagged rather than cut without notice.
- **A remembered id from before the rule is kept and flagged**, not changed silently, so the user sees why their usual id no longer works.
- **Texture names keep the older, looser check** (`is_plain_name`): they are names inside the `.kn5`, not folders, and AC's folder rule doesn't apply.
- **The default id comes from the extension** (`DEFAULT_TRACK_ID`), removing the copy in GDScript (NFR-18). The CLI's defaults (`stb_oval`, `stb_layout`) already followed the rule and stay.
