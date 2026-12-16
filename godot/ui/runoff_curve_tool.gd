## The draw-a-curve tool of the drivable areas card (T-223): the user picks a surface and
## clicks an open curve beside the track; "Make" then asks the session to join the curve's
## ends to the nearest boundary (the track edge, or the outer edge of an existing area)
## and add the area. The tool only remembers the clicks; the panel owns the selection.
extends RefCounted

## The surface (save name) of the area being drawn; empty while the tool is idle.
var surface := ""
## The curve's clicks so far, map metres, in the order they were made.
var points := PackedVector2Array()


## Starts drawing an area of `curve_surface`, forgetting any earlier clicks.
func begin(curve_surface: String) -> void:
	surface = curve_surface
	points = PackedVector2Array()


## Whether a curve is being drawn.
func active() -> bool:
	return surface != ""


## Forgets the curve being drawn.
func cancel() -> void:
	surface = ""
	points = PackedVector2Array()


## Adds a click at `at` to the curve.
func add_point(at: Vector2) -> void:
	points.append(at)


## Drops the last click, if any.
func undo_point() -> void:
	if not points.is_empty():
		points.remove_at(points.size() - 1)


## Whether the curve has enough clicks to make (the session says how many).
func can_make() -> bool:
	return active() and points.size() >= TrackSession.runoff_curve_min_clicks()


## Makes the area from the clicks and stops the tool; returns the session's `{id, error}`.
## A refused curve stops the tool too, so the panel can report and start again.
func make(session: TrackSession) -> Dictionary:
	var result: Dictionary = session.add_runoff_curve_at(surface, points)
	cancel()
	return result
