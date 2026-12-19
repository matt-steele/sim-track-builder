## The headless .stbg tool (STBG-22). Packs a handoff folder headless Blender wrote into a
## .stbg package, checks it and loads every mesh and image with the engine's own loaders.
## Run with:
##   godot --headless --path godot --script res://tools/stbg_tool.gd -- <handoff> <out.stbg> [progress file]
## Progress lines and exit codes (0 passed, 1 package errors, 2 could not run) match the
## kn5 package; see docs/stbg/handoff/HANDOFF.md.
extends SceneTree

const AssetCheck := preload("res://tools/stbg_asset_check.gd")

## Exit code of a run that could not start (bad command line).
const EXIT_USAGE := 2
## Words printed when the command line is wrong.
const USAGE := "usage: stbg_tool.gd -- <handoff folder> <out.stbg folder> [progress file]"


func _init() -> void:
	quit(run(OS.get_cmdline_user_args()))


## Runs the job for the arguments after `--`; returns the exit code.
static func run(args: PackedStringArray, packer: Object = null) -> int:
	if args.size() < 2 or args.size() > 3:
		printerr(USAGE)
		return EXIT_USAGE
	var progress := args[2] if args.size() == 3 else ""
	if packer == null:
		packer = ClassDB.instantiate("StbgPacker")
	return packer.pack(args[0], args[1], progress, AssetCheck.check)
