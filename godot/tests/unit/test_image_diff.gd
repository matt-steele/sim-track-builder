## Unit tests for visual/image_diff.gd.
extends "res://tests/unit_test.gd"

const ImageDiff := preload("res://visual/image_diff.gd")


## A solid-colour image.
func _solid(colour: Color, size := Vector2i(4, 4)) -> Image:
	var image := Image.create(size.x, size.y, false, Image.FORMAT_RGBA8)
	image.fill(colour)
	return image


func test_identical_images_match() -> void:
	var result := ImageDiff.compare(_solid(Color.RED), _solid(Color.RED), 0, 0.0)
	check(result["ok"], "identical images should match")
	check(result["max_delta"] == 0, "no difference")


func test_difference_within_tolerance_passes() -> void:
	# 10/255 apart on one channel, tolerance 12.
	var result := ImageDiff.compare(_solid(Color8(100, 0, 0)), _solid(Color8(110, 0, 0)), 12, 0.0)
	check(result["ok"], "small difference should pass")
	check(result["max_delta"] == 10, "largest difference reported")


func test_too_many_bad_pixels_fails_with_a_reason() -> void:
	var result := ImageDiff.compare(_solid(Color.BLACK), _solid(Color.WHITE), 12, 0.5)
	check(not result["ok"], "all pixels differ")
	check(is_equal_approx(result["bad_fraction"], 1.0), "whole picture is bad")
	check(result["reason"].contains("differ"), "reason says what happened")


func test_a_few_bad_pixels_pass_under_the_fraction_limit() -> void:
	var actual := _solid(Color.BLACK)
	actual.set_pixel(0, 0, Color.WHITE)
	# 1 of 16 pixels = 6.25%.
	check(ImageDiff.compare(actual, _solid(Color.BLACK), 12, 0.1)["ok"], "under the limit")
	check(not ImageDiff.compare(actual, _solid(Color.BLACK), 12, 0.05)["ok"], "over the limit")


func test_size_mismatch_fails() -> void:
	var result := ImageDiff.compare(_solid(Color.RED), _solid(Color.RED, Vector2i(2, 2)), 12, 1.0)
	check(not result["ok"], "different sizes never match")
	check(result["reason"].contains("size"), "reason mentions size")


func test_other_formats_are_converted() -> void:
	# An RGB8 image compares equal to the same colours as RGBA8.
	var rgb := _solid(Color.GREEN)
	rgb.convert(Image.FORMAT_RGB8)
	check(ImageDiff.compare(rgb, _solid(Color.GREEN), 0, 0.0)["ok"], "formats should not matter")


func test_scan_counts_bad_pixels_and_max_delta() -> void:
	var a := PackedByteArray([0, 0, 0, 255, 50, 0, 0, 255])
	var b := PackedByteArray([0, 0, 0, 255, 0, 0, 0, 255])
	var stats := ImageDiff._scan(a, b, 10)
	check(stats["bad"] == 1, "one pixel is over tolerance")
	check(stats["max_delta"] == 50, "largest delta")


func test_rgba_returns_four_bytes_per_pixel() -> void:
	check(ImageDiff._rgba(_solid(Color.RED, Vector2i(2, 3))).size() == 24, "2x3 pixels, 4 bytes each")


func test_diff_image_marks_differences_in_red() -> void:
	var actual := _solid(Color.BLACK)
	actual.set_pixel(1, 1, Color.WHITE)
	var diff := ImageDiff.diff_image(actual, _solid(Color.BLACK), 12)
	check(diff.get_pixel(1, 1) == Color.RED, "differing pixel is red")
	check(diff.get_pixel(0, 0) == Color.BLACK, "matching pixel is dimmed, not red")


func test_diff_image_of_mismatched_sizes_is_all_red() -> void:
	var diff := ImageDiff.diff_image(_solid(Color.WHITE), _solid(Color.WHITE, Vector2i(2, 2)), 12)
	check(diff.get_pixel(0, 0) == Color.RED and diff.get_size() == Vector2i(4, 4), "whole picture flagged")
