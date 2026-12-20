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


## Every tile's floats of a `build` result, joined.
func _flat(built: Dictionary) -> PackedFloat32Array:
	var all := PackedFloat32Array()
	for key: Vector2i in built["tiles"]:
		all.append_array(built["tiles"][key])
	return all


func test_tier_names_run_near_to_far() -> void:
	check(Tiers.tier_names() == Array(["near", "mid"], TYPE_STRING, "", null), "names")


func test_tier_ranges_overlap_so_they_can_fade() -> void:
	for i in range(Tiers.TIERS.size() - 1):
		check(Tiers.TIERS[i][Tiers.KEY_END_M] > Tiers.TIERS[i + 1][Tiers.KEY_BEGIN_M], "tier %d overlaps the next" % i)


func test_unit_is_repeatable_and_in_range() -> void:
	check(Tiers.unit(3, 4, 5) == Tiers.unit(3, 4, 5), "repeatable")
	check(Tiers.unit(3, 4, 5) != Tiers.unit(3, 5, 5), "varies")
	for i in range(50):
		var value := Tiers.unit(i, i * 7, 1)
		check(value >= 0.0 and value < 1.0, "range %f" % value)


func test_unit_draws_for_one_patch_are_not_correlated() -> void:
	# The x and z draws of the same patch must not move together, or patches form rows.
	var sx := 0.0
	var sz := 0.0
	var sxz := 0.0
	var sxx := 0.0
	var szz := 0.0
	var n := 400
	for i in range(n):
		var x := Tiers.unit(i / 20, i % 20, 1) - 0.5
		var z := Tiers.unit(i / 20, i % 20, 2) - 0.5
		sx += x
		sz += z
		sxz += x * z
		sxx += x * x
		szz += z * z
	var corr := (sxz - sx * sz / n) / sqrt((sxx - sx * sx / n) * (szz - sz * sz / n))
	check(absf(corr) < 0.2, "correlation %f" % corr)


func test_instance_floats_hold_the_transform_then_the_colour() -> void:
	var floats := Tiers.instance_floats(0.0, 2.0, 3.0, Vector3(1, 2, 3), PackedByteArray([255, 0, 51, 255]))
	check(floats.size() == Tiers.FLOATS_PER_INSTANCE, "size")
	check(is_equal_approx(floats[0], 2.0) and floats[3] == 1.0, "x row")
	check(floats[5] == 3.0 and floats[7] == 2.0, "y row")
	check(is_equal_approx(floats[10], 2.0) and floats[11] == 3.0, "z row")
	check(floats[12] == 1.0 and floats[13] == 0.0 and is_equal_approx(floats[14], 0.2), "colour")


func test_patches_in_follows_density_area_and_the_draw() -> void:
	var tier := {Tiers.KEY_STRIDE: 2, Tiers.KEY_PER_M2: 0.5}
	# A full 2 m cell stepped by 2 covers 16 m2: 8 patches.
	check(Tiers.patches_in(tier, 255, 2.0, 0.99) == 8, "full")
	# Half full wants 3.98: the draw rounds it up or down.
	var half := Tiers.patches_in(tier, 127, 2.0, 0.0)
	check(half == 4 and Tiers.patches_in(tier, 127, 2.0, 0.99) == 3, "rounded by the draw")
	check(Tiers.patches_in(tier, 0, 2.0, 0.0) == 0, "bare")


func test_build_counts_follow_each_tiers_stride_and_density() -> void:
	# Full cells: near 12 cells x 4 m2 x 1.5; mid 4 stepped cells x 16 m2 x 0.3, each rounded by its draw.
	var near: int = _build(Tiers.TIERS[0], 255)["count"]
	var mid: int = _build(Tiers.TIERS[1], 255)["count"]
	check(near >= 72 and near <= 84, "near %d" % near)
	check(mid >= 16 and mid <= 24, "mid %d" % mid)


func test_build_makes_a_buffer_of_the_counted_instances_over_the_ground() -> void:
	var built := _build(Tiers.TIERS[0], 255)
	var buffer := _flat(built)
	built["buffer"] = buffer
	check(buffer.size() == built["count"] * Tiers.FLOATS_PER_INSTANCE, "buffer size")
	# Every instance stands 2 m up and inside the grid placed at (10, 20).
	for i in range(built["count"]):
		var at: int = i * Tiers.FLOATS_PER_INSTANCE
		check(built["buffer"][at + 7] == 2.0, "ground height")
		# Samples are cell centres, so the grid reaches half a cell before the first one.
		check(built["buffer"][at + 3] >= 10.0 - CELL_M * 0.5 and built["buffer"][at + 11] >= 20.0 - CELL_M * 0.5, "inside the grid")


func test_build_grows_nothing_where_density_is_zero() -> void:
	check(_build(Tiers.TIERS[0], 0)["count"] == 0, "bare")
	check(_build(Tiers.TIERS[0], 0)["tiles"].is_empty(), "no tiles")


func test_a_thinner_cell_holds_fewer_instances() -> void:
	check(_build(Tiers.TIERS[0], 128)["count"] < _build(Tiers.TIERS[0], 255)["count"], "half density")


func test_blade_height_follows_the_height_map_in_every_tier() -> void:
	var near := _flat(_build(Tiers.TIERS[0], 255))
	var mid := _flat(_build(Tiers.TIERS[1], 255))
	check(is_equal_approx(near[5], Tiers.MAX_HEIGHT_M), "near height")
	check(is_equal_approx(mid[5], Tiers.MAX_HEIGHT_M), "mid height: wider patches, not taller blades")


func test_ground_at_interpolates_and_clamps() -> void:
	var ground := PackedFloat32Array([0.0, 4.0, 0.0, 4.0])
	check_near(Tiers.ground_at(ground, 2, 2, 2.0, 1.0, 0.0), 2.0, "halfway along x")
	check_near(Tiers.ground_at(ground, 2, 2, 2.0, 2.0, 2.0), 4.0, "far corner")
	check_near(Tiers.ground_at(ground, 2, 2, 2.0, 99.0, -5.0), 4.0, "clamped")
	check_near(Tiers.ground_at(PackedFloat32Array([3.0]), 1, 1, 2.0, 1.0, 1.0), 3.0, "one sample")


func test_a_jittered_blade_sits_on_the_interpolated_slope() -> void:
	# Ground rises 1 m per cell along x, so height equals the grid x of the blade.
	var ground := PackedFloat32Array()
	for cell in range(WIDTH * ROWS):
		ground.append(float(cell % WIDTH) * CELL_M)
	var maps := _maps(255)
	var built := Tiers.build(Tiers.TIERS[1], maps[0], maps[1], maps[2], ground, WIDTH, ROWS, CELL_M, Vector3.ZERO)
	var buffer := _flat(built)
	check(built["count"] > 0, "a mid patch")
	for i in range(built["count"]):
		var at: int = i * Tiers.FLOATS_PER_INSTANCE
		var x := clampf(buffer[at + 3], 0.0, float(WIDTH - 1) * CELL_M)
		check_near(buffer[at + 7], x, "height at x")


func test_tiles_keep_their_instances_local() -> void:
	var tier := Tiers.TIERS[0].duplicate()
	tier[Tiers.KEY_TILE_M] = 2.0
	var maps := _maps(255)
	var built := Tiers.build(tier, maps[0], maps[1], maps[2], maps[3], WIDTH, ROWS, CELL_M, Vector3.ZERO)
	check(built["tiles"].size() > 1, "split into tiles")
	for key: Vector2i in built["tiles"]:
		var buffer: PackedFloat32Array = built["tiles"][key]
		for at in range(0, buffer.size(), Tiers.FLOATS_PER_INSTANCE):
			check(floori(buffer[at + 3] / 2.0) == key.x and floori(buffer[at + 11] / 2.0) == key.y, "instance in its tile")


func test_a_tier_over_budget_keeps_to_its_limit() -> void:
	var tier := Tiers.TIERS[0].duplicate()
	tier[Tiers.KEY_MAX] = 10
	var maps := _maps(255)
	# 12 full 2 m cells at 1.5 patches a square metre want 72.
	check(is_equal_approx(Tiers.keep_share(tier, maps[0], WIDTH, ROWS, CELL_M), 10.0 / 72.0), "share")
	var built := Tiers.build(tier, maps[0], maps[1], maps[2], maps[3], WIDTH, ROWS, CELL_M, Vector3.ZERO)
	check(built["count"] <= 10 and built["count"] > 0, "count %d" % built["count"])
	check(Tiers.keep_share(Tiers.TIERS[0], maps[0], WIDTH, ROWS, CELL_M) == 1.0, "within budget keeps all")
