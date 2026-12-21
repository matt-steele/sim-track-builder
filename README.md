# Sim Track Builder

A web tool for building physically accurate track layouts top-down, from straights, corners and chicanes, as the foundation for 3D tracks for the Formula Libre simulator.

The plan:

1. **2D layout (today).** Build the track from elements with real dimensions: lengths, widths, radii, degrees of turn, chicanes, closed loops, rotation, and a background photo or plan to trace over. In **Line** mode, place the racing line's entry, apex and exit points; Assetto Corsa's AI line (`ai/fast_lane.ai`) will be written from it. AC needs that line for AI opponents and its driving aids, not for solo driving.
2. **3D surface.** Elevation, camber and banking, and surface attributes, on top of the 2D layout. The sampled geometry already carries slope, a cross-slope profile across the width, vertical curvature and grip per sample, all flat or neutral for now.
3. **Export.** Write the track out in the AC1 format that Formula Libre loads (the original Assetto Corsa track format that most track mods use).
4. **Environment.** Generate the landscaping, sky and surroundings.

It is a static React + Vite + TypeScript app with no backend. It installs as a PWA and works offline after the first visit.

## Desktop app (in progress)

New to the code? Start with the [codebase guide](docs/CODEBASE.md): build and test, module map, data formats, export order and CI gates.

The tool is moving to a standalone Godot 4.8 app with a Rust core. The Rust crates live in [`crates/`](crates/README.md); this web app stays as the reference until milestone M3 reaches parity.

## Where it came from

This codebase was spun off from [Racing Line Simulator](https://github.com/matt-steele/racing-line-simulator) at commit `5cffee8` (Dec 14, 2026), and its racing line point placement was ported over later that day. The two codebases are now independent copies; a fix in one does not reach the other.

## Module map

The code is split by category (NFR-11). Each category has one entry point (`index.ts`) and one typed contract (`contract.ts`). Code in another category imports only the entry point, through its alias, so any implementation can be swapped without touching its callers (NFR-12). Lint enforces both rules.

| Folder | Alias | What lives here | Contract |
| --- | --- | --- | --- |
| `src/core/units` | `@core/units` | SI unit types and angle helpers | (shared types) |
| `src/core/contract` | `@core/contract` | The one contract every computed component implements | `CoreComponent<Input, Output>` |
| `src/core/line` | `@core/line` | Track geometry and the user's moved or added points in; the racing line through them out, plus the AI line (points with distances to each track edge) that `fast_lane.ai` is written from (LINE) | `LineGenerator` |
| `src/core/geometry` | `@core/geometry` | Track spec (or raw samples) in; sampled centreline with slope, cross-slope profile, vertical curvature and grip per sample, edges, corners, closed loops and rotation out (TRK) | `TrackGeometryBuilder` |
| `src/render` | `@render` | SVG drawing layers for the track view, and the one projection every tap, drag and on-map button converts through (VIZ, VIZ-9) | `LayerProps<Data>`, `Projection` |
| `src/ui` | `@ui` | Editor controls and panels | `ControlProps<Value>` |
| `src/storage` | `@storage` | The one storage interface every save goes through, the versioned save format, the on-device implementation, and stored images such as background photos, referenced from saves by asset id (PREF-2, PREF-8, TRK-9, TRK-13) | `ScenarioStorage` |
| `src/state` | `@state` | The single serializable scenario store (track, selection, units, background) with undo, and the hook that derives geometry | `ScenarioState` |

Rules of the road:

- `src/core` is pure TypeScript: no React, DOM, rendering, UI or state imports (NFR-10). All units inside it are SI.
- Taps, drags, hit tests and on-map buttons convert between screen and track positions only through a `Projection` (VIZ-9), never through the 2D view transform, so a 3D camera can replace the top-down view. Every projection passes `describeProjectionContract`.
- Saves go only through a `ScenarioStorage` (PREF-8), never straight to local storage, so cloud saves can be added later. Every storage passes `describeStorageContract`. Saves carry a format version (TRK-9): when the saved shape changes, raise `SAVE_FORMAT_VERSION`, add an upgrade step in `src/storage/format.ts`, and add a frozen fixture for the new version beside `src/storage/__fixtures__/scenario-v1.json`.
- App files (`.stbtrack`, TRK-19) wrap the same versioned saves in an envelope with its own version (`APP_FILE_VERSION` in `src/storage/app-file.ts`); a frozen fixture sits beside the save fixture. Built-in presets are `.stbtrack` files in `presets/tracks/`, bundled at build time; see `presets/README.md`.
- Every computed component passes the shared contract suite (`describeCoreContract`), every geometry builder passes `describeGeometryContract`, and every line generator passes `describeLineContract`.
- Files stay under 250 lines and functions under 50 (NFR-11).
- Every function, interface and type has a doc comment covering purpose, inputs, outputs and units, and every function body is commented step by step (NFR-13).

The requirement ids (TRK, VIZ, PREF, NFR) come from the original requirements and plan, and are kept so the history of each rule stays traceable.

## Develop

```sh
npm install
npm run dev            # local dev server
npm run build          # production build into dist/
npm run preview        # serve the production build locally
```

## Checks

Every pull request runs these in GitHub Actions (`.github/workflows/ci.yml`). Run them locally before pushing:

```sh
npm run lint           # oxlint: file/function size limits, import rules, required doc comments
npm run typecheck      # TypeScript strict type check
npm test               # Vitest unit, property (fast-check) and component tests
npm run test:coverage  # same, with the 90% line coverage gate on src/core
npm run test:e2e       # Playwright on phone portrait, phone landscape, tablet and desktop
npm run size           # initial download must stay under 500 KB gzipped (run after build)
npm run docs           # HTML API docs from doc comments, into api-docs/ (see tools/api-docs)
npm run check          # everything above except E2E, in order
```

The first time you run E2E tests locally, install the browser with `npx playwright install chromium`.

## Hosting

Not set up yet. The app builds to static files in `dist/` (`npm run build`), so any static host works. For Cloudflare Pages, use the build command `npm run build`, output directory `dist`, and the Node version from `.nvmrc`.

## Licence

Proprietary. Copyright (c) 2026 Matt Steele. All rights reserved; see [`LICENSE`](LICENSE). Third-party components are listed in [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).
