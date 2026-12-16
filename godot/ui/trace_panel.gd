## Tracing the layout over the background photo (T-147), a section of the Background
## photo card: while tracing, clicks on the map drop points along the road, and Fit
## layout replaces the layout with straights and corners fitted to them (one undo
## step). The points live here until they are fitted or cleared; the view only draws
## them and reports clicks.
extends "res://ui/panel.gd"

## Words shown in the section.
const HEADING_TEXT := "Trace the road"
const START_TEXT := "Trace the road"
const FIT_TEXT := "Fit layout"
const REMOVE_TEXT := "Remove last point"
const CLEAR_TEXT := "Clear"
const CLOSED_TEXT := "Closed circuit"
const IDLE_TEXT := "Click along the road on the photo and the app fits straights and corners to it. Fitting replaces the layout and what is placed on it; Undo brings it back."
const TRACING_TEXT := "Click along the middle of the road in driving order, every 20 to 40 m and closer in corners. %d points."
const NEEDS_TEXT := " Fit needs at least %d."

## A fitted trace said what it made (shown like Auto-close's message).
signal noticed(message: String)

var trace_button := Button.new()
var status_label := Label.new()
var closed_toggle := CheckButton.new()
var remove_button := Button.new()
var clear_button := Button.new()
var fit_button := Button.new()
## The points clicked so far, map metres, in driving order.
var points := PackedVector2Array()


func _build() -> void:
	add_child(heading(HEADING_TEXT))
	reserve_lines(status_label)
	add_child(status_label)
	trace_button.toggle_mode = true
	trace_button.text = START_TEXT
	trace_button.toggled.connect(set_tracing)
	add_child(trace_button)
	closed_toggle.text = CLOSED_TEXT
	closed_toggle.button_pressed = true
	add_child(closed_toggle)
	var row := HBoxContainer.new()
	remove_button.text = REMOVE_TEXT
	remove_button.pressed.connect(remove_last_point)
	clear_button.text = CLEAR_TEXT
	clear_button.pressed.connect(clear_points)
	row.add_child(remove_button)
	row.add_child(clear_button)
	add_child(row)
	fit_button.text = FIT_TEXT
	fit_button.pressed.connect(fit)
	add_child(fit_button)


## Whether map clicks drop trace points.
func tracing() -> bool:
	return trace_button.button_pressed


## Starts or stops tracing. The points stay until they are fitted or cleared.
func set_tracing(on: bool) -> void:
	trace_button.set_pressed_no_signal(on)
	refresh()
	selection_changed.emit()


## Adds a point at map position `at`, unless it is too close to the last one.
func add_point(at: Vector2) -> void:
	if not points.is_empty() and at.distance_to(points[points.size() - 1]) < TrackSession.trace_min_spacing_m():
		return
	points.append(at)
	refresh()
	selection_changed.emit()


## Takes back the last point.
func remove_last_point() -> void:
	if not points.is_empty():
		points.remove_at(points.size() - 1)
	refresh()
	selection_changed.emit()


## Forgets every point.
func clear_points() -> void:
	points = PackedVector2Array()
	refresh()
	selection_changed.emit()


## Replaces the layout with one fitted to the points. On success the points are
## forgotten, tracing stops and what was made is told.
func fit() -> bool:
	var result: Dictionary = session.fit_trace(points, closed_toggle.button_pressed)
	if not report(result["error"]):
		return false
	points = PackedVector2Array()
	set_tracing(false)
	noticed.emit(result["notice"])
	return true


## What the status line says for `count` points, while tracing or not.
static func status_text(count: int, is_tracing: bool) -> String:
	if not is_tracing and count == 0:
		return IDLE_TEXT
	var text := TRACING_TEXT % count
	var needed := TrackSession.trace_min_points()
	return text + (NEEDS_TEXT % needed if count < needed else "")


func refresh() -> void:
	status_label.text = status_text(points.size(), tracing())
	var has_points := not points.is_empty()
	remove_button.disabled = not has_points
	clear_button.disabled = not has_points
	fit_button.disabled = points.size() < TrackSession.trace_min_points()
