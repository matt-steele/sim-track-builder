# Project context (read this first)

_Last updated: 2026-12-15. Update the Status and Changelog sections whenever things change._

## Goal

A standalone **track authoring tool for Formula Libre**. Always say "Formula Libre", never "AJ" or "AJ's sim".

- Formula Libre is a custom Godot-engine sim that loads **AC1 (Assetto Corsa) content**.
- Exports must also work in **Assetto Corsa itself**.
- The tool is intended to become Formula Libre's official track tool and eventually be released widely to modders.
- Reference: the Mugello track (`mugello.zip` in the project files).

## Architecture (decided)

- Standalone **Godot 4.7** app with a **Rust core** via godot-rust (gdext). Rust crates in `crates/`: `stb-core` (engine-free geometry, meshes, AC1 writers for `.kn5`, `.ai`, `.ini`, DDS), `stb-cli` (`stb-export`). A `stb-godot` gdext crate is the thin bridge (in progress).
- No browser build, no ksEditor or other external tools. LLM use is entirely optional. Procedural generation works offline.
- Workflow Matt wants: start in the **top-down element editor** ported from the legacy web app (VIZ-12), **elevation mode second**, and every edit goes **live through the pipeline**.
- We author our own **track and environment shaders** for Formula Libre to adopt.
- The legacy TypeScript web app (repo root: `src/`, Vite) stays as the reference until milestone M3 reaches parity. Its module map is in the root `README.md`. Saves are `.stbtrack` files (envelope versioned, presets in `presets/tracks/`).

## Key links

This repo is public, so the private links (requirements doc, tracker, architecture decision, dev environment checklist) are kept in the project's private files, not here. Ask Matt if you need them.

- AC1 format notes: [`AC1_FORMAT_NOTES.md`](AC1_FORMAT_NOTES.md). This repo copy is now the source of truth; the project file `notes/ac1-format-notes.md` is the original.
- Generic standards: project file `standards/DEV-STANDARDS.md` (add generically useful practices there, plus a changelog line)
- Crate docs and commands: [`crates/README.md`](../crates/README.md)

Requirement ids (TRK, VIZ, PREF, NFR) come from the requirements doc; cite them in code and PRs.

## Engineering standards

- Unit tests for **every function**. CI enforces 100% function coverage and 90% line coverage (`cargo llvm-cov`); the web side has a 90% gate on `src/core`.
- Comment well: doc comments on every public item (`missing_docs` denied) and step-by-step comments inside functions (NFR-13). Use interfaces/traits at boundaries. **No hard-coded values**: use named constants or config.
- Memory safety: no `unsafe` outside the Godot binding; watch for leaks, especially in Godot-side objects.
- Strict lint: functions under 50 lines, files at most 250 code lines (NFR-11), clippy pedantic, `cargo fmt`. Local gate: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `scripts/check-rust-file-size.sh`.
- Pinned toolchain: Rust 1.97.0 (`rust-toolchain.toml`), Node via `.nvmrc`.
- Small **stacked PRs** titled like `M2 3/8: <what>`, each with "Merge after #N" in the body.
- Do a **bug review before handoff** of a PR.
- **Merge commits** (no squash or rebase); branches auto-delete on merge.
- PR bodies start with the attribution lines required by the project instructions.

## Process

- A separate **on-demand reviewer thread** reviews PRs and merges them in sequence, with Matt's approval.
- **Model casting**: Sonnet 5.5 by default (docs, UI wiring on set patterns, tests against clear specs, CI, setup). Opus 5.5 for core and format work (kn5 and AI writers, Rust/Godot architecture, mesh/terrain generation, live regeneration) and for reviews. **Never Fable.**
- **Machines**: AC testing happens supervised on Matt's own machines, coordinated with him. **Never use any of his machines without asking.** Machine specifics live in the private project files, not in this public repo.
- Test builds: every CI run uploads `stb-export` for Linux, Windows and macOS as artifacts.

## Status (2026-12-15)

- **M2 merged** (PRs #4 to #11): Rust workspace and CI, kn5 reader/writer, oval centreline and ribbon meshes, track kn5 with markers, DDS encoder and procedural textures, AC data files and AI line, whole-track export, `stb-export oval` command.
- The flat oval **drives in AC** in Practice and Race, with grip, grass, timing, map and AI working.
- **Known issues**: Time Attack still crashes; `ai/pit_lane.ai` is not written yet.
- **PR #12** (open): Godot shell with oval sliders. Check the open PR list for anything newer.
- **Next** (check the open PRs and the tracker before starting; numbers change): element geometry and `.stbtrack` loading in Rust, then the Godot top-down editor, then photo tracing and the racing line.

## Open questions

- CI access to Formula Libre's headless AC1 loader (to validate exports automatically).
- Time Attack crash cause and the `pit_lane.ai` format details (the fast lane's trailing 1.2 MB block is also undecoded).

## Changelog

- 2026-12-15: Created the log from the project's state after M2.
- 2026-12-15: Review fixes: removed private links and machine specifics (public repo), dropped guessed PR numbers.
