## Unpacks a downloaded Blender into a folder (TP-144) with the programs every supported system
## has: `tar` (it reads .zip too on Windows 10 and macOS) for the Windows and Linux archives, and
## `hdiutil` plus `ditto` for the macOS disk image. `commands_for` plans the steps as data, so
## tests check them without unpacking anything; `extract` runs them through a replaceable runner.
extends RefCounted

## Mount point folder name, made inside the destination's parent for a disk image.
const MOUNT_NAME := "blender-mount"
## Name of the app folder inside a Blender disk image.
const APP_NAME := "Blender.app"
## Shown when a step fails. `%s` is the program, then its exit code.
const FAILED_TEXT := "Unpacking Blender failed (%s exited with %d)."

## Runs one program: `func(program: String, args: PackedStringArray) -> int`, returning its exit
## code. Replaced in tests.
var run_command: Callable = func(program: String, args: PackedStringArray) -> int:
	return OS.execute(program, args)


## The steps that unpack `archive` into `dest` (a folder that exists), as `[program, args]` pairs.
## `kind` is "archive" or "dmg". `mount` is where a disk image is mounted.
static func commands_for(kind: String, archive: String, dest: String, mount: String) -> Array:
	if kind == "dmg":
		return [
			["hdiutil", PackedStringArray(["attach", "-nobrowse", "-readonly", "-mountpoint", mount, archive])],
			["ditto", PackedStringArray([mount.path_join(APP_NAME), dest.path_join(APP_NAME)])],
		]
	return [["tar", PackedStringArray(["-xf", archive, "-C", dest])]]


## The step run after a disk image was read, even when copying failed.
static func cleanup_for(kind: String, mount: String) -> Array:
	if kind == "dmg":
		return [["hdiutil", PackedStringArray(["detach", "-force", mount])]]
	return []


## Unpacks `archive` into `dest`. Returns "" on success, or why it failed.
func extract(kind: String, archive: String, dest: String) -> String:
	# Step 1: make the folders the steps need.
	var mount := dest.get_base_dir().path_join(MOUNT_NAME)
	DirAccess.make_dir_recursive_absolute(dest)
	if kind == "dmg":
		DirAccess.make_dir_recursive_absolute(mount)
	# Step 2: run the steps, stopping at the first that fails.
	var error := ""
	for step: Array in commands_for(kind, archive, dest, mount):
		var code: int = run_command.call(step[0], step[1])
		if code != 0:
			error = FAILED_TEXT % [step[0], code]
			break
	# Step 3: always release the disk image, then remove its mount folder.
	for step: Array in cleanup_for(kind, mount):
		run_command.call(step[0], step[1])
	if kind == "dmg":
		DirAccess.remove_absolute(mount)
	return error
