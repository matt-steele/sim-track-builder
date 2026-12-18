---
name: deliver-slice
description: Batch wrap-up thread only - after a batch merges, build every fixture from main, deliver the zipped AC packages (no pictures unless asked) to the project files, then update the tracker and feature doc for every slice in the batch. Use instead of building, zipping and copying by hand.
---

# Deliver a merged slice

One command does the build, the zip, the naming and the record. Do not
build, zip, rename or copy delivery files by hand: the script's names and record are
what later deliveries compare against.

## 1. Build and deliver (about 4 minutes; run it in the foreground)

```sh
git fetch origin main && git checkout --detach origin/main
scripts/deliver.sh "<Feature>: <outcome>" --to /mnt/project-files/
```

Matt's rule: deliveries are files only, no pictures. Add `--renders` only when he asks
for them (needs EGL: `apt-get install -y libegl1`; adds about 20 minutes).

- `--fixture <name>` picks another fixture from `scripts/deliver.json` (default `cholla`).
  Deliver every fixture listed there, one run each (once per batch, `docs/PROCESS.md`).
- The script refuses when HEAD is not a clean `origin/main`; `--allow-branch` only for a
  preview before merge, and say so in the report.
- It prints `ok build` (and `ok preview` with `--renders`), the delivery folder, two summary lines and the files.
  On `FAIL` it prints the log's tail; the full log is in `out/deliver/<fixture>/`.

The folder `/mnt/project-files/<slice slug>/` then holds:

| File | What |
| --- | --- |
| `<track>_ac_main_<sha7>.zip` | The AC package, one top folder, as AC installers expect |
| `<track>_<view>_main_<sha7>.png` | Only with `--renders`: aerial and five chase views (EEVEE preview of the kn5) |
| `<track>_report_main_<sha7>.json` | The build report |
| `delivery-<fixture>.md` / `.json` | Numbers, file hashes, and what changed since the last delivery of that fixture |

## 2. Report

Read `delivery-<fixture>.md` (not the build report) and attach the zip (and pictures, if rendered) with
`post_message` `attached_outputs`. Lead with the outcome; quote the "Changed since"
lines when there are any, and explain any that are not what the slice intended.

## 3. Tracker (Google Sheet, tab `Tasks`)

Columns: A ID, B Title, C Milestone, D Slice, E Requirements, F Status, G Queue, H Next,
I Waiting on, J PR, K Owner, L Notes, M Updated.

1. Read only column A (`Tasks!A1:A300`) and find each ticket's row by its id. Never guess
   a row number or reuse an id.
2. Write single cells by column letter: F `Done`, J the PR numbers (`#84, #85`), L one
   sentence (`Merged <d Mon>. <what it does>.`), M today's date (`YYYY-MM-DD`).
3. New ticket (follow-up): id = highest `T-n` plus one, written into the first empty row
   after the last id (check that row is empty first), never appended.
4. Read the written row back and check it.

## 4. Feature doc (Google Doc)

Update only the section of the feature the slice belongs to: what now exists, the
requirement IDs it meets, and follow-ups with their ticket ids. Keep it short.

## 5. Wrap up

Update the batch's slice notes (`log/slices/<slug>.md`) with the delivered numbers in one
docs PR from a fresh branch if anything changed. Resolve the thread once that PR is
merged and the delivery is posted.
