## Placing and moving structures from the 3D preview (T-251). With structure editing on, a
## press on a structure selects it and the drag that follows slides it over the ground; a
## click on bare ground adds one while adding. The tool only reports what the user did
## (`picked`, `moved`, `tapped`); the Structures card edits, so every change is undoable.
extends RefCounted

const StructurePicker := preload("res://ui/preview3d/structure_picker.gd")

## Structure `id` was pressed.
signal picked(id: String)
## Structure `id` was dragged so its centre is at map position `at`.
signal moved(id: String, at: Vector2)
## Bare ground was clicked at map position `at` while a structure is being added.
signal tapped(at: Vector2)

## Whether structures can be picked and dragged, and whether a click adds one.
var editing := false
var adding := false
## The structure being dragged, and where its centre lay from the ground point first grabbed.
var _drag_id := ""
var _grab_offset := Vector2.ZERO


## Whether a structure is being dragged now.
func dragging() -> bool:
	return _drag_id != ""


## A left press: grabs the structure under the ray, if any. `ground` is the preview's
## ground_hit for the same ray. Returns true when a structure was grabbed.
func press(structures: Array, height_at: Callable, ground: Dictionary, origin: Vector3, direction: Vector3) -> bool:
	if not editing:
		return false
	var id := StructurePicker.pick(structures, height_at, origin, direction)
	if id == "":
		return false
	_drag_id = id
	_grab_offset = Vector2.ZERO
	# Remember where on the ground the grab was, so the structure does not jump to the cursor.
	if ground["hit"]:
		for structure: Dictionary in structures:
			if structure["id"] == id:
				_grab_offset = (structure["at"] as Vector2) - _map_point(ground)
	picked.emit(id)
	return true


## A mouse move while grabbed: reports the structure's new centre. Returns true if it moved.
func drag(ground: Dictionary) -> bool:
	if _drag_id == "" or not ground["hit"]:
		return false
	moved.emit(_drag_id, _map_point(ground) + _grab_offset)
	return true


## The left button was released: ends any drag.
func release() -> void:
	_drag_id = ""


## A click (a press and release with no drag) on bare ground: adds a structure while adding.
## Returns true when it asked for one.
func click(ground: Dictionary) -> bool:
	if not (editing and adding and ground["hit"]):
		return false
	tapped.emit(_map_point(ground))
	return true


## The map position of a ground hit.
static func _map_point(ground: Dictionary) -> Vector2:
	var at: Vector3 = ground["at"]
	return Vector2(at.x, at.z)
