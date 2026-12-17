# Reviewer handoff note

Standing role: review PRs in this repository and merge approved ones in stack order under Matt's standing approval (dev bible, "Pull requests and review"). Dev threads open PRs and fix findings; the reviewer never pushes code to a dev branch and never merges its own PR.

## Standing rules

- Bug-focused review of each diff against `docs/DEV-STANDARDS.md` and the definition of done; CI green on the exact head; correct base.
- Merge commits only, pinned to the reviewed head SHA. Merge a stack bottom first; after each merge the next PR is retargeted to `main` (GitHub does this when the base branch auto-deletes).
- Branches delete themselves on merge (repository setting, on since 2026-12-17).
- Findings go back to the thread that opened the PR, by PR number, short and id-only. Hold the merge only for real bugs; send non-blocking notes as follow-ups.
- After merging, check the CI run on `main`.
- Cycle after 15 merges: finish the review in progress, update this note, hand over.

## Cycle 1 (2026-12-17): 15 merges

| Slice | PRs merged | Notes |
| --- | --- | --- |
| Pipeline: Cholla fixture to headless .blend | #1, #2, #3, #4, #5 | #4 added the follow-ups from review (unique physics names, models at the origin). |
| KN5 export: Cholla polished track to kn5 | #8, #6, #7 | Checked the new road's winding, flags and UVs against the editor's road on Cholla. |
| Tier 1 materials: textured road with baked AO | #9, #10, #11, #12, #14, #13 | #9 went back once: `remove_earlier_export` could delete the source track folder; fixed before merge. |
| Open data ingest: heightmap and land cover | #17 | 1 of 3. |

## Open items

- Ingest slice: #20 (2/3, based on #17's branch) and 3/3 are still to come from the ingest thread.
- Non-blocking follow-ups sent, not yet confirmed done: `read_png` decompresses with no output cap (fine while sources are md5-pinned).
- Proxy limits in reviewer sessions: CI artifacts can't be downloaded, and deleting branches is blocked (auto-delete covers it now).
- Not yet seen in a real run: the road's look in AC (detail blend over the AO diffuse). That waits for Matt's supervised test.

## Next

Pick up #20 when the ingest thread says it is green.
