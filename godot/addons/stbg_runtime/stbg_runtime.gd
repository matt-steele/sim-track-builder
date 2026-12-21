## Formula Libre's .stbg runtime add-on: loads a track package into a scene (STBG-FR-15).
## Layers (checked by scripts/check-addon-layers.sh): `loader/` reads data with no engine
## scene types, `adapter/` makes every engine call that could change between Godot releases,
## and `features/` builds the track from the other two. This file is the public entry point.
extends RefCounted

const PackageReader := preload("res://addons/stbg_runtime/loader/package_reader.gd")
const TrackBuilder := preload("res://addons/stbg_runtime/features/track_builder.gd")
const WorldOrigin := preload("res://addons/stbg_runtime/loader/world_origin.gd")
const SceneCost := preload("res://addons/stbg_runtime/features/scene_cost.gd")
const FeedbackFeature := preload("res://addons/stbg_runtime/features/feedback_feature.gd")
const Adapter := preload("res://addons/stbg_runtime/adapter/engine_adapter.gd")
const RuntimeBudget := preload("res://addons/stbg_runtime/loader/runtime_budget.gd")


## Loads the package folder `folder` (a `<track id>.stbg/` directory). `world_origin` is the
## f64 world position the scene's origin stands for (default: the world's origin). Returns
## `{"ok": bool, "root": Node3D or null, "manifest": Dictionary, "errors": Array[String],
## "stats": Dictionary}`. `stats["cost"]` is what the scene costs the renderer (`SceneCost`).
## The caller owns the root and frees it.
static func load_track(folder: String, world_origin: Array = [0.0, 0.0, 0.0]) -> Dictionary:
	# Read and version-check the manifest before touching any other file.
	var read := PackageReader.read(folder)
	if not read["errors"].is_empty():
		return {"ok": false, "root": null, "manifest": {}, "errors": read["errors"], "stats": {}}
	# Then build the scene; asset errors are reported but never stop the other parts.
	var built := TrackBuilder.build(read["manifest"], folder, WorldOrigin.at(world_origin))
	var ok: bool = built["errors"].is_empty()
	built["stats"]["cost"] = SceneCost.measure(built["root"])
	return {"ok": ok, "root": built["root"], "manifest": read["manifest"], "errors": built["errors"], "stats": built["stats"]}


## What a load `result` costs beyond the budget of `tier` (default tier when empty): one message per
## triangle, draw call or material count over it. Empty when the scene fits or did not load.
static func budget_problems(result: Dictionary, tier: String = RuntimeBudget.DEFAULT_TIER) -> Array[String]:
	if result["root"] == null:
		return []
	return RuntimeBudget.overruns(result["stats"]["cost"], tier)


## Binds a live session's sim feedback to the road of a loaded track (STBG-29): the rubber and wear
## layers of `source` (the extension's `StbgFeedback`, or any object `FeedbackFeature` reads) show
## on every road material of `result`'s scene. Returns the feature, to `refresh()` as often as the
## picture should change, or null when the scene has no road material. The caller keeps it alive.
static func bind_feedback(result: Dictionary, source: Object) -> RefCounted:
	if result["root"] == null:
		return null
	var roads := Adapter.road_materials(result["root"])
	if roads.is_empty():
		return null
	var feature := FeedbackFeature.new(source)
	feature.bind_roads(roads)
	return feature
