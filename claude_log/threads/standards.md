# Standards and handoff log thread handoff

**Updated:** 2026-12-18 21:00 UTC
**Standing thread id:** cmsg_012UuTZcWJZ8Ekj6SpU5ZueVGRtiXmdDmojKfeaV7X5G3U

## Standing instructions

Keep the dev bible (`/mnt/project-files/standards/DEV-STANDARDS.md`: generic lessons only, plus a changelog line) and `claude_log/` (project state, decisions, status, changelog) current. A scheduled task (id `trig_01SFxYzdimQZrDhscyh8J3Fv`) fires at 12:00 and 20:00 Pacific and wakes this thread; it commits and opens a PR only if something changed, then messages the reviewer "CODE REVIEW AND MERGE". Dev threads log their own slices, so most runs find nothing to do.

## Current state

- Last full review 2026-12-18 21:00 UTC (Matt asked for requirements, tracker and living docs to be checked; Track Polish merged into this repo as `blender_plus/`, PRs #462 and #463). Earlier: 2026-12-16 16:30 UTC. Merged by this thread: #144, #185, #289, and the dev-bible rename PR (see below).
- Dev bible has "Cycling long-running threads" and the cost lesson (cache reads were ~97% of tokens).
- Task ids are never reused; every thread ends resolved except the standing ones.

## Decisions and open questions

- The standards file keeps its path `DEV-STANDARDS.md`; only its name in prose is "dev bible".
- The scheduled task fires into the thread that created it. When this thread is cycled, recreate or retarget the scheduled task to the new thread.

- **Two copies of the dev bible exist**: this master (`/mnt/project-files/standards/DEV-STANDARDS.md`) and `blender_plus/docs/DEV-STANDARDS.md`, the former Track Polish repository's copy (it kept its own changelog). On 2026-12-18 the master took in everything generic the copy had gained. The copy still holds Track Polish specifics and different numbers (`blender_plus/docs/PROCESS.md` owns those). Each review: diff the two (`scripts` are not needed; compare normalised bullet lines) and fold new generic bullets into the master. Open question for Matt: replace the copy with a pointer to the master?
- The reviewer is the thread titled "CODE REVIEW AND MERGE" with the latest creation time (they cycle often); ask `list_threads` rather than trusting an id in an older note.

## Next steps

1. Read this note, then the dev bible changelog and `git log` on main since the last review.
2. Add generic lessons to the dev bible; update `claude_log` only where dev threads haven't.
3. Retarget the scheduled task to the new thread.
