## Measures how long the editor takes to react to an edit (T-161): the time from an
## edit reaching the session to every card and view being refreshed from it. Used by
## tests/perf/edit_timing.gd (run by scripts/time-edit.sh), so the numbers in
## claude_log/archive/perf/ can be repeated on any track and CI can hold a budget.
extends RefCounted

const MapArea := preload("res://ui/map_area.gd")

## Runs of each measurement; the best one is reported, because noise only ever adds time.
const DEFAULT_RUNS := 10
## Microseconds in a millisecond.
const USEC_PER_MS := 1000.0
## How far each run moves the kerb end from where it began, metres: enough to be a real
## edit, too little to move the kerb off its edge. Each run uses a different multiple.
const NUDGE_M := 0.01
## The nudge multiples cycle through this many steps, so no two runs in a row repeat an edit.
const NUDGE_STEPS := 7
## The measurements, in report order: a selection on the map (a refresh with no edit),
## an edit on the map, the same edit with the 3D preview showing, then with the preview
## showing a drivable area point moved and a straight's length changed (T-163).
const KEYS: Array[String] = [
	"map_select_ms", "map_edit_ms", "preview_edit_ms", "preview_area_edit_ms", "preview_road_edit_ms",
]
## The field a road edit changes, on the first element when it has one (a straight).
const ROAD_FIELD := "lengthM"
## The line the report starts with, which scripts/time-edit.sh looks for.
const REPORT_PREFIX := "EDIT_TIMING"


## The shortest time `action` took over `runs` calls (at least one), milliseconds.
static func best_ms(action: Callable, runs: int) -> float:
	var best := INF
	for run in maxi(runs, 1):
		var began := Time.get_ticks_usec()
		action.call()
		best = minf(best, float(Time.get_ticks_usec() - began) / USEC_PER_MS)
	return best


## Fills `session`'s track with default kerbs and drivable areas, so a plain circuit
## becomes one with many elements. Returns "" or the reason it could not.
static func crowd(session: TrackSession) -> String:
	var error: String = session.place_default_kerbs()
	if error != "":
		return error
	return session.place_default_areas()


## An edit to repeat: each call moves the first kerb's start a little along its edge.
## With no kerbs the action does nothing, and the timings then show a refresh alone.
static func kerb_nudge(session: TrackSession) -> Callable:
	var kerbs: Array = session.kerbs()
	if kerbs.is_empty():
		return func() -> void: pass
	var id: String = kerbs[0]["id"]
	var outer: PackedVector2Array = kerbs[0]["outer"]
	var along: Vector2 = (outer[1] - outer[0]).normalized()
	var step := [0]
	return func() -> void:
		step[0] = (step[0] + 1) % NUDGE_STEPS
		session.move_kerb_end(id, true, outer[0] + along * NUDGE_M * (step[0] + 1))


## An edit to repeat: each call moves the first drivable area's first point a little.
## With no areas the action does nothing.
static func area_nudge(session: TrackSession) -> Callable:
	var handles: Array = session.runoff_handles()
	if handles.is_empty():
		return func() -> void: pass
	var id: String = handles[0]["id"]
	var at: Vector2 = handles[0]["at"]
	var step := [0]
	return func() -> void:
		step[0] = (step[0] + 1) % NUDGE_STEPS
		session.move_runoff_handle(id, at + Vector2.ONE * NUDGE_M * (step[0] + 1))


## An edit to repeat: each call changes the first element's length a little, when it has
## a length field (a straight). Otherwise the action does nothing.
static func road_nudge(session: TrackSession) -> Callable:
	var length := NAN
	for field: Dictionary in session.fields(0):
		if field["name"] == ROAD_FIELD and field["value"] != null:
			length = float(field["value"])
	if is_nan(length):
		return func() -> void: pass
	var step := [0]
	return func() -> void:
		step[0] = (step[0] + 1) % NUDGE_STEPS
		session.set_field(0, ROAD_FIELD, length + NUDGE_M * (step[0] + 1))


## `nudge` followed by the refresh the editor runs after every edit.
static func edit_of(main: Control, nudge: Callable) -> Callable:
	return func() -> void:
		nudge.call()
		main.on_edited()


## Times the editor window `main` on its current track: a dictionary with one
## number of milliseconds per entry of KEYS. Leaves the map showing.
static func measure(main: Control, runs := DEFAULT_RUNS) -> Dictionary:
	var edit := edit_of(main, kerb_nudge(main.session))
	var times := {}
	# On the map, the view the editor opens in.
	main.map_area.show_view(MapArea.View.MAP)
	times[KEYS[0]] = best_ms(main.refresh, runs)
	times[KEYS[1]] = best_ms(edit, runs)
	# With the 3D preview showing, where each edit also redraws the meshes.
	main.map_area.show_view(MapArea.View.PREVIEW)
	times[KEYS[2]] = best_ms(edit, runs)
	times[KEYS[3]] = best_ms(edit_of(main, area_nudge(main.session)), runs)
	times[KEYS[4]] = best_ms(edit_of(main, road_nudge(main.session)), runs)
	main.map_area.show_view(MapArea.View.MAP)
	return times


## The one-line report of `times` (from `measure`): the prefix, then `key=value` pairs
## in KEYS order, milliseconds to one decimal place.
static func report(times: Dictionary) -> String:
	var parts: Array[String] = [REPORT_PREFIX]
	for key in KEYS:
		parts.append("%s=%.1f" % [key, times[key]])
	return " ".join(parts)
