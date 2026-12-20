## Unit tests for addons/stbg_runtime/features/frame_monitor.gd.
extends "res://tests/unit_test.gd"

const Monitor := preload("res://addons/stbg_runtime/features/frame_monitor.gd")


func test_record_keeps_only_the_newest_frames() -> void:
	var monitor: Node = add(Monitor.new())
	for i in range(Monitor.MAX_SAMPLES + 50):
		monitor.record(float(i))
	var summary: Dictionary = monitor.summary()
	check(summary["frames"] == Monitor.MAX_SAMPLES, "ring is full, not longer")
	check(summary["worst_ms"] == float(Monitor.MAX_SAMPLES + 49), "newest kept")


func test_reset_forgets_every_frame() -> void:
	var monitor: Node = add(Monitor.new())
	monitor.record(5.0)
	monitor.reset()
	check(monitor.summary()["frames"] == 0, "cleared")
	monitor.record(6.0)
	check(monitor.summary()["frames"] == 1, "records again")


func test_process_records_the_frame_in_milliseconds() -> void:
	var monitor: Node = add(Monitor.new())
	monitor._process(0.02)
	check_near(monitor.summary()["worst_ms"], 20.0, "20 ms")


func test_problems_names_a_slow_frame_and_is_silent_when_fast() -> void:
	var monitor: Node = add(Monitor.new())
	monitor.record(5.0)
	check(monitor.problems().is_empty(), "fast")
	monitor.record(80.0)
	var found: Array[String] = monitor.problems()
	check(found.size() == 1 and found[0].contains("frame time"), "slow: %s" % [found])


func test_drawn_and_describe_report_the_renderer_numbers() -> void:
	var monitor: Node = add(Monitor.new())
	monitor.record(10.0)
	check(monitor.drawn().has("draw_calls"), "keys")
	check(monitor.describe().contains("draw calls"), monitor.describe())
