## Unit tests for ui/elevation/side_knobs.gd.
extends "res://tests/unit_test.gd"

const SideScale := preload("res://ui/elevation/side_scale.gd")
const SideKnobs := preload("res://ui/elevation/side_knobs.gd")


## An 800 x 400 plot showing 1000 m and heights fitted to 0..10 m.
func _scale() -> SideScale:
	var s := SideScale.new()
	s.size = Vector2(800.0 + SideScale.MARGIN_LEFT_PX + SideScale.MARGIN_RIGHT_PX, 400.0 + SideScale.MARGIN_TOP_PX + SideScale.MARGIN_BOTTOM_PX)
	s.fit_length(1000.0)
	s.fit_heights(PackedFloat32Array([0.0, 10.0]))
	return s


## A linked point at 200 m, 5 m high, and a split one at 600 m (left 6, right 2).
func _points() -> Array:
	return [
		{"id": "h1", "s": 200.0, "left_m": 5.0, "right_m": 5.0, "linked": true},
		{"id": "h2", "s": 600.0, "left_m": 6.0, "right_m": 2.0, "linked": false},
	]


func test_handles_for_linked_and_split_points() -> void:
	var s := _scale()
	var all := SideKnobs.handles(_points(), s)
	check(all.size() == 6, "2 for the linked point, 4 for the split one")
	check(all[0]["part"] == SideKnobs.PART_SLIDE and all[1]["part"] == SideKnobs.PART_BOTH, "linked")
	check(all[1]["at"].is_equal_approx(s.to_pixel(200.0, 5.0)), "linked knob at its height")
	check(all[0]["at"].y > s.plot_rect().end.y, "arrow under the plot")
	var parts := all.slice(2).map(func(h: Dictionary) -> String: return h["part"])
	check(parts == [SideKnobs.PART_SLIDE, SideKnobs.PART_LEFT, SideKnobs.PART_RIGHT, SideKnobs.PART_BOTH], "split parts")
	check(all[3]["at"].x < all[5]["at"].x and all[4]["at"].x > all[5]["at"].x, "edge knobs either side")
	check_near(all[3]["height_m"], 6.0, "left height")
	check_near(all[5]["height_m"], 4.0, "centre is the mean")


func test_handle_at_finds_the_nearest_within_reach() -> void:
	var s := _scale()
	var knob := s.to_pixel(200.0, 5.0)
	check(SideKnobs.handle_at(knob + Vector2(3, 0), _points(), s)["part"] == SideKnobs.PART_BOTH, "knob")
	check(SideKnobs.handle_at(knob + Vector2(0, 50), _points(), s).is_empty(), "too far")
	var left := s.to_pixel(600.0, 6.0) - Vector2(SideKnobs.EDGE_OFFSET_PX, 0.0)
	check(SideKnobs.handle_at(left, _points(), s)["part"] == SideKnobs.PART_LEFT, "left edge knob")


func test_band_rects_and_span_at() -> void:
	var s := _scale()
	var spans := PackedVector3Array([Vector3(0, 0, 300), Vector3(1, 300, 1000)])
	var first := SideKnobs.band_rect(0.0, 300.0, s)
	check(first.position.y > s.plot_rect().end.y and is_equal_approx(first.size.y, SideKnobs.BAND_PX), "under the plot")
	check_near(first.size.x, 240.0, "300 m at 1.25 m/px")
	check(SideKnobs.span_at(first.get_center(), spans, s) == 0, "first band")
	check(SideKnobs.span_at(SideKnobs.band_rect(300.0, 1000.0, s).get_center(), spans, s) == 1, "second band")
	check(SideKnobs.span_at(s.plot_rect().get_center(), spans, s) == -1, "the plot is not a band")
	check(SideKnobs.band_rect(-50.0, -10.0, s).size.x == 0.0, "off screen is empty")
