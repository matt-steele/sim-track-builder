## Lights and dresses the scene from the manifest's `lighting` block (STBG-FR-18): sky, sun,
## fog, exposure and the global illumination mode. Time of day is dynamic (STBG-3): the sun
## is placed for `start_time_h`, and `set_time_of_day` moves it later. Features layer.
extends RefCounted

const EngineAdapter := preload("res://addons/stbg_runtime/adapter/engine_adapter.gd")
const SunFlare := preload("res://addons/stbg_runtime/adapter/sun_flare.gd")
const PostLook := preload("res://addons/stbg_runtime/adapter/post_look.gd")
const AtmosphereLook := preload("res://addons/stbg_runtime/features/atmosphere_look.gd")
const PackagePath := preload("res://addons/stbg_runtime/loader/package_path.gd")
const SunPosition := preload("res://addons/stbg_runtime/loader/sun_position.gd")

## Name of the node that holds the sun and environment.
const RIG_NAME := "Lighting"
## Meta key on the rig holding the latitude, so a later time change needs no manifest.
const META_LATITUDE := "latitude_deg"
## Meta key on the rig holding the sun's full-strength energy, so a later time change keeps it.
const META_SUN_ENERGY := "sun_energy"
## Meta key on the rig holding the post block when the physically based sky lights it, so a later
## time change recolours the sun through the air.
const META_ATMOSPHERE := "atmosphere_post"
## Meta key on the rig holding the hour of day it was last set to, so a control can show it.
const META_HOUR := "time_of_day_h"
## Hour reported for a rig that was never set (midday).
const DEFAULT_HOUR := 12.0
## Sun elevations (degrees) between which its light fades from none to full.
const FADE_START_DEG := -2.0
const FADE_END_DEG := 8.0
## Sun light energy at full strength.
const SUN_ENERGY := PostLook.DEFAULT_SUN_ENERGY
## Vertical half-size of a voxel GI box, in metres.
const VOXEL_GI_HEIGHT_M := 100.0
## Dot product above which the sun is treated as straight overhead (look-at needs another up).
const OVERHEAD_DOT := 0.999


## Adds a `Lighting` node under `root` with the sun, a `WorldEnvironment` and, for voxel GI,
## a `VoxelGI` over the track. Problems (such as a missing panorama) are added to `errors`
## and the procedural sky is used instead. `folder` is the package folder.
static func add(manifest: Dictionary, folder: String, root: Node3D, errors: Array[String]) -> Node3D:
	var look: Dictionary = manifest["lighting"]
	var rig := Node3D.new()
	rig.name = RIG_NAME
	rig.set_meta(META_LATITUDE, float(look["latitude_deg"]))
	# The sky texture, only for an HDRI sky.
	var hdri: Texture2D = null
	var sky: Dictionary = look["sky"]
	if sky["kind"] == "hdri" and sky["hdri"] != null:
		# The name is untrusted package content, so it goes through the path guard.
		var path := PackagePath.join(folder, sky["hdri"], errors)
		if path != "":
			hdri = EngineAdapter.load_texture(path, errors)
	# The environment: sky, fog, exposure and SDFGI.
	var fog: Dictionary = look["fog"]
	var colour: Array = fog["color"]
	var environment := EngineAdapter.make_environment(hdri, float(fog["density"]), Color(colour[0], colour[1], colour[2]), float(look["exposure_ev"]), look["gi_mode"] == "sdfgi")
	var world := WorldEnvironment.new()
	world.name = "Environment"
	world.environment = environment
	rig.add_child(world)
	# The sun, placed for the session's start time.
	var sun := EngineAdapter.make_sun()
	rig.add_child(sun)
	# The optional post-processing block (tone mapper, occlusion, glow, fog passes, light strength).
	var post: Dictionary = look.get("post", {})
	rig.set_meta(META_SUN_ENERGY, PostLook.sun_energy(post))
	PostLook.apply(environment, sun, post)
	# The physically based sky replaces the gradient sky, its ambient light, haze and shadows.
	if AtmosphereLook.wanted(post):
		AtmosphereLook.apply_environment(environment, post)
		AtmosphereLook.apply_shadows(sun, post)
		# A faint lens-flare ghost off the sun, as a camera shot into a low sun shows.
		rig.add_child(SunFlare.make(sun))
		rig.set_meta(META_ATMOSPHERE, post)
	root.add_child(rig)
	set_time_of_day(rig, float(look["start_time_h"]))
	if look["gi_mode"] == "voxelgi":
		_add_voxel_gi(manifest, rig)
	return rig


## Moves the sun of `rig` to `hour` (hours from midnight) and fades its light below the horizon.
static func set_time_of_day(rig: Node3D, hour: float) -> void:
	rig.set_meta(META_HOUR, hour)
	var sun: DirectionalLight3D = rig.get_node("Sun")
	var position := SunPosition.at(hour, float(rig.get_meta(META_LATITUDE)))
	var elevation := deg_to_rad(position["elevation_deg"])
	var azimuth := deg_to_rad(position["azimuth_deg"])
	# Direction towards the sun: north is -Z and east is +X.
	var to_sun := Vector3(sin(azimuth) * cos(elevation), sin(elevation), -cos(azimuth) * cos(elevation))
	# Light travels away from the sun; avoid a degenerate up vector when it is overhead.
	var up := Vector3.BACK if absf(to_sun.y) > OVERHEAD_DOT else Vector3.UP
	sun.basis = Basis.looking_at(-to_sun, up)
	# Under the scattering sky the air itself sets the sun's colour and strength.
	if rig.has_meta(META_ATMOSPHERE):
		AtmosphereLook.apply_sun_light(sun, position["elevation_deg"], rig.get_meta(META_ATMOSPHERE))
		return
	var fade := smoothstep(FADE_START_DEG, FADE_END_DEG, position["elevation_deg"])
	sun.light_energy = float(rig.get_meta(META_SUN_ENERGY, SUN_ENERGY)) * fade
	sun.visible = fade > 0.0


## The hour `rig` was last set to (hours from midnight).
static func hour_of(rig: Node3D) -> float:
	return float(rig.get_meta(META_HOUR, DEFAULT_HOUR))


## Adds a `VoxelGI` sized to the union of the chunk bounds, under `rig`.
static func _add_voxel_gi(manifest: Dictionary, rig: Node3D) -> void:
	var half := Vector3(0.0, VOXEL_GI_HEIGHT_M, 0.0)
	for chunk: Dictionary in manifest["chunks"]:
		var low: Array = chunk["bounds_min"]
		var high: Array = chunk["bounds_max"]
		half.x = maxf(half.x, maxf(absf(low[0]), absf(high[0])))
		half.z = maxf(half.z, maxf(absf(low[2]), absf(high[2])))
	rig.add_child(EngineAdapter.make_voxel_gi(half))
