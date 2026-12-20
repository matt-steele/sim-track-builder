## The grass field's node: holds each ring's chunk nodes and, every frame, moves them to the
## chunk-snapped square round the camera, so the turf is always under the driver while each blade
## stays put on the ground. Chunks move only when the camera crosses a chunk edge.
## Adapter layer: engine calls only; the snapping comes in as a callable from the loader's plan.
extends Node3D

## Per ring: {"chunks": Array[Node3D], "corners": Callable(x, z) -> Array[Vector2]}.
var _rings: Array[Dictionary] = []
## The camera cell the chunks were last placed for, per ring (none placed yet at the start).
var _placed_for: Array = []


## Adds a ring of `chunks` (already children of this node) placed by `corners`, a callable
## taking the camera's (x, z) and returning one corner per chunk, in the same order.
func add_ring(chunks: Array[Node3D], corners: Callable) -> void:
	_rings.append({"chunks": chunks, "corners": corners})
	_placed_for.append(null)


## The rings added so far.
func ring_count() -> int:
	return _rings.size()


## Places every ring's chunks for a camera at `at` (this node's space). Returns how many rings
## moved: a ring whose square is where it was is left alone.
func follow(at: Vector3) -> int:
	var moved := 0
	for r in range(_rings.size()):
		var corners: Array[Vector2] = _rings[r]["corners"].call(at.x, at.z)
		# The first corner names the square; if it is unchanged, so is every chunk.
		if corners.is_empty() or _placed_for[r] == corners[0]:
			continue
		_placed_for[r] = corners[0]
		var chunks: Array[Node3D] = _rings[r]["chunks"]
		for c in range(mini(chunks.size(), corners.size())):
			chunks[c].position = Vector3(corners[c].x, 0.0, corners[c].y)
		moved += 1
	return moved


## Each frame, follows the viewport's camera (when there is one).
func _process(_delta: float) -> void:
	var camera := get_viewport().get_camera_3d() if is_inside_tree() else null
	if camera != null:
		follow(to_local(camera.global_position))
