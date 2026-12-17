# Process: parallel-safe repo and CI

- **2026-12-17: decisions are one file per slice, and the layout table is printed, not kept.** docs/DECISIONS.md is now a pointer and CLAUDE.md lists only non-source folders; `scripts/slice.sh decisions` and `python -m stb_plus.chores layout` print the index. Alternative: a generated index file (itself a shared file, so it would conflict) or merge=union (GitHub's merge check ignores it). Revisit if slice names drift from old headings: the 37 migrated files keep their old heading slugs.
- **2026-12-17: deliveries skip pictures by default; `--renders` opts in.** Matt's rule (2026-12-17): release the files only. Software rendering took 20+ minutes per fixture. Alternative: fewer or smaller views (Matt chose none).
- **2026-12-17: LF line endings everywhere except .bat/.cmd.** `* text=auto eol=lf` plus a printed-path lint (as_posix) in chores/ and scripts/, from the Windows CI failures. Alternative: fix each failure as it appears.
