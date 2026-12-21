## What a track may cost the Godot runtime (STBG-21): drawn triangles, draw calls and materials
## for a loaded scene, and the frame time it must hold, per quality tier. Loader layer: plain
## data and arithmetic, no engine scene types.
##
## The scene numbers are each preset's budget minus its car reserve in
## `blender_plus/presets/presets.json` (the same track budget the Blender stage fits to);
## `tests/unit/test_runtime_budget.gd` fails if the two drift apart.
extends RefCounted

## Tier names, lightest first.
const LOW := "low"
const MEDIUM := "medium"
const HIGH := "high"
## The tier checked when a caller names none (the presets' own default).
const DEFAULT_TIER := HIGH
## Keys of a budget and of a measured cost.
const KEY_TRIANGLES := "triangles"
const KEY_DRAW_CALLS := "draw_calls"
const KEY_MATERIALS := "materials"
## Key of the frame rate a tier must hold.
const KEY_FPS := "fps"
## Milliseconds in a second, to turn a frame rate into a frame time.
const MS_PER_SECOND := 1000.0
## Per tier: what the track may use after the car reserve, and the frame rate it must hold.
const TIERS := {
	LOW: {KEY_TRIANGLES: 850000, KEY_DRAW_CALLS: 700, KEY_MATERIALS: 52, KEY_FPS: 30},
	MEDIUM: {KEY_TRIANGLES: 1250000, KEY_DRAW_CALLS: 1050, KEY_MATERIALS: 68, KEY_FPS: 60},
	HIGH: {KEY_TRIANGLES: 2100000, KEY_DRAW_CALLS: 1800, KEY_MATERIALS: 112, KEY_FPS: 60},
}
## What the road's track-space UV2 pass may add to a track's load, milliseconds (STBG-29). Measured
## at about 0.35 s for a Larkspur-sized road (21,000 vertices) on a shared CPU runner, so this
## leaves about three times that for a slow machine; `tests/unit/test_track_space_load.gd` holds it.
const ROAD_UV2_LOAD_MS := 1000.0
## Cost keys checked against a budget, with the name used in a message.
const COST_NAMES := {KEY_TRIANGLES: "triangles", KEY_DRAW_CALLS: "draw calls", KEY_MATERIALS: "materials"}


## The tier names, lightest first.
static func tier_names() -> Array[String]:
	return [LOW, MEDIUM, HIGH]


## The budget of `tier`; an unknown name gets the default tier's.
static func budget(tier: String) -> Dictionary:
	return TIERS.get(tier, TIERS[DEFAULT_TIER])


## The longest a frame may take on `tier`, in milliseconds.
static func frame_budget_ms(tier: String) -> float:
	return MS_PER_SECOND / float(budget(tier)[KEY_FPS])


## One message for each of `cost`'s triangles, draw calls and materials above `tier`'s budget;
## empty when the scene fits. `cost` is a `SceneCost.measure` result.
static func overruns(cost: Dictionary, tier: String) -> Array[String]:
	var found: Array[String] = []
	var limits := budget(tier)
	for key: String in COST_NAMES:
		# A cost that is missing counts as zero, so a partial result cannot fail.
		var used := int(cost.get(key, 0))
		if used > int(limits[key]):
			found.append("%s: %d exceeds the %s budget of %d" % [COST_NAMES[key], used, tier, limits[key]])
	return found
