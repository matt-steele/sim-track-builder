## Gives the road mesh track-space UV2 (STBG-27): `x` along the lap and `y` across the road over
## the road grid's texture, which is how `detail.gdshader` reads the rubber and wear layers
## (STBG-26). Features layer: decides which meshes get it; the maths is in `loader/` and the
## mesh edit in `adapter/`.
extends RefCounted

const TrackSpace := preload("res://addons/stbg_runtime/loader/track_space.gd")
const Adapter := preload("res://addons/stbg_runtime/adapter/engine_adapter.gd")

## The manifest mesh `role` that carries the road's wear.
const ROAD_ROLE := "road"


## What `apply` needs for `manifest`: `{"line": search structure, "grid": road grid}`, or an
## empty dictionary when the package has no road grid or racing line to measure from.
static func prepare(manifest: Dictionary, world_origin: RefCounted) -> Dictionary:
	if not manifest.has("road_surface") or manifest["racing_line"]["samples"].is_empty():
		return {}
	var track: Dictionary = manifest["track"]
	var line := TrackSpace.prepare(manifest["racing_line"]["samples"], world_origin.to_local, track["closed"], float(track["length_m"]))
	return {"line": line, "grid": manifest["road_surface"]}


## True when manifest mesh `entry` is the road and `prepared` can measure it.
static func wants(entry: Dictionary, prepared: Dictionary) -> bool:
	return not prepared.is_empty() and entry.get("role", "") == ROAD_ROLE


## Writes UV2 on every surface of `instances`; `shift` is where their mesh space sits in the
## scene. Returns how many surfaces got it.
static func apply(instances: Array[MeshInstance3D], prepared: Dictionary, shift: Vector3) -> int:
	var done := 0
	for instance in instances:
		for surface in range(instance.mesh.get_surface_count()):
			var positions := Adapter.surface_positions(instance.mesh, surface)
			if positions.is_empty():
				continue
			var uv2 := TrackSpace.uv2_for(prepared["line"], prepared["grid"], positions, shift)
			# On a closed lap, triangles across the start line are carried over it (STBG-29).
			var seam := {"uv2": uv2}
			if prepared["line"]["closed"]:
				seam = TrackSpace.split_seam(uv2, Adapter.surface_indices(instance.mesh, surface))
			done += int(Adapter.set_surface_uv2(instance.mesh, surface, seam["uv2"], seam))
	return done
