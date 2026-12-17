## Unit tests for ui/elevation/side_painter.gd.
extends "res://tests/unit_test.gd"

const SideScale := preload("res://ui/elevation/side_scale.gd")
const SideKnobs := preload("res://ui/elevation/side_knobs.gd")
const SidePainter := preload("res://ui/elevation/side_painter.gd")


## Something to draw: a rising road with two elements, a start line, and a linked and
## a split point (the split one selected and off screen when zoomed).
func _data(start_s: float) -> Dictionary:
	var section := PackedVector4Array()
	for k in 11:
		var s := k * 100.0
		section.append(Vector4(s, k * 0.6, k * 0.5, k * 0.4))
	return {
		"section": section,
		"spans": PackedVector3Array([Vector3(0, 0, 400), Vector3(1, 400, 1000)]),
		"points": [
			{"id": "h1", "s": 200.0, "left_m": 1.0, "right_m": 1.0, "linked": true},
			{"id": "h2", "s": 900.0, "left_m": 5.0, "right_m": 4.0, "linked": false},
		],
		"labels": PackedStringArray(["1 Straight", "2 Corner"]),
		"start_s": start_s,
		"selected_element": 1,
		"selected_point": "h2",
	}


func test_draw_runs_whole_zoomed_and_empty() -> void:
	# Every branch: whole lap with a start line, zoomed in with the start and a point
	# off screen, and a track with nothing to draw.
	var canvas: Control = add(Control.new())
	canvas.size = Vector2(900, 400)
	var scale := SideScale.new()
	scale.size = canvas.size
	scale.fit_length(1000.0)
	scale.fit_heights(PackedFloat32Array([0.0, 6.0]))
	var zoomed := SideScale.new()
	zoomed.size = canvas.size
	zoomed.fit_length(1000.0)
	zoomed.zoom_at(zoomed.plot_rect().position.x, 5.0)
	var empty := {"section": PackedVector4Array(), "spans": PackedVector3Array(), "points": [], "labels": PackedStringArray(), "start_s": -1.0, "selected_element": -1, "selected_point": ""}
	var calls := [0]
	canvas.draw.connect(func() -> void:
		calls[0] += 1
		SidePainter.draw(canvas, scale, _data(300.0))
		SidePainter.draw(canvas, zoomed, _data(800.0))
		SidePainter.draw(canvas, scale, empty))
	canvas.queue_redraw()
	await tree.process_frame
	check(calls[0] >= 1, "did not draw")


func test_arrow_is_a_diamond_round_its_centre() -> void:
	var a := SidePainter.arrow(Vector2(10, 20))
	check(a.size() == 4, "four corners")
	check(a[0] == Vector2(10 - SideKnobs.ARROW_PX, 20) and a[2] == Vector2(10 + SideKnobs.ARROW_PX, 20), "points along")


func test_edge_knobs_take_their_line_colours() -> void:
	check(SidePainter._edge_colour(SideKnobs.PART_LEFT, Color.RED) == SidePainter.COLOUR_LEFT, "left")
	check(SidePainter._edge_colour(SideKnobs.PART_RIGHT, Color.RED) == SidePainter.COLOUR_RIGHT, "right")
	check(SidePainter._edge_colour(SideKnobs.PART_BOTH, Color.RED) == Color.RED, "both")


func test_fit_label_shortens_to_the_number_then_nothing() -> void:
	var canvas: Control = add(Control.new())
	var font: Font = canvas.get_theme_default_font()
	var label := "20 Corner"
	var full_px := font.get_string_size(label, HORIZONTAL_ALIGNMENT_LEFT, -1, SidePainter.FONT_PX).x
	var number_px := font.get_string_size("20", HORIZONTAL_ALIGNMENT_LEFT, -1, SidePainter.FONT_PX).x
	check(SidePainter.fit_label(font, label, full_px) == label, "wide enough keeps the label")
	check(SidePainter.fit_label(font, label, full_px - 1.0) == "20", "narrow shows the number")
	check(SidePainter.fit_label(font, label, number_px - 1.0) == "", "too narrow shows nothing")
