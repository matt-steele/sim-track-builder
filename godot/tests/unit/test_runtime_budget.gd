## Unit tests for addons/stbg_runtime/loader/runtime_budget.gd.
extends "res://tests/unit_test.gd"

const Budget := preload("res://addons/stbg_runtime/loader/runtime_budget.gd")
## The Blender stage's presets, relative to the Godot project folder.
const PRESETS := "res://../blender_plus/presets/presets.json"


func test_tier_names_run_lightest_first() -> void:
	check(Budget.tier_names() == ["low", "medium", "high"], "tier order")


func test_budget_of_an_unknown_tier_is_the_default() -> void:
	check(Budget.budget("nonsense") == Budget.budget(Budget.DEFAULT_TIER), "falls back")
	check(Budget.budget("low")[Budget.KEY_TRIANGLES] == 850000, "low triangles")


func test_budgets_grow_with_the_tier() -> void:
	var names := Budget.tier_names()
	for key in Budget.COST_NAMES:
		for i in range(1, names.size()):
			check(Budget.budget(names[i])[key] > Budget.budget(names[i - 1])[key], "%s grows at %s" % [key, names[i]])


func test_frame_budget_ms_comes_from_the_frame_rate() -> void:
	check_near(Budget.frame_budget_ms("low"), 1000.0 / 30.0, "30 fps")
	check_near(Budget.frame_budget_ms("high"), 1000.0 / 60.0, "60 fps")


func test_overruns_names_each_count_over_budget() -> void:
	var over := Budget.overruns({"triangles": 850001, "draw_calls": 700, "materials": 53}, "low")
	check(over.size() == 2, "two over: %s" % [over])
	check(over[0].contains("triangles") and over[1].contains("materials"), "named: %s" % [over])
	check(Budget.overruns({"triangles": 850000, "draw_calls": 700, "materials": 52}, "low").is_empty(), "exactly at budget fits")
	check(Budget.overruns({}, "low").is_empty(), "a missing cost counts as zero")


func test_budgets_equal_the_blender_presets_minus_the_car_reserve() -> void:
	var presets: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(PRESETS))["presets"]
	check(presets.size() == Budget.tier_names().size(), "same tiers")
	var pairs := {Budget.KEY_TRIANGLES: "drawnTriangles", Budget.KEY_DRAW_CALLS: "drawCalls", Budget.KEY_MATERIALS: "materials"}
	for tier: String in Budget.tier_names():
		for key: String in pairs:
			var want := int(presets[tier]["budgets"][pairs[key]]) - int(presets[tier]["carReserve"][pairs[key]])
			check(Budget.budget(tier)[key] == want, "%s %s: %s vs presets %s" % [tier, key, Budget.budget(tier)[key], want])
