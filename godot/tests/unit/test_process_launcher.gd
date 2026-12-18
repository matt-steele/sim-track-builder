## Unit tests for ui/shell/process_launcher.gd, using the engine itself as the program.
extends "res://tests/unit_test.gd"

const ProcessLauncher := preload("res://ui/shell/process_launcher.gd")


func test_no_process_is_never_running_and_never_stopped() -> void:
	var launcher: RefCounted = ProcessLauncher.new()
	check(not launcher.is_running(ProcessLauncher.NO_PROCESS), "none is not running")
	check(not launcher.stop(ProcessLauncher.NO_PROCESS), "nothing to stop")


func test_a_started_program_runs_and_can_be_stopped() -> void:
	var launcher: RefCounted = ProcessLauncher.new()
	var args := PackedStringArray(["--headless", "--path", ProjectSettings.globalize_path("res://"), "--script", "res://tests/idle.gd"])
	var pid: int = launcher.start(OS.get_executable_path(), args)
	check(pid != ProcessLauncher.NO_PROCESS, "started")
	check(launcher.is_running(pid), "running")
	check(launcher.stop(pid), "stopped")
