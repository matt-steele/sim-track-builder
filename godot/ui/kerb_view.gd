## The map with kerbs on it (T-020): every kerb is drawn on the road's edge strip in
## red and white blocks, one per metre, tapering at its ends. While kerb editing is on,
## each kerb's ends show as handles; a left press on one claims the drag (so it slides
## that end along the edge instead of panning), a press on a kerb's strip selects it,
## and a click while adding reports where. The view only reports what the user did;
## the Kerbs card edits.
extends "res://ui/photo_view.gd"

## Kerb `id` was pressed (to select it).
signal kerb_picked(id: String)
## Kerb `id`'s start (`at_start`) or end was dragged to map position `at`, metres.
signal kerb_end_moved(id: String, at_start: bool, at: Vector2)
## The map was clicked at map position `at` while a kerb is being added.
signal kerb_tapped(at: Vector2)

## Colours: the two paint blocks, the selected kerb's outline, and the end handles.
const KERB_RED := Color(0.8, 0.12, 0.1)
const KERB_WHITE := Color(0.93, 0.93, 0.9)
const KERB_SELECTED := Color(0.3, 0.55, 1.0)
const KERB_HANDLE_FILL := Color(0.12, 0.14, 0.18)
## End handle radius, outline width, and how close a press must be to pick an end or a
## kerb, pixels.
const KERB_HANDLE_PX := 7.0
const KERB_OUTLINE_PX := 2.0
const KERB_PICK_PX := 10.0
## A quad's two triangles, as corner numbers (inner, outer, outer next, inner next).
const QUAD_TRIANGLES: Array[int] = [0, 1, 2, 0, 2, 3]

## The kerbs as TrackSession.kerbs() gives them.
var _kerbs: Array = []
## Every kerb's red and white blocks as one triangle array in map metres, built when
## the kerbs are taken and drawn under the camera's transform, so a pan or zoom frame
## converts no points (T-163): `points`, `colours` and `indices`.
var _stripes := {}
## Whether kerb ends are shown and draggable, set by the editor from the card.
var kerb_editing := false
## The selected kerb's id, and whether the next map click adds a kerb.
var kerb_selected := ""
var kerb_adding := false
## The kerb end being dragged: its kerb's id (empty for none) and whether it is the start.
var _kerb_drag := ""
var _kerb_drag_start := false


## Shows the layout, its other layers and its kerbs.
func show_session(track_session: TrackSession) -> void:
	super.show_session(track_session)
	_kerbs = track_session.kerbs()
	_stripes = stripe_arrays(_kerbs)


## The red and white blocks of `kerbs` (TrackSession.kerbs()) as one triangle array in
## map metres: a quad of four corners per metre, two triangles each, colours alternating
## along each kerb. Flat quads (tapered ends) are left out.
static func stripe_arrays(kerbs: Array) -> Dictionary:
	var points := PackedVector2Array()
	var colours := PackedColorArray()
	var indices := PackedInt32Array()
	for kerb: Dictionary in kerbs:
		var inner: PackedVector2Array = kerb["inner"]
		var outer: PackedVector2Array = kerb["outer"]
		for i in range(inner.size() - 1):
			var quad := PackedVector2Array([inner[i], outer[i], outer[i + 1], inner[i + 1]])
			if is_flat(quad):
				continue
			var first := points.size()
			points.append_array(quad)
			for k in QUAD_TRIANGLES:
				indices.append(first + k)
			var colour := KERB_RED if i % 2 == 0 else KERB_WHITE
			for k in quad.size():
				colours.append(colour)
	return {"points": points, "colours": colours, "indices": indices}


## The kerb end under `pixel` as `{id, start}`, or empty when none is (or editing is off).
func kerb_end_under(pixel: Vector2) -> Dictionary:
	if not kerb_editing:
		return {}
	for kerb: Dictionary in _kerbs:
		var outer: PackedVector2Array = kerb["outer"]
		for at_start in [true, false]:
			var end := outer[0] if at_start else outer[outer.size() - 1]
			if camera.to_view(end).distance_to(pixel) <= KERB_PICK_PX:
				return {"id": kerb["id"], "start": at_start}
	return {}


## The id of the kerb whose strip is under `pixel`, or empty (or when editing is off).
func kerb_under(pixel: Vector2) -> String:
	if not kerb_editing or session == null:
		return ""
	return session.kerb_at(camera.to_map(pixel), metres(KERB_PICK_PX))


## A click adds a kerb while adding; otherwise as the photo view does.
func click(pixel: Vector2, track_session: TrackSession) -> void:
	if kerb_adding:
		kerb_tapped.emit(camera.to_map(pixel))
	else:
		super.click(pixel, track_session)


func _gui_input(event: InputEvent) -> void:
	if not _handle_kerb_drag(event):
		super._gui_input(event)


## Handles a press on a kerb end or strip, the end drag that follows and its release.
## Returns true if used.
func _handle_kerb_drag(event: InputEvent) -> bool:
	var button := event as InputEventMouseButton
	if button != null and button.button_index == MOUSE_BUTTON_LEFT:
		if not button.pressed:
			var was_dragging := _kerb_drag != ""
			_kerb_drag = ""
			return was_dragging
		var end := kerb_end_under(button.position)
		if not end.is_empty():
			_kerb_drag = end["id"]
			_kerb_drag_start = end["start"]
			kerb_picked.emit(_kerb_drag)
			return true
		var id := "" if kerb_adding else kerb_under(button.position)
		if id != "":
			kerb_picked.emit(id)
		return id != ""
	var motion := event as InputEventMouseMotion
	if motion != null and _kerb_drag != "":
		kerb_end_moved.emit(_kerb_drag, _kerb_drag_start, camera.to_map(motion.position))
		return true
	return false


## Kerbs are part of the road, so they go under every other overlay (the racing line,
## the pit lane and terrain handles).
func _draw_overlays() -> void:
	if layer_drawn(MapLayers.KERBS, kerb_editing):
		_draw_stripes()
		for kerb: Dictionary in _kerbs:
			_draw_kerb(kerb)
	super._draw_overlays()


## Draws every kerb's blocks in one call, under the camera's transform.
func _draw_stripes() -> void:
	var indices: PackedInt32Array = _stripes.get("indices", PackedInt32Array())
	if indices.is_empty():
		return
	draw_set_transform_matrix(camera.transform())
	RenderingServer.canvas_item_add_triangle_array(get_canvas_item(), indices, _stripes["points"], _stripes["colours"])
	draw_set_transform_matrix(Transform2D.IDENTITY)


## Draws one kerb's editing marks (its blocks are drawn by `_draw_stripes`): while
## editing, its outline if selected and its end handles.
func _draw_kerb(kerb: Dictionary) -> void:
	var inner: PackedVector2Array = kerb["inner"]
	var outer: PackedVector2Array = kerb["outer"]
	if not kerb_editing:
		return
	if kerb["id"] == kerb_selected:
		var ring := PackedVector2Array()
		for p in inner:
			ring.append(camera.to_view(p))
		for i in range(outer.size() - 1, -1, -1):
			ring.append(camera.to_view(outer[i]))
		ring.append(ring[0])
		draw_polyline(ring, KERB_SELECTED, KERB_OUTLINE_PX, ANTIALIAS)
	for end in [outer[0], outer[outer.size() - 1]]:
		var centre := camera.to_view(end)
		draw_circle(centre, KERB_HANDLE_PX, KERB_HANDLE_FILL, true, -1.0, ANTIALIAS)
		draw_arc(centre, KERB_HANDLE_PX, 0.0, TAU, 24, KERB_SELECTED if kerb["id"] == kerb_selected else KERB_WHITE, KERB_OUTLINE_PX, ANTIALIAS)


## Whether `quad` covers no area (a tapered end), which draw_colored_polygon refuses.
static func is_flat(quad: PackedVector2Array) -> bool:
	var area := 0.0
	for i in quad.size():
		area += quad[i].cross(quad[(i + 1) % quad.size()])
	return absf(area) < 1e-3
