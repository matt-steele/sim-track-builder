## Unit tests for tests/perf/edit_timer.gd.
extends "res://tests/unit_test.gd"

const EditTimer := preload("res://tests/perf/edit_timer.gd")
const Helpers := preload("res://tests/helpers.gd")
const MapArea := preload("res://ui/map_area.gd")


func test_best_ms_calls_the_action_each_run_and_returns_a_time() -> void:
	var calls := [0]
	var ms := EditTimer.best_ms(func() -> void: calls[0] += 1, 3)
	check(calls[0] == 3, "ran %d times" % calls[0])
	check(ms >= 0.0 and ms < 1000.0, "odd time %s" % ms)
	# Fewer than one run still measures once, so the result is always a real time.
	check(EditTimer.best_ms(func() -> void: calls[0] += 1, 0) < INF and calls[0] == 4, "no run")


func test_crowd_adds_kerbs_and_areas() -> void:
	var session := Helpers.stadium()
	check(EditTimer.crowd(session) == "", "refused")
	check(not session.kerbs().is_empty() and not session.runoff_views().is_empty(), "nothing added")


func test_kerb_nudge_edits_the_first_kerb_differently_each_call() -> void:
	var session := Helpers.stadium()
	EditTimer.crowd(session)
	var nudge := EditTimer.kerb_nudge(session)
	var count: int = session.kerbs().size()
	var before: Dictionary = session.kerbs()[0]
	nudge.call()
	var once: Dictionary = session.kerbs()[0]
	nudge.call()
	var twice: Dictionary = session.kerbs()[0]
	check(once["outer"][0] != before["outer"][0], "first call changed nothing")
	check(twice["outer"][0] != once["outer"][0], "second call repeated the first")
	check(session.kerbs().size() == count, "kerb count changed")


func test_kerb_nudge_without_kerbs_does_nothing() -> void:
	var session := Helpers.stadium()
	var modified: bool = session.is_modified()
	EditTimer.kerb_nudge(session).call()
	check(session.kerbs().is_empty() and session.is_modified() == modified, "edited a track with no kerbs")


func test_area_nudge_moves_the_first_area_point_differently_each_call() -> void:
	var session := Helpers.stadium()
	EditTimer.crowd(session)
	var nudge := EditTimer.area_nudge(session)
	var before: Vector2 = session.runoff_handles()[0]["at"]
	nudge.call()
	var once: Vector2 = session.runoff_handles()[0]["at"]
	nudge.call()
	var twice: Vector2 = session.runoff_handles()[0]["at"]
	check(once != before, "first call changed nothing")
	check(twice != once, "second call repeated the first")


func test_area_nudge_without_areas_does_nothing() -> void:
	var session := Helpers.stadium()
	var modified: bool = session.is_modified()
	EditTimer.area_nudge(session).call()
	check(session.is_modified() == modified, "edited a track with no areas")


func test_road_nudge_changes_the_first_straight_differently_each_call() -> void:
	var session := Helpers.stadium()
	var length := func() -> float:
		for field: Dictionary in session.fields(0):
			if field["name"] == EditTimer.ROAD_FIELD:
				return float(field["value"])
		return NAN
	var before: float = length.call()
	var nudge := EditTimer.road_nudge(session)
	nudge.call()
	var once: float = length.call()
	nudge.call()
	check(once != before and length.call() != once, "lengths %s %s %s" % [before, once, length.call()])


func test_road_nudge_without_a_length_does_nothing() -> void:
	var session := Helpers.stadium()
	session.change_kind(0, "corner")
	var modified: bool = session.is_modified()
	EditTimer.road_nudge(session).call()
	check(session.is_modified() == modified, "edited a track whose first element has no length")


func test_edit_of_runs_the_nudge_then_the_refresh() -> void:
	var main: Control = add(load("res://main.tscn").instantiate())
	var calls := [0]
	EditTimer.edit_of(main, func() -> void: calls[0] += 1).call()
	check(calls[0] == 1, "nudge ran %d times" % calls[0])


func test_measure_times_every_key_and_leaves_the_map_showing() -> void:
	var main: Control = add(load("res://main.tscn").instantiate())
	EditTimer.crowd(main.session)
	var times := EditTimer.measure(main, 1)
	for key in EditTimer.KEYS:
		check(times.has(key) and times[key] >= 0.0, "missing %s" % key)
	check(times.size() == EditTimer.KEYS.size(), "extra entries")
	check(main.map_area.current == MapArea.View.MAP, "left another view showing")


func test_report_lists_every_key_in_order() -> void:
	var line := EditTimer.report({
		"map_select_ms": 1.26, "map_edit_ms": 20.0, "preview_edit_ms": 300.04,
		"preview_area_edit_ms": 40.0, "preview_road_edit_ms": 99.95,
	})
	var expected := "EDIT_TIMING map_select_ms=1.3 map_edit_ms=20.0 preview_edit_ms=300.0"
	expected += " preview_area_edit_ms=40.0 preview_road_edit_ms=100.0"
	check(line == expected, line)
