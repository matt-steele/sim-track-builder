## The visual check's logic: reads the command line, compares each picture with the same
## picture drawn from the base commit (or, with `--update`, only draws them into the base
## folder), and keeps the actual and diff pictures for CI to upload. The entry script `visual_check.gd` only wires this to the scene tree.
extends RefCounted

const Config := preload("res://visual/visual_config.gd")
const ImageDiff := preload("res://visual/image_diff.gd")


## Reads `--base <dir> --out <dir> [--update] [--allow-changes] [--ui] [--track <dir>]...` from `args`.
## Returns `{base, out, update, allow_changes, ui, tracks, error}`; `error` is empty when valid.
static func parse_args(args: PackedStringArray) -> Dictionary:
	var parsed := {"base": "", "out": "", "update": false, "allow_changes": false, "ui": false, "tracks": [], "error": ""}
	var i := 0
	while i < args.size():
		var arg := args[i]
		if arg == "--update":
			parsed["update"] = true
		elif arg == "--allow-changes":
			parsed["allow_changes"] = true
		elif arg == "--ui":
			parsed["ui"] = true
		elif arg in ["--base", "--out", "--track"] and i + 1 < args.size():
			i += 1
			if arg == "--track":
				parsed["tracks"].append(args[i])
			else:
				parsed[arg.trim_prefix("--")] = args[i]
		else:
			parsed["error"] = "unknown or incomplete argument: " + arg
			return parsed
		i += 1
	if parsed["base"] == "" or parsed["out"] == "":
		parsed["error"] = "--base and --out are required"
	elif parsed["tracks"].is_empty() and not parsed["ui"]:
		parsed["error"] = "nothing to check: give --track <dir> and/or --ui"
	return parsed


## The path of picture `name` under `dir`, e.g. `<dir>/oval_top.png`.
static func picture_path(dir: String, name: String) -> String:
	return dir.path_join("%s.%s" % [name, Config.PICTURE_EXT])


## Saves `image` as `path`, making the folder first. Returns whether it worked.
static func save_picture(image: Image, path: String) -> bool:
	DirAccess.make_dir_recursive_absolute(path.get_base_dir())
	return image.save_png(path) == OK


## Checks one picture against the base commit's and returns `{ok, message}`.
## Always writes the actual picture under `<out>/actual`; on a mismatch also a diff under `<out>/diff`.
## With `update` the picture is only drawn into the base folder and the check passes.
## With `allow_changes` a difference or a view with no base picture is reported as
## "CHANGED" and passes, for a change that says it alters the picture.
static func check_picture(name: String, image: Image, options: Dictionary, max_bad_fraction: float) -> Dictionary:
	var out: String = options["out"]
	save_picture(image, picture_path(out.path_join(Config.ACTUAL_DIR), name))
	var base_path := picture_path(options["base"], name)
	if options["update"]:
		var saved := save_picture(image, base_path)
		return {"ok": saved, "message": "%s: %s" % [name, "drawn" if saved else "could not be written"]}
	# Check first: loading a missing file logs an engine error.
	var base := Image.load_from_file(base_path) if FileAccess.file_exists(base_path) else null
	if base == null:
		return {"ok": options["allow_changes"], "message": "%s: %s" % [name, "CHANGED, a new view with no base picture" if options["allow_changes"] else "no base picture at %s (a new view needs --allow-changes)" % base_path]}
	var result := ImageDiff.compare(image, base, Config.CHANNEL_TOLERANCE, max_bad_fraction)
	if result["ok"]:
		return {"ok": true, "message": "%s: ok (largest difference %d/255)" % [name, result["max_delta"]]}
	save_picture(ImageDiff.diff_image(image, base, Config.CHANNEL_TOLERANCE), picture_path(out.path_join(Config.DIFF_DIR), name))
	return {"ok": options["allow_changes"], "message": "%s: %s%s" % [name, "CHANGED, " if options["allow_changes"] else "", result["reason"]]}


## The track id of an export folder: its folder name.
static func track_id(track_dir: String) -> String:
	return track_dir.rstrip("/\\").get_file()


## The `.kn5` inside an export folder (named after the track id).
static func kn5_path(track_dir: String) -> String:
	return track_dir.path_join(track_id(track_dir) + ".kn5")
