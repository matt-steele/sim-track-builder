## Starts, watches and stops a program on this computer. The polished export talks to this
## interface so tests can replace it; this class is the real one, over the engine's `OS`.
extends RefCounted

## What `start` returns when the program could not be started.
const NO_PROCESS := -1


## Starts `program` with `arguments` without waiting for it. Returns its process id, or
## `NO_PROCESS` when it could not be started.
func start(program: String, arguments: PackedStringArray) -> int:
	return OS.create_process(program, arguments)


## Whether the process `pid` is still running.
func is_running(pid: int) -> bool:
	return pid != NO_PROCESS and OS.is_process_running(pid)


## Stops the process `pid` if it is still running; true when it was asked to stop.
func stop(pid: int) -> bool:
	if not is_running(pid):
		return false
	return OS.kill(pid) == OK
