## Unit tests for ui/preview3d/relief.gd.
extends "res://tests/unit_test.gd"

const Relief := preload("res://ui/preview3d/relief.gd")


func test_overlay_is_built_once_with_the_contour_spacing() -> void:
	var relief: RefCounted = Relief.new()
	var first: ShaderMaterial = relief.overlay()
	check(first == relief.overlay(), "overlay should be reused")
	check_near(first.get_shader_parameter("contour_interval_m"), Relief.CONTOUR_INTERVAL_M, "contour spacing")


func test_ground_material_copies_and_chains_the_overlay() -> void:
	var relief: RefCounted = Relief.new()
	var base := StandardMaterial3D.new()
	var on: Material = relief.ground_material(base, true)
	check(on != base and base.next_pass == null, "base must stay untouched")
	check(on.next_pass == relief.overlay(), "overlay chained")
	check(relief.ground_material(base, false).next_pass == null, "off draws no overlay")


func test_exaggeration_choices_clamp_and_label() -> void:
	check_near(Relief.exaggeration_at(0), 1.0, "first is true height")
	check_near(Relief.exaggeration_at(-4), 1.0, "clamped low")
	check_near(Relief.exaggeration_at(99), Relief.EXAGGERATIONS[-1], "clamped high")
	check(Relief.exaggeration_label(1) == "2×", "label")
	check(Relief.EXAGGERATIONS[0] == Relief.DEFAULT_EXAGGERATION, "default is true height")
