## Load-time check for the road UV2 pass on a Larkspur-sized road (STBG-29): the lap, racing line
## spacing and road width of Larkspur Downs, so a slower search shows up here before a track load.
extends "res://tests/unit_test.gd"

const Space := preload("res://addons/stbg_runtime/loader/track_space.gd")
const Budget := preload("res://addons/stbg_runtime/loader/runtime_budget.gd")

## Larkspur Downs: 3219 m closed lap, racing line sample every 2 m.
const LAP_M := 3219.0
const SAMPLES := 1597
## Rings of road vertices round the lap (one per 2 m) and vertices across a 12 m wide road.
const RINGS := 1610
const ACROSS := 13
const ROAD_WIDTH_M := 12.0
## Rolling hills: height change of the lap, metres, and how many hills it has.
const HILL_M := 5.0
const HILLS := 3.0
## The road grid over the lap: a column every 2 m, a row every metre across 24 m.
const GRID := {"columns": 1610, "rows": 24, "along_spacing_m": 2.0, "across_min_m": -12.0, "across_spacing_m": 1.0}
## Microseconds in a millisecond.
const USEC_PER_MS := 1000.0


## The lap's racing line and a road mesh's vertices round it, as `{"line", "positions"}`.
func _larkspur_sized() -> Dictionary:
	var radius := LAP_M / TAU
	var samples := []
	for i in range(SAMPLES):
		var angle := TAU * i / SAMPLES
		var height := HILL_M * sin(angle * HILLS)
		samples.append({"distance_m": LAP_M * i / SAMPLES, "position": [radius * cos(angle), height, radius * sin(angle)], "forward": [-sin(angle), 0.0, cos(angle)], "up": [0.0, 1.0, 0.0]})
	var line := Space.prepare(samples, func(position: Array) -> Vector3: return Vector3(position[0], position[1], position[2]), true, LAP_M)
	var positions := PackedVector3Array()
	for ring in range(RINGS):
		var angle := TAU * ring / RINGS
		for across in range(ACROSS):
			# Inside the circle is to the right of the line.
			var offset := ROAD_WIDTH_M * (float(across) / (ACROSS - 1) - 0.5)
			var at := radius - offset
			positions.append(Vector3(at * cos(angle), HILL_M * sin(angle * HILLS), at * sin(angle)))
	return {"line": line, "positions": positions}


func test_uv2_for_a_larkspur_sized_road_loads_within_budget() -> void:
	var scene := _larkspur_sized()
	var began := Time.get_ticks_usec()
	var uv2 := Space.uv2_for(scene["line"], GRID, scene["positions"], Vector3.ZERO)
	var took_ms := float(Time.get_ticks_usec() - began) / USEC_PER_MS
	print("ROAD_UV2_LOAD ms=%.0f vertices=%d" % [took_ms, uv2.size()])
	check(uv2.size() == RINGS * ACROSS, "one coordinate per vertex")
	check(took_ms < Budget.ROAD_UV2_LOAD_MS, "took %.0f ms, over the %.0f ms budget" % [took_ms, Budget.ROAD_UV2_LOAD_MS])
	# The result is right, not just quick: the first ring sits at the start of the lap.
	check_near(uv2[ACROSS / 2].x, 0.5 / GRID["columns"], "start of the lap", 0.001)
