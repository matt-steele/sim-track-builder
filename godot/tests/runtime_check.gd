## Runtime load check (STBG-11, STBG-NFR-4): builds every fixture .stbg and loads each with
## the runtime add-on, failing on any error or any count that differs from the manifest.
## Run on the pinned runtime Godot (4.8) by CI:
##   godot --headless --path godot --script res://tests/runtime_check.gd -- <docs/stbg> <work dir>
extends SceneTree

const Builder := preload("res://tests/runtime/stbg_fixture_builder.gd")
const Grass := preload("res://addons/stbg_runtime/loader/grass_field.gd")
const TerrainMaps := preload("res://addons/stbg_runtime/loader/terrain_maps.gd")
const Adapter := preload("res://addons/stbg_runtime/adapter/engine_adapter.gd")
const Runtime := preload("res://addons/stbg_runtime/stbg_runtime.gd")

## Exit codes: all loaded, a package failed, bad command line.
const EXIT_OK := 0
const EXIT_FAILED := 1
const EXIT_USAGE := 2
const USAGE := "usage: runtime_check.gd -- <docs/stbg folder> <work folder>"


func _init() -> void:
	quit(run(OS.get_cmdline_user_args()))


## Builds and loads every fixture; returns the exit code.
static func run(args: PackedStringArray) -> int:
	if args.size() != 2:
		printerr(USAGE)
		return EXIT_USAGE
	var folders := Builder.build_all(args[0], args[1])
	if folders.is_empty():
		printerr("no fixtures found under %s" % args[0])
		return EXIT_FAILED
	var failed := 0
	for folder in folders:
		var problems := check_package(folder)
		failed += int(not problems.is_empty())
		print("%s %s" % ["FAIL" if problems else "ok  ", folder.get_file()])
		for problem in problems:
			printerr("  %s" % problem)
	return EXIT_FAILED if failed else EXIT_OK


## Loads `folder` and returns what is wrong: load errors, or counts that differ from its manifest.
static func check_package(folder: String) -> Array[String]:
	var loaded := Runtime.load_track(folder)
	var problems: Array[String] = []
	problems.assign(loaded["errors"])
	if loaded["root"] == null:
		return problems
	# Counts the manifest promises.
	var manifest: Dictionary = loaded["manifest"]
	var want := expected_stats(manifest, folder)
	for key: String in want:
		if loaded["stats"].get(key) != want[key]:
			problems.append("%s: loaded %s, manifest says %s" % [key, loaded["stats"].get(key), want[key]])
	# The scene must fit the default tier's triangle, draw call and material budget (STBG-21).
	problems.append_array(Runtime.budget_problems(loaded))
	loaded["root"].free()
	return problems


## The counts a manifest promises: chunks, rendered meshes, collision bodies, instances.
static func expected_stats(manifest: Dictionary, folder: String = "") -> Dictionary:
	var meshes := 0
	var bodies := 0
	for mesh: Dictionary in manifest["meshes"]:
		meshes += int(mesh["render"])
		bodies += int(mesh["collision"])
	var instances := 0
	for set: Dictionary in manifest["instances"]:
		instances += int(set["count"])
	var samples := 0
	if manifest.get("terrain") != null:
		samples = int(manifest["terrain"]["size"][0]) * int(manifest["terrain"]["size"][1])
	# Holes (tunnel mouths, cliffs) are the non-zero cells of the hole map in the package.
	var holes := 0
	if manifest.get("terrain") != null and manifest["terrain"].get("hole_map") != null and not folder.is_empty():
		holes = TerrainMaps.hole_count(Adapter.image_bytes(Image.load_from_file(folder.path_join(manifest["terrain"]["hole_map"]))))
	# Grass draws one ring per ring name when the manifest has grass maps.
	var tiers := Grass.ring_names().size() if manifest.get("vegetation") != null else 0
	return {"chunks": manifest["chunks"].size(), "meshes": meshes, "bodies": bodies, "instances": instances, "terrain": samples, "holes": holes, "grass_tiers": tiers}
