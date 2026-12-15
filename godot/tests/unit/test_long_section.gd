## Unit tests for ui/long_section.gd.
extends "res://tests/unit_test.gd"

const LongSection := preload("res://ui/long_section.gd")
const Helpers := preload("res://tests/helpers.gd")


func test_init_sizes_the_strip() -> void:
	var strip: Control = add(LongSection.new())
	check(strip.custom_minimum_size.y == LongSection.HEIGHT_PX, "height")
	check(strip.mouse_filter == Control.MOUSE_FILTER_IGNORE, "takes clicks")


func test_show_profile_reads_heights_and_ticks() -> void:
	var s := Helpers.stadium()
	s.add_elevation_at(s.road_hit(Vector3(-152, 50, 0), Vector3.DOWN)["at"])
	var points: Array = s.elevation_points()
	var strip: Control = add(LongSection.new())
	strip.show_profile(s, points, points[0]["id"])
	check(strip.profile.size() == LongSection.SAMPLES, "samples")
	check(strip.ticks.size() == 1, "ticks")
	check_near(strip.selected_s, points[0]["s"], "selected")
	strip.show_profile(s, points, "")
	check(strip.selected_s < 0.0, "selection kept")


func test_height_range_keeps_a_minimum() -> void:
	var strip: Control = add(LongSection.new())
	var empty: Vector2 = strip.height_range()
	check_near(empty.y - empty.x, LongSection.MIN_RANGE_M, "empty range")
	strip.profile = PackedVector2Array([Vector2(0, 1), Vector2(10, 1)])
	var flat: Vector2 = strip.height_range()
	check_near(flat.x, 1.0 - LongSection.MIN_RANGE_M / 2.0, "flat low")
	strip.profile = PackedVector2Array([Vector2(0, 0), Vector2(10, 20)])
	check(strip.height_range() == Vector2(0, 20), "hilly range")


func test_to_pixel_maps_the_corners() -> void:
	var strip: Control = add(LongSection.new())
	strip.profile = PackedVector2Array([Vector2(0, 0), Vector2(100, 20)])
	var area := Vector2(200, 80)
	var pad := LongSection.PADDING_PX
	check(strip.to_pixel(Vector2(0, 0), area).is_equal_approx(Vector2(pad, area.y - pad)), "start low")
	check(strip.to_pixel(Vector2(100, 20), area).is_equal_approx(Vector2(area.x - pad, pad)), "end high")


func test_draw_runs_with_and_without_a_profile() -> void:
	var strip: Control = add(LongSection.new())
	strip.size = Vector2(200, 80)
	strip.queue_redraw()
	await tree.process_frame
	strip.profile = PackedVector2Array([Vector2(0, 0), Vector2(100, 5)])
	strip.ticks = PackedFloat32Array([50.0])
	strip.selected_s = 50.0
	strip.queue_redraw()
	await tree.process_frame
	check(strip.profile.size() == 2, "profile changed by drawing")
