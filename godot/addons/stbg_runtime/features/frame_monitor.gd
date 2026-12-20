## A node that times the frames it lives through and checks them against a tier's frame budget
## (STBG-21). Add it to any scene; read `summary()` and `problems()` whenever wanted. Features layer.
extends Node

const FrameStats := preload("res://addons/stbg_runtime/loader/frame_stats.gd")
const RenderAdapter := preload("res://addons/stbg_runtime/adapter/render_adapter.gd")
const RuntimeBudget := preload("res://addons/stbg_runtime/loader/runtime_budget.gd")

## The most recent frames kept (about ten seconds at 60 fps), so memory stays flat however long it runs.
const MAX_SAMPLES := 600
## Milliseconds in a second.
const MS_PER_SECOND := 1000.0

## The tier whose budget `problems()` checks.
var tier := RuntimeBudget.DEFAULT_TIER
## Frame times in milliseconds, a ring of at most MAX_SAMPLES.
var _samples := PackedFloat32Array()
## Where the next sample goes once the ring is full.
var _next := 0


func _process(delta: float) -> void:
	record(delta * MS_PER_SECOND)


## Adds one frame of `frame_ms`, replacing the oldest once MAX_SAMPLES are held.
func record(frame_ms: float) -> void:
	if _samples.size() < MAX_SAMPLES:
		_samples.append(frame_ms)
		return
	_samples[_next] = frame_ms
	_next = (_next + 1) % MAX_SAMPLES


## Forgets every sample (after loading a new package, whose first frames are not typical).
func reset() -> void:
	_samples.clear()
	_next = 0


## The frame count, mean, 95th percentile and worst of the kept frames.
func summary() -> Dictionary:
	return FrameStats.summarize(_samples)


## What is over budget: the frame time, and the renderer's last-frame draw calls and triangles
## against the tier's budget. Empty when everything fits (always, headless: nothing is drawn).
func problems() -> Array[String]:
	var found: Array[String] = []
	var late := FrameStats.overrun(summary(), RuntimeBudget.frame_budget_ms(tier))
	if not late.is_empty():
		found.append(late)
	var cost := drawn()
	found.append_array(RuntimeBudget.overruns(cost, tier))
	return found


## The renderer's draw calls and triangles for the last frame, in `RuntimeBudget`'s keys.
func drawn() -> Dictionary:
	var info := RenderAdapter.frame_render_info(get_viewport())
	return {RuntimeBudget.KEY_DRAW_CALLS: info["draw_calls"], RuntimeBudget.KEY_TRIANGLES: info["triangles"]}


## One line for a status label: the frame time against its budget, then draw calls.
func describe() -> String:
	var stats := summary()
	var info := drawn()
	return "Frame %.1f ms (95th %.1f, budget %.1f), %d draw calls, %d triangles" % [stats[FrameStats.KEY_MEAN_MS], stats[FrameStats.KEY_P95_MS], RuntimeBudget.frame_budget_ms(tier), info[RuntimeBudget.KEY_DRAW_CALLS], info[RuntimeBudget.KEY_TRIANGLES]]
