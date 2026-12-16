## Land terrain points drawn in the 3D preview: a pin per point standing on the ground
## shown, warm for a hill and cool for a hollow, the selected one highlighted and larger.
## Pins stand above the road too, so a point placed over the road can still be seen and
## picked. Pins grow with distance so they stay clickable from far away.
extends Node3D

const MeshBuilder := preload("res://ui/preview3d/mesh_builder.gd")
const TerrainView := preload("res://ui/terrain_view.gd")

## Pin shape at its nearest size, metres: shaft length and radius, head radius.
const SHAFT_LENGTH_M := 6.0
const SHAFT_RADIUS_M := 0.25
const HEAD_RADIUS_M := 1.2
## How much larger the selected pin is drawn.
const SELECTED_SCALE := 1.5
## Beyond this camera distance, metres, pins grow in step with it to keep their screen size.
const FULL_SIZE_DISTANCE_M := 150.0
## How far a click ray is followed when picking a pin, metres.
const PICK_RAY_M := 30000.0

## One pin per point, in the order the points were given.
var pins: Array[Node3D] = []


## Shows one pin per point in `points` (as TrackSession.land_points() gives them), each
## standing at `height_at.call(x, z)`; `selected` is the selected point's id, and the pins
## are sized for a camera at `eye`.
func show_points(points: Array, height_at: Callable, selected: String, eye: Vector3) -> void:
	# Pins are cheap, so they are made afresh; the old ones are freed.
	clear()
	for point: Dictionary in points:
		var at: Vector2 = point["at"]
		var chosen: bool = point["id"] == selected
		var colour := TerrainView.TERRAIN_SELECTED if chosen else TerrainView.point_colour(point["height"])
		var pin := _pin(colour)
		pin.position = Vector3(at.x, height_at.call(at.x, at.y), at.y)
		pin.set_meta("id", point["id"])
		pin.set_meta("base", SELECTED_SCALE if chosen else 1.0)
		add_child(pin)
		pins.append(pin)
	rescale(eye)


## Removes every pin.
func clear() -> void:
	for pin in pins:
		pin.queue_free()
	pins.clear()


## Resizes the pins for a camera at `eye`.
func rescale(eye: Vector3) -> void:
	for pin in pins:
		pin.scale = Vector3.ONE * size_for(pin, eye)


## The scale of `pin` for a camera at `eye`: its base size, grown with distance.
static func size_for(pin: Node3D, eye: Vector3) -> float:
	var grow := maxf(1.0, eye.distance_to(pin.position) / FULL_SIZE_DISTANCE_M)
	return float(pin.get_meta("base")) * grow


## The id of the pin the ray from `origin` along `direction` passes nearest, within its
## head's radius of the shaft, or "" when it misses them all.
func pin_at(origin: Vector3, direction: Vector3) -> String:
	var best := ""
	var best_distance := INF
	var far := origin + direction.normalized() * PICK_RAY_M
	for pin in pins:
		# The shaft runs from the foot to the head's centre, at the pin's current size.
		var top := pin.position + Vector3.UP * SHAFT_LENGTH_M * pin.scale.y
		var closest := Geometry3D.get_closest_points_between_segments(origin, far, pin.position, top)
		var gap: float = closest[0].distance_to(closest[1])
		if gap <= HEAD_RADIUS_M * pin.scale.y and gap < best_distance:
			best_distance = gap
			best = pin.get_meta("id")
	return best


## One pin in `colour`: a shaft rising from its foot with a round head on top.
static func _pin(colour: Color) -> Node3D:
	var pin := Node3D.new()
	var material := MeshBuilder.material(colour, true)
	var shaft := CylinderMesh.new()
	shaft.top_radius = SHAFT_RADIUS_M
	shaft.bottom_radius = SHAFT_RADIUS_M
	shaft.height = SHAFT_LENGTH_M
	var head := SphereMesh.new()
	head.radius = HEAD_RADIUS_M
	head.height = HEAD_RADIUS_M * 2.0
	for part: Array in [[shaft, SHAFT_LENGTH_M / 2.0], [head, SHAFT_LENGTH_M]]:
		var instance := MeshInstance3D.new()
		instance.mesh = part[0]
		instance.position.y = part[1]
		instance.material_override = material
		instance.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		pin.add_child(instance)
	return pin
