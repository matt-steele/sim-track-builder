## Unit tests for ui/elevation/side_scale.gd.
extends "res://tests/unit_test.gd"

const SideScale := preload("res://ui/elevation/side_scale.gd")


## A scale on an 856 x 472 control (an 800 x 400 plot) showing a 1000 m lap.
func _scale() -> SideScale:
	var s := SideScale.new()
	s.size = Vector2(800.0 + SideScale.MARGIN_LEFT_PX + SideScale.MARGIN_RIGHT_PX, 400.0 + SideScale.MARGIN_TOP_PX + SideScale.MARGIN_BOTTOM_PX)
	s.fit_length(1000.0)
	return s


func test_plot_rect_sits_inside_the_margins() -> void:
	var s := _scale()
	check(s.plot_rect() == Rect2(SideScale.MARGIN_LEFT_PX, SideScale.MARGIN_TOP_PX, 800, 400), "plot")
	s.size = Vector2.ZERO
	check(s.plot_rect().size == Vector2.ONE, "a tiny control keeps a 1 px plot")


func test_fit_length_shows_the_whole_lap() -> void:
	var s := _scale()
	check_near(s.m_per_px, 1.25, "metres per pixel")
	check(s.visible_range() == Vector2(0, 1000), "range")
	s.fit_length(1.0)
	check_near(s.length_m, SideScale.MIN_VISIBLE_M, "a tiny lap shows the minimum")


func test_fit_heights_keeps_the_minimum_and_adds_spare() -> void:
	var s := _scale()
	s.fit_heights(PackedFloat32Array())
	var spare := 1.0 + SideScale.HEIGHT_SPARE * 2.0
	check_near(s.high_m - s.low_m, SideScale.MIN_RANGE_M * spare, "empty")
	s.fit_heights(PackedFloat32Array([0.0, 20.0]))
	check_near(s.high_m - s.low_m, 20.0 * spare, "hilly")
	check_near((s.high_m + s.low_m) / 2.0, 10.0, "centred")


func test_to_pixel_and_back() -> void:
	# The plot's corners map to the lap's ends and the height range; the inverse agrees.
	var s := _scale()
	s.fit_heights(PackedFloat32Array([0.0, 10.0]))
	var plot := s.plot_rect()
	check(s.to_pixel(0.0, s.low_m).is_equal_approx(Vector2(plot.position.x, plot.end.y)), "bottom left")
	check(s.to_pixel(1000.0, s.high_m).is_equal_approx(Vector2(plot.end.x, plot.position.y)), "top right")
	var p := s.to_pixel(250.0, 3.0)
	check_near(s.s_at(p.x), 250.0, "distance back")
	check_near(s.h_at(p.y), 3.0, "height back")
	check_near(s.px_per_m_height(), 400.0 / (s.high_m - s.low_m), "pixels per metre")


func test_zoom_keeps_the_mouse_metre_and_clamps() -> void:
	var s := _scale()
	var x := s.to_pixel(400.0, 0.0).x
	s.zoom_at(x, 4.0)
	check_near(s.s_at(x), 400.0, "anchor kept")
	check_near(s.m_per_px, 1.25 / 4.0, "zoomed")
	s.zoom_at(x, 1e6)
	check_near(s.m_per_px, SideScale.MAX_ZOOM_IN_M_PER_PX, "zoom in limit")
	s.zoom_at(x, 1e-6)
	check_near(s.m_per_px, 1.25, "zoom out limit is the whole lap")
	check_near(s.start_m, 0.0, "whole lap starts at 0")


func test_pan_stays_inside_the_lap() -> void:
	var s := _scale()
	s.zoom_at(s.plot_rect().position.x, 2.0)
	s.pan(-100.0)
	check_near(s.start_m, 100.0 * s.m_per_px, "panned")
	s.pan(-1e6)
	check_near(s.visible_range().y, 1000.0, "stops at the end")
	s.pan(1e6)
	check_near(s.start_m, 0.0, "stops at the start")


func test_nice_step_and_grid_values() -> void:
	# 48 px at 1 px/m wants 48 m: the next nice step is 50; at 10 px/m, 5.
	check_near(SideScale.nice_step(1.0), 50.0, "50")
	check_near(SideScale.nice_step(10.0), 5.0, "5")
	check_near(SideScale.nice_step(0.1), 500.0, "500")
	check_near(SideScale.nice_step(48.0 / 9.5), 10.0, "rounds up past 5 to 10")
	check(SideScale.grid_values(-3.0, 7.0, 5.0) == PackedFloat32Array([0.0, 5.0]), "values")
	check(SideScale.grid_values(0.0, 10.0, 5.0) == PackedFloat32Array([0.0, 5.0, 10.0]), "ends included")


func test_contains_heights_and_zoom_heights_to() -> void:
	var axes := SideScale.new()
	axes.fit_heights(PackedFloat32Array([0.0, 10.0]))
	check(axes.contains_heights(PackedFloat32Array([0.0, 10.0])) and not axes.contains_heights(PackedFloat32Array([40.0])), "contains")
	check(axes.contains_heights(PackedFloat32Array()), "empty")
	var y := axes.plot_rect().position.y + 40.0
	var anchor := axes.h_at(y)
	axes.zoom_heights_to(2.0, anchor, y)
	check_near(axes.high_m - axes.low_m, 2.0, "range")
	check_near(axes.h_at(y), anchor, "anchor held")
	axes.zoom_heights_to(0.0, anchor, y)
	check_near(axes.high_m - axes.low_m, SideScale.MIN_ZOOM_RANGE_M, "min range")
	axes.zoom_heights_to(1.0e9, anchor, y)
	check_near(axes.high_m - axes.low_m, SideScale.MAX_ZOOM_RANGE_M, "max range")


func test_height_axis_rect_is_the_label_strip() -> void:
	var axes := SideScale.new()
	var rect := axes.height_axis_rect()
	check(rect.end.x == axes.plot_rect().position.x and rect.size.y == axes.plot_rect().size.y, "strip")
