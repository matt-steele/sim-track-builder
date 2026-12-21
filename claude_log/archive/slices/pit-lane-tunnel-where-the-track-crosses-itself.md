# Pit lane: tunnel where the track crosses itself (T-192)

**Done when:** With a wall thickness set on the Track card, a road that passes over itself runs its lower stretch inside a roofed, walled tunnel under the bridge deck, in the 3D preview and in the export, and the open bridge stays the default.

**Status:** merged (PR #374). Continues 3/3 of [`pit-lane-bridge-and-tunnel-crossings.md`](pit-lane-bridge-and-tunnel-crossings.md).

## What exists now

- **What it is:** a tunnel is a box round the lower road under a bridge deck: a roof slab flush
  under the deck's slab and a wall along each side, standing from the road to the roof. The deck,
  the land, the embankments and the preview's ground are the bridge's own and are unchanged.
- **Setting:** `roadTunnel` (`pit::Tunnel`: `wallThicknessM`, `roofThicknessM`, `sideGapM`), saved
  only when not the default. A wall thickness of 0 (the default) builds no tunnel. The three rows
  (`tunnelWallM`, `tunnelRoofM`, `tunnelSideGapM`, `editor/road_tunnel.rs`) follow the bridge rows
  on the Track card and are set through the same `set_road_bridge_field` call, so the card's row
  builder is unchanged (one undo step per drag).
- **Finding it:** `terrain::Overpasses::find_with(samples, Some(TunnelSpec))` (`terrain/overpass/tunnel.rs`)
  covers the lower road's samples whose footprint lies within `TUNNEL_MARGIN_M` (2 m) of a deck that
  stands at least `TunnelSpec::min_depth_m` over it, and keeps the deck's height over each.
  `pit::tunnel_spec` sets that depth to 4 m of headroom plus the roof, the deck slab and its gap.
- **Building it:** `pit::tunnel_beams` (`pit/structure/tunnel.rs`) makes a `Part::Roof` (drawn
  only, as the slab) and two `Part::TunnelWall` (collision `WALL` meshes) per covered run;
  `pit::road_beams` joins them to the bridge beams, for the preview (`TerrainSession::wall_arrays`)
  and the export (`SceneSpec::road_structure`). A stretch with under 4 m of headroom stays an open bridge.

## Follow-ups

- A supervised AC drive through the tunnel (queued for Matt's AC test window): collision of the walls, that the roof's underside clears the car, and how the land under the deck looks beside the walls.
- Portals: the walls end square at the covered stretch (about 2 m past the deck's edge each side); a headwall, flare or retaining walls where the land meets them are not built.
- A tunnel with earth over it and the upper road on the ground (the land holding the covered road as an open cut) needs the land to leave holes under a roof; see the checkpoint in `pit-lane-bridge-and-tunnel-crossings.md` and the decision in `DECISIONS.md`.

- Reviewer nits: drop only the low bays at a tunnel's ends (today one low bay drops the whole tunnel, so a wall thickness can show nothing; or say why on the Track card); gate `covered_runs`' wrap across the ends on `closed`; `under` scans the whole run per covered sample (fine at today's sizes).

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
