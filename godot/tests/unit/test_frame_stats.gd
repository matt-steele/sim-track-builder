## Unit tests for addons/stbg_runtime/loader/frame_stats.gd.
extends "res://tests/unit_test.gd"

const Stats := preload("res://addons/stbg_runtime/loader/frame_stats.gd")


## 1 ms up to `count` ms, in a scrambled order.
func _ramp(count: int) -> PackedFloat32Array:
	var samples := PackedFloat32Array()
	for i in range(count, 0, -1):
		samples.append(float(i))
	return samples


func test_summarize_of_nothing_is_zero() -> void:
	var summary := Stats.summarize(PackedFloat32Array())
	check(summary[Stats.KEY_FRAMES] == 0 and summary[Stats.KEY_P95_MS] == 0.0, "empty")


func test_summarize_finds_mean_percentile_and_worst() -> void:
	var summary := Stats.summarize(_ramp(100))
	check(summary[Stats.KEY_FRAMES] == 100, "frames")
	check_near(summary[Stats.KEY_MEAN_MS], 50.5, "mean")
	check_near(summary[Stats.KEY_P95_MS], 95.0, "95th")
	check_near(summary[Stats.KEY_WORST_MS], 100.0, "worst")


func test_summarize_leaves_the_callers_order_alone() -> void:
	var samples := _ramp(10)
	Stats.summarize(samples)
	check(samples[0] == 10.0, "not sorted in place")


func test_summarize_of_one_frame_is_that_frame() -> void:
	var summary := Stats.summarize(PackedFloat32Array([7.0]))
	check_near(summary[Stats.KEY_P95_MS], 7.0, "single")


func test_overrun_is_silent_within_budget_and_names_the_miss() -> void:
	var summary := Stats.summarize(_ramp(100))
	check(Stats.overrun(summary, 95.0) == "", "at budget")
	check(Stats.overrun(summary, 16.7).contains("95.0 ms"), "over budget")
