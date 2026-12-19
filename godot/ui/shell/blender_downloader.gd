## Downloads one file over HTTPS for the Blender installer (TP-144), straight to disk so the
## roughly 300 MB archive never sits in memory. It owns one `HTTPRequest` node, created when a
## download starts and freed when it ends, so no node outlives a download.
extends RefCounted

## Sent once per download: whether the whole file arrived, and why not when it did not.
signal finished(ok: bool, error: String)

## The only success status.
const HTTP_OK := 200
## Shown when the request could not be started. `%s` is the engine's error name.
const NOT_STARTED_TEXT := "Could not start the download (%s)."
## Shown when the connection failed or broke, which is what being offline looks like.
const NETWORK_TEXT := "Could not download Blender. Check the internet connection and try again (%s)."
## Shown when the server answered with an error. `%d` is the HTTP status.
const STATUS_TEXT := "The Blender download server answered with HTTP %d."

var _request: HTTPRequest
var _active := false


## Whether a download is running.
func is_running() -> bool:
	return _active


## Starts downloading `url` into `path`. Returns false, and sends `finished`, when it cannot.
func start(url: String, path: String) -> bool:
	# Step 1: the request needs a node in the live tree.
	var tree := Engine.get_main_loop() as SceneTree
	if tree == null or _active:
		finished.emit(false, NOT_STARTED_TEXT % "no running editor")
		return false
	_request = HTTPRequest.new()
	_request.download_file = path
	tree.root.add_child(_request)
	_request.request_completed.connect(_on_completed)
	# Step 2: send it; a refusal ends the attempt at once.
	var error := _request.request(url)
	if error != OK:
		_release()
		finished.emit(false, NOT_STARTED_TEXT % error_string(error))
		return false
	_active = true
	return true


## Share of the file received, 0 to 1; 0 while the size is not known yet.
func fraction() -> float:
	if _request == null or _request.get_body_size() <= 0:
		return 0.0
	return clampf(float(_request.get_downloaded_bytes()) / _request.get_body_size(), 0.0, 1.0)


## Stops the download without sending `finished`.
func cancel() -> void:
	_active = false
	_release()


## Turns the engine's result and status into the one `finished` signal.
func interpret(result: int, status: int) -> String:
	if result != HTTPRequest.RESULT_SUCCESS:
		return NETWORK_TEXT % result
	if status != HTTP_OK:
		return STATUS_TEXT % status
	return ""


## The request ended.
func _on_completed(result: int, status: int, _headers: PackedStringArray, _body: PackedByteArray) -> void:
	_active = false
	_release()
	var error := interpret(result, status)
	finished.emit(error.is_empty(), error)


## Frees the request node.
func _release() -> void:
	if _request != null:
		_request.queue_free()
		_request = null
