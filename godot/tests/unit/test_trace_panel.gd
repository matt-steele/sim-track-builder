## Unit tests for ui/trace_panel.gd.
extends "res://tests/unit_test.gd"

const TracePanel := preload("res://ui/trace_panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## A panel on the stadium.
func _panel() -> VBoxContainer:
	var panel: VBoxContainer = add(TracePanel.new())
	panel.setup(Helpers.stadium())
	return panel


## Points round a circle of radius 80 m, every 15 degrees, as map positions.
func _circle(panel: VBoxContainer) -> void:
	for i in 24:
		var a := deg_to_rad(15.0 * i)
		panel.add_point(Vector2(80.0 * cos(a), 80.0 * sin(a)))


func test_build_shows_the_idle_hint_and_nothing_to_fit() -> void:
	var panel := _panel()
	check(panel.status_label.text == TracePanel.IDLE_TEXT, "hint " + panel.status_label.text)
	check(panel.closed_toggle.button_pressed, "closed by default")
	check(panel.fit_button.disabled and panel.remove_button.disabled and panel.clear_button.disabled, "buttons live")
	check(not panel.tracing(), "tracing at start")


func test_tracing_toggles_and_tells_the_card() -> void:
	var panel := _panel()
	var changes: Array = []
	panel.selection_changed.connect(func() -> void: changes.append(true))
	panel.trace_button.toggled.emit(true)
	check(panel.tracing() and changes.size() == 1, "tracing")
	panel.set_tracing(false)
	check(not panel.tracing() and changes.size() == 2, "stopped")


func test_add_point_skips_repeats_and_counts() -> void:
	var panel := _panel()
	panel.set_tracing(true)
	panel.add_point(Vector2(0, 0))
	panel.add_point(Vector2(0.1, 0))
	panel.add_point(Vector2(30, 0))
	check(panel.points.size() == 2, "repeat kept")
	check(panel.status_label.text == TracePanel.status_text(2, true), "status")
	check(not panel.remove_button.disabled and panel.fit_button.disabled, "buttons")


func test_remove_last_point_and_clear() -> void:
	var panel := _panel()
	_circle(panel)
	panel.remove_last_point()
	check(panel.points.size() == 23, "not removed")
	panel.clear_points()
	check(panel.points.is_empty(), "not cleared")
	panel.remove_last_point()
	check(panel.points.is_empty(), "removing from none")


func test_fit_replaces_the_layout_and_starts_over() -> void:
	var panel := _panel()
	var notices: Array[String] = []
	panel.noticed.connect(func(m: String) -> void: notices.append(m))
	panel.set_tracing(true)
	_circle(panel)
	check(not panel.fit_button.disabled, "fit disabled")
	check(panel.fit(), "fit refused")
	check(panel.points.is_empty() and not panel.tracing(), "not reset")
	check(notices.size() == 1 and notices[0].begins_with("Traced"), "notice")
	check(panel.session.loop_state()["closed"], "not a circuit")
	check(panel.session.undo(), "no undo step")


func test_fit_reports_a_refusal_and_keeps_the_points() -> void:
	var panel := _panel()
	var errors: Array[String] = []
	panel.failed.connect(func(m: String) -> void: errors.append(m))
	panel.add_point(Vector2(0, 0))
	check(not panel.fit(), "fit accepted")
	check(errors.size() == 1 and panel.points.size() == 1, "refusal")


func test_status_text_counts_and_asks_for_enough() -> void:
	var needed := TrackSession.trace_min_points()
	check(TracePanel.status_text(0, false) == TracePanel.IDLE_TEXT, "idle")
	check(TracePanel.status_text(1, true).ends_with(TracePanel.NEEDS_TEXT % needed), "needs more")
	check(TracePanel.status_text(needed, true) == TracePanel.TRACING_TEXT % needed, "enough")
	check(TracePanel.status_text(2, false).begins_with("Click along the middle"), "kept points")


func test_refresh_follows_the_points() -> void:
	var panel := _panel()
	panel.points = PackedVector2Array([Vector2.ZERO, Vector2(50, 0), Vector2(50, 50)])
	panel.refresh()
	check(not panel.fit_button.disabled and not panel.clear_button.disabled, "buttons")
