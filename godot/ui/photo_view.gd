## The map with the background photo (T-015, TRK-13): the photo is drawn under the
## track at its place, turn and opacity. While photo editing is on, its frame shows
## with three handles just outside it, as in the web app: move beside the right edge,
## turn at the top-left corner and scale at the bottom-left. While marking, clicks
## place the two scale marks instead of picking. The view only reports what the
## user did; the Background photo card edits.
extends "res://ui/tree_view.gd"

const PhotoImage := preload("res://ui/photo_image.gd")

## A handle was pressed at map position `at`, starting a drag.
signal photo_drag_started(handle: String, at: Vector2)
## The handle being dragged moved to map position `at`.
signal photo_dragged(at: Vector2)
## The handle drag ended.
signal photo_drag_ended
## The map was clicked at map position `at` while scale marks are being placed.
signal photo_marked(at: Vector2)
## The map was clicked at map position `at` while the road is being traced (T-147).
signal trace_clicked(at: Vector2)

## Colours: the frame, the handles and their icons, and the scale marks.
const FRAME := Color(1, 1, 1, 0.7)
const HANDLE_FILL := Color(0.12, 0.14, 0.18, 0.9)
const HANDLE_RING := Color(1, 1, 1, 0.9)
const MARK := Color(1.0, 0.35, 0.6)
## Colour of the trace points and the line through them, and the first point's ring.
const TRACE := Color(0.2, 0.85, 1.0)
## Radius of a trace point and of the ring round the first one, pixels.
const TRACE_RADIUS_PX := 4.0
const TRACE_START_RING_PX := 8.0
## Distance from the frame out to a handle's centre, the handle's radius and how close
## a press must be to pick it, pixels (the web app's gap).
const HANDLE_GAP_PX := 22.0
const HANDLE_RADIUS_PX := 11.0
const HANDLE_PICK_PX := 14.0
## Width of the frame and mark lines, and the mark dots' radius, pixels.
const FRAME_PX := 1.5
const MARK_RADIUS_PX := 6.0
## Icon drawn in each handle, in the order TrackSession.photo_handles() names them
## (move, turn, scale), and their font size.
const ICONS := ["✥", "⟲", "⤢"]
const ICON_FONT_PX := 14
## Texture coordinates for the corners (bottom-left, bottom-right, top-right, top-left).
const UVS := [Vector2(0, 1), Vector2(1, 1), Vector2(1, 0), Vector2(0, 0)]

## The photo as TrackSession.photo_view() gives it, or empty.
var _photo: Dictionary = {}
## The photo's texture and the asset id it was made from, so it is decoded once per image.
var _photo_texture: ImageTexture
var _photo_asset := ""
## Whether the frame and handles show, whether clicks place marks, and the marks, set
## by the editor from the card.
var photo_editing := false
var photo_marking := false
var photo_marks := PackedVector2Array()
## Whether clicks drop trace points, and the points so far, set by the editor from the card.
var trace_active := false
var trace_points := PackedVector2Array()
## Whether a handle drag is in progress.
var _photo_dragging := false


## Shows the layout, its other layers and the photo, decoding its image when it changed.
func show_session(track_session: TrackSession) -> void:
	super.show_session(track_session)
	_photo = track_session.photo_view()
	var asset: String = _photo.get("asset_id", "")
	if asset != _photo_asset:
		# A new image (or none): drop the old texture so its memory is released.
		_photo_asset = asset
		_photo_texture = null
		if asset != "":
			_photo_texture = PhotoImage.texture_from(track_session.photo_image_bytes(), track_session.photo_media_type())


## The handle centres on screen, by name: each pushed out from the frame, away from the centre.
func photo_handle_pixels() -> Dictionary:
	if _photo.is_empty():
		return {}
	var corners: PackedVector2Array = _photo["corners"]
	var px: Array[Vector2] = []
	for c in corners:
		px.append(camera.to_view(c))
	var centre := camera.to_view(_photo["centre"])
	var names := TrackSession.photo_handles()
	return {
		names[0]: anchor((px[1] + px[2]) / 2.0, centre, HANDLE_GAP_PX),
		names[1]: anchor(px[3], centre, HANDLE_GAP_PX),
		names[2]: anchor(px[0], centre, HANDLE_GAP_PX),
	}


## `point` pushed `gap` pixels further from `centre`.
static func anchor(point: Vector2, centre: Vector2, gap: float) -> Vector2:
	var out := point - centre
	return point + (out.normalized() * gap if out.length() > 0.0 else Vector2.ZERO)


## Whether the handles can be used: editing, with a shown, unlocked photo.
func photo_handles_live() -> bool:
	return photo_editing and not _photo.is_empty() and not _photo["hidden"] and not _photo["locked"]


## The handle under `pixel`, or empty.
func photo_handle_under(pixel: Vector2) -> String:
	if not photo_handles_live():
		return ""
	var handles := photo_handle_pixels()
	for name: String in handles:
		if pixel.distance_to(handles[name]) <= HANDLE_PICK_PX:
			return name
	return ""


## A click drops a trace point while tracing, places a scale mark while marking, and
## otherwise does what the views below do.
func click(pixel: Vector2, track_session: TrackSession) -> void:
	if trace_active:
		trace_clicked.emit(camera.to_map(pixel))
	elif photo_marking:
		photo_marked.emit(camera.to_map(pixel))
	else:
		super.click(pixel, track_session)


func _gui_input(event: InputEvent) -> void:
	if not _handle_photo_drag(event):
		super._gui_input(event)


## Handles a press on a handle, the drag that follows and its release. Returns true if used.
func _handle_photo_drag(event: InputEvent) -> bool:
	var button := event as InputEventMouseButton
	if button != null and button.button_index == MOUSE_BUTTON_LEFT:
		if button.pressed:
			var handle := photo_handle_under(button.position)
			_photo_dragging = handle != ""
			if _photo_dragging:
				photo_drag_started.emit(handle, camera.to_map(button.position))
			return _photo_dragging
		var was_dragging := _photo_dragging
		_photo_dragging = false
		if was_dragging:
			photo_drag_ended.emit()
		return was_dragging
	var motion := event as InputEventMouseMotion
	if motion != null and _photo_dragging:
		photo_dragged.emit(camera.to_map(motion.position))
		return true
	return false


## The photo first, so drivable areas and every other underlay draw over it.
func _draw_underlays() -> void:
	_draw_photo()
	super._draw_underlays()


## The photo at its place, turn and opacity, when it is shown and its image decoded.
func _draw_photo() -> void:
	if _photo.is_empty() or _photo["hidden"] or _photo_texture == null:
		return
	var points := PackedVector2Array()
	for c in _photo["corners"]:
		points.append(camera.to_view(c))
	var tint := Color(1, 1, 1, _photo["opacity"])
	draw_polygon(points, PackedColorArray([tint, tint, tint, tint]), PackedVector2Array(UVS), _photo_texture)


func _draw_overlays() -> void:
	super._draw_overlays()
	if photo_editing and not _photo.is_empty() and not _photo["hidden"]:
		_draw_frame()
	if photo_marking:
		_draw_marks()
	_draw_trace()


## The photo's outline, plus its handles when they can be used.
func _draw_frame() -> void:
	var points := PackedVector2Array()
	for c in _photo["corners"]:
		points.append(camera.to_view(c))
	points.append(points[0])
	draw_polyline(points, FRAME, FRAME_PX, ANTIALIAS)
	if not photo_handles_live():
		return
	var font := get_theme_default_font()
	var handles := photo_handle_pixels()
	for name: String in handles:
		var at: Vector2 = handles[name]
		draw_circle(at, HANDLE_RADIUS_PX, HANDLE_FILL, true, -1.0, ANTIALIAS)
		draw_arc(at, HANDLE_RADIUS_PX, 0.0, TAU, 24, HANDLE_RING, FRAME_PX, ANTIALIAS)
		var icon: String = ICONS[TrackSession.photo_handles().find(name)]
		var icon_size := font.get_string_size(icon, HORIZONTAL_ALIGNMENT_CENTER, -1, ICON_FONT_PX)
		draw_string(font, at + Vector2(-icon_size.x / 2.0, icon_size.y / 4.0), icon, HORIZONTAL_ALIGNMENT_LEFT, -1, ICON_FONT_PX, HANDLE_RING)


## The scale marks placed so far, joined by a line once both are down.
func _draw_marks() -> void:
	var pixels := PackedVector2Array()
	for mark in photo_marks:
		pixels.append(camera.to_view(mark))
	if pixels.size() == 2:
		draw_line(pixels[0], pixels[1], MARK, FRAME_PX * 2.0, ANTIALIAS)
	for i in pixels.size():
		draw_circle(pixels[i], MARK_RADIUS_PX, MARK, true, -1.0, ANTIALIAS)
		draw_string(get_theme_default_font(), pixels[i] + Vector2(MARK_RADIUS_PX, -MARK_RADIUS_PX), "AB"[i], HORIZONTAL_ALIGNMENT_LEFT, -1, ICON_FONT_PX, MARK)


## The trace points and the line through them; the first has a ring, so it is clear
## where a closed circuit joins up.
func _draw_trace() -> void:
	if trace_points.is_empty():
		return
	var pixels := PackedVector2Array()
	for point in trace_points:
		pixels.append(camera.to_view(point))
	if pixels.size() > 1:
		draw_polyline(pixels, TRACE, FRAME_PX, ANTIALIAS)
	for pixel in pixels:
		draw_circle(pixel, TRACE_RADIUS_PX, TRACE, true, -1.0, ANTIALIAS)
	draw_arc(pixels[0], TRACE_START_RING_PX, 0.0, TAU, 24, TRACE, FRAME_PX, ANTIALIAS)
