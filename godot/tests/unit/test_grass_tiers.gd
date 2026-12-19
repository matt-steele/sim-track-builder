## Unit tests for addons/stbg_runtime/loader/grass_tiers.gd.
extends "res://tests/unit_test.gd"

const Tiers := preload("res://addons/stbg_runtime/loader/grass_tiers.gd")

## A 4x3 grid of full cells at ground height 2 m, tinted green.
const WIDTH := 4
const ROWS := 3
const CELL_M := 2.0


## The grid's maps as `[density, heights, colours, ground]`, every cell at `fill`.
func _maps(fill: int) -> Array:
	var cells := WIDTH * ROWS
	var bytes := PackedByteArray()
	bytes.resize(cells)
	bytes.fill(fill)
	var colours := PackedByteArray()
	for cell in range(cells):
		colours.append_array(PackedByteArray([255, 128, 0, 255]))
	var ground := PackedFloat32Array()
	ground.resize(cells)
	ground.fill(2.0)
	return [bytes, bytes, colours, ground]


func _build(tier: Dictionary, fill: int) -> Dictionary:
	var maps := _maps(fill)
	return Tiers.build(tier, maps[0], maps[1], maps[2], maps[3], WIDTH, ROWS, CELL_M, Vector3(10.0, 0.0, 20.0))


func test_tier_names_run_near_to_far() -> void:
	check(Tiers.tier_names() == ["near", "mid", "far"] as Array[String], "names")


func test_tier_ranges_overlap_so_they_can_fade() -> void:
	for i in range(Tiers.TIERS.size() - 1):
		check(Tiers.TIERS[i][Tiers.KEY_END_M] > Tiers.TIERS[i + 1][Tiers.KEY_BEGIN_M], "tier %d overlaps the next" % i)


func test_unit_is_repeatable_and_in_range() -> void:
	check(Tiers.unit(3, 4, 5) == Tiers.unit(3, 4, 5), "repeatable")
	check(Tiers.unit(3, 4, 5) != Tiers.unit(3, 5, 5), "varies")
	for i in range(50):
		var value := Tiers.unit(i, i * 7, 1)
		check(value >= 0.0 and value < 1.0, "range %f" % value)


func test_instance_floats_hold_the_transform_then_the_colour() -> void:
	var floats := Tiers.instance_floats(0.0, 2.0, 3.0, Vector3(1, 2, 3), PackedByteArray([255, 0, 51, 255]))
	check(floats.size() == Tiers.FLOATS_PER_INSTANCE, "size")
	check(is_equal_approx(floats[0], 2.0) and floats[3] == 1.0, "x row")
	check(floats[5] == 3.0 and floats[7] == 2.0, "y row")
	check(is_equal_approx(floats[10], 2.0) and floats[11] == 3.0, "z row")
	check(floats[12] == 1.0 and floats[13] == 0.0 and is_equal_approx(floats[14], 0.2), "colour")


func test_build_counts_follow_each_tiers_stride_and_limit() -> void:
	# Full cells: near 12 cells x 4, mid 4 cells x 2, far 1 cell x 1.
	check(_build(Tiers.TIERS[0], 255)["count"] == 48, "near")
	check(_build(Tiers.TIERS[1], 255)["count"] == 8, "mid")
	check(_build(Tiers.TIERS[2], 255)["count"] == 1, "far")


func test_build_makes_a_buffer_of_the_counted_instances_over_the_ground() -> void:
	var built := _build(Tiers.TIERS[0], 255)
	check(built["buffer"].size() == built["count"] * Tiers.FLOATS_PER_INSTANCE, "buffer size")
	# Every instance stands 2 m up and inside the grid placed at (10, 20).
	for i in range(built["count"]):
		var at: int = i * Tiers.FLOATS_PER_INSTANCE
		check(built["buffer"][at + 7] == 2.0, "ground height")
		check(built["buffer"][at + 3] >= 10.0 and built["buffer"][at + 11] >= 20.0, "inside the grid")


func test_build_grows_nothing_where_density_is_zero() -> void:
	check(_build(Tiers.TIERS[0], 0)["count"] == 0, "bare")
	check(_build(Tiers.TIERS[0], 0)["buffer"].is_empty(), "empty buffer")


func test_a_thinner_cell_holds_fewer_instances() -> void:
	check(_build(Tiers.TIERS[0], 128)["count"] == 24, "half density")


func test_blade_height_follows_the_height_map_and_tier_scale() -> void:
	var near := _build(Tiers.TIERS[0], 255)["buffer"]
	var mid := _build(Tiers.TIERS[1], 255)["buffer"]
	check(is_equal_approx(near[5], Tiers.MAX_HEIGHT_M), "near height")
	check(is_equal_approx(mid[5], Tiers.MAX_HEIGHT_M * Tiers.TIERS[1][Tiers.KEY_SCALE]), "mid height")
