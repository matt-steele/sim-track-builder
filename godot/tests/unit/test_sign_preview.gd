## Unit tests for ui/sign_preview.gd.
extends "res://tests/unit_test.gd"

const SignPreview := preload("res://ui/sign_preview.gd")


func test_the_lettering_fits_inside_the_padded_area_and_is_centred() -> void:
	var area := Vector2(300.0, 100.0)
	var place := SignPreview.fit(1.38, area)
	var inner_height := area.y * (1.0 - 2.0 * SignPreview.PADDING_SHARE)
	check(is_equal_approx(place["scale"], minf(inner_height, area.x * (1.0 - 2.0 * SignPreview.PADDING_SHARE) / 1.38)), "scale")
	var drawn_width: float = 1.38 * place["scale"]
	check(is_equal_approx(place["origin"].x * 2.0 + drawn_width, area.x), "not centred across")
	check(is_equal_approx(place["origin"].y * 2.0 + place["scale"], area.y), "not centred down")


func test_long_text_shrinks_to_the_width_and_blank_text_uses_the_height() -> void:
	var narrow := SignPreview.fit(20.0, Vector2(200.0, 100.0))
	check(20.0 * narrow["scale"] <= 200.0 * (1.0 - 2.0 * SignPreview.PADDING_SHARE) + 0.001, "overflows")
	var blank := SignPreview.fit(0.0, Vector2(200.0, 100.0))
	check(is_equal_approx(blank["scale"], 100.0 * (1.0 - 2.0 * SignPreview.PADDING_SHARE)), "blank scale")
	check(SignPreview.fit(1.0, Vector2.ZERO)["scale"] == 0.0, "zero area")


func test_showing_a_face_takes_the_core_strokes_and_colours() -> void:
	var preview: Control = add(SignPreview.new())
	check(preview.custom_minimum_size.y == SignPreview.MIN_HEIGHT, "minimum height")
	preview.show_face("50", "#ff0000", "#00ff00")
	check(preview.strokes["lines"].size() > 0 and preview.strokes["width"] > 1.0, "strokes")
	check(preview.ink == Color.html("#ff0000") and preview.paper == Color.html("#00ff00"), "colours")
	var lines: Array = preview.drawn_lines(Vector2(120.0, 60.0))
	check(lines.size() == preview.strokes["lines"].size(), "one drawn line per stroke")
	for line: Dictionary in lines:
		for p: Vector2 in line["points"]:
			check(Rect2(Vector2.ZERO, Vector2(120.0, 60.0)).has_point(p), "stroke outside the face")
		check(line["width"] >= 1.0, "hairline")
