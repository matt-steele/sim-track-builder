## Unit tests for ui/shell/icons.gd.
extends "res://tests/unit_test.gd"

const Icons := preload("res://ui/shell/icons.gd")


func test_has_knows_every_shape() -> void:
	check(Icons.has("map") and Icons.has("kerbs") and Icons.has("pin"), "known icons")
	check(not Icons.has("nope"), "unknown icon")


func test_svg_wraps_the_shapes_in_a_stroked_drawing() -> void:
	var text := Icons.svg("track")
	check(text.begins_with("<svg") and text.contains("<rect") and text.contains(Icons.STROKE), text)
	check(not Icons.svg("nope").contains("<path"), "unknown icon draws nothing")


func test_texture_is_the_asked_size_and_reused() -> void:
	var first := Icons.texture("map", 32)
	check(first.get_width() == 32 and first.get_height() == 32, "size %s" % first.get_size())
	check(Icons.texture("map", 32) == first, "not reused")
	check(Icons.texture("map").get_width() == Icons.SIZE, "default size")


func test_every_icon_renders_some_pixels() -> void:
	for name: String in Icons.SHAPES:
		var image := Icons.texture(name).get_image()
		check(not image.is_invisible(), "%s is empty" % name)
