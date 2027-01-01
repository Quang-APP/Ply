@tool
class_name PlyPlayer
extends Node2D
## Native Godot 2D skeletal playback. No per-bone scene nodes, JSON or texture reads
## in the animation loop. Each instance shares the compiled asset and owns its pose.

signal animation_started(animation_id: String)
signal animation_finished(animation_id: String)
signal animation_looped(animation_id: String, loops: int)
signal animation_event(animation_id: String, event_name: String, value: String, event_time: float)
signal events_skipped(animation_id: String, count: int)
signal mix_event(mix_id: String, layer: int, animation_id: String, event_name: String, value: String, event_time: float)

enum UpdateMode { IDLE, PHYSICS, MANUAL }
const MAX_EVENTS_PER_ADVANCE := 4096
const IK_EPS := 0.0001

@export var asset: PlyAsset:
	set(value):
		if asset == value:
			return
		if asset != null and asset.changed.is_connected(_rebuild):
			asset.changed.disconnect(_rebuild)
		asset = value
		if asset != null:
			asset.changed.connect(_rebuild)
		if is_inside_tree():
			_rebuild()

@export var autoplay: String = ""
@export var update_mode: UpdateMode = UpdateMode.IDLE:
	set(value):
		update_mode = value
		_refresh_processing()
@export_range(0.0, 32.0, 0.01) var speed_scale: float = 1.0:
	set(value):
		speed_scale = clampf(value, 0.0, 32.0) if is_finite(value) else 1.0
		_refresh_processing()

## Hair, tails and clothes swing by themselves. Off shows the animation alone.
@export var sway: bool = true:
	set(value):
		sway = value
		reset_sway()
		_refresh_processing()
## A breeze for this figure on top of its own, from -1 (left) to 1 (right).
@export_range(-1.0, 1.0, 0.01) var wind: float = 0.0

var _animation := -1
var _time := 0.0
var _loop := false
var _playing := false
var _skin := -1
var _skin_set := -1
var _skin_component_slots := PackedInt32Array()
var _mix := -1
var _mixer := PlyMixing.new()
var _pose := PackedFloat32Array()
var _before_ik := PackedFloat32Array()
var _world: Array[Transform2D] = []
# The pose before anything swings, kept only for figures that have something swinging.
var _still: Array[Transform2D] = []
var _sway: PlySway
var _slot_attachment := PackedInt32Array()
var _overrides := PackedInt32Array()
var _visible_slots := PackedByteArray()
var _colors := PackedColorArray()
var _mesh_buffers: Array[PackedVector2Array] = []
# V2 channels have per-instance authored state and explicit, persistent manual overrides.
var _animated_attachments := PackedInt32Array()
var _authored_visibility := PackedByteArray()
var _authored_colors := PackedColorArray()
var _visibility_override := PackedInt32Array()
var _color_override := PackedColorArray()
var _color_override_set := PackedByteArray()
var _base_slot_order := PackedInt32Array()
var _slot_order := PackedInt32Array()
var _deform_tracks: Array[Dictionary] = []
var _deform_indices := PackedInt32Array()
var _deform_amounts := PackedFloat32Array()
var _advanced_animation := -2
var _advanced_has_tracks := false
var _blend_from := PackedFloat32Array()
var _blend_duration := 0.0
var _blend_elapsed := 0.0
var _path_points := PackedVector2Array()
var _path_control_cache: Array[PackedVector2Array] = []
var _path_length_cache: Array[PackedFloat32Array] = []
var _path_lengths := PackedFloat32Array()
var _path_updates := PackedVector3Array()
var skipped_live_constraints := 0
var skipped_imported_ik := 0
var _bone_overrides: Dictionary = {}
var _constraint_overrides: Dictionary = {}
var _clip_ranks := PackedInt32Array()
var _clip_world: Array[PackedVector2Array] = []
var _clip_points := PackedVector2Array()
var _clip_uv := PackedVector2Array()
var _clip_indices := PackedInt32Array()
var _clip_poly := PackedVector2Array()
var _clip_poly_uv := PackedVector2Array()
var _clip_next := PackedVector2Array()
var _clip_next_uv := PackedVector2Array()

var _transition_visibility := PackedByteArray()
var _transition_colors := PackedColorArray()
var _transition_attachments := PackedInt32Array()
var _transition_order := PackedInt32Array()
var _transition_deforms: Array[PackedVector2Array] = []

func _ready() -> void:
	_rebuild()
	if not Engine.is_editor_hint() and not autoplay.is_empty():
		if not play(autoplay):
			play_mix(autoplay)

func _rebuild() -> void:
	_mix = -1
	_skin_set = -1
	_mixer = PlyMixing.new()
	_playing = false
	_animation = -1
	_time = 0.0
	_blend_from.clear()
	_blend_duration = 0.0
	_blend_elapsed = 0.0
	_clear_transition_visuals()
	_pose.clear()
	_before_ik.clear()
	_world.clear()
	_still.clear()
	_sway = null
	_bone_overrides.clear()
	_constraint_overrides.clear()
	_path_points.clear()
	_path_control_cache.clear()
	_path_length_cache.clear()
	_path_lengths.clear()
	_path_updates.clear()
	_clip_world.clear()
	_clip_ranks.clear()
	_clip_points.clear()
	_clip_uv.clear()
	_clip_indices.clear()
	_slot_attachment.clear()
	_skin_component_slots.clear()
	_overrides.clear()
	_visible_slots.clear()
	_colors.clear()
	_mesh_buffers.clear()
	_animated_attachments.clear()
	_authored_visibility.clear()
	_authored_colors.clear()
	_visibility_override.clear()
	_color_override.clear()
	_color_override_set.clear()
	_base_slot_order.clear()
	_slot_order.clear()
	_deform_tracks.clear()
	_deform_indices.clear()
	_deform_amounts.clear()
	_advanced_animation = -2
	_advanced_has_tracks = false
	if asset != null:
		var count := asset.bone_ids.size()
		_pose.resize(count * 5)
		_before_ik.resize(count * 5)
		_world.resize(count)
		for i in count:
			_world[i] = Transform2D.IDENTITY
		if not asset.sway.is_empty():
			_sway = PlySway.new(asset)
		var slots := asset.slots.size()
		_slot_attachment.resize(slots)
		_overrides.resize(slots)
		_overrides.fill(-2) # -2 inherits; -1 explicitly hides an attachment.
		_visible_slots.resize(slots)
		_colors.resize(slots)
		for i in slots:
			_visible_slots[i] = 1 if asset.slots[i].visible else 0
			_colors[i] = asset.slots[i].color
			_base_slot_order.append(i)
		_slot_order = _base_slot_order
		if asset.schema_version >= 2:
			_animated_attachments.resize(slots)
			_animated_attachments.fill(-2)
			_authored_visibility = _visible_slots.duplicate()
			_authored_colors = _colors.duplicate()
			_visibility_override.resize(slots)
			_visibility_override.fill(-1)
			_color_override.resize(slots)
			_color_override_set.resize(slots)
			_color_override_set.fill(0)
			_deform_tracks.resize(asset.attachments.size())
			for i in _deform_tracks.size():
				_deform_tracks[i] = {}
			_deform_indices.resize(asset.attachments.size())
			_deform_amounts.resize(asset.attachments.size())
		_mesh_buffers.resize(asset.attachments.size())
		for i in asset.attachments.size():
			var mesh: Dictionary = asset.attachments[i].mesh
			if not mesh.is_empty():
				var buffer := PackedVector2Array()
				buffer.resize(mesh.points.size())
				_mesh_buffers[i] = buffer
		_skin = asset.default_skin
		_skin_set = asset.default_skin_set
		_refresh_attachments()
		_evaluate()
	else:
		_skin = -1
		_skin_set = -1
		queue_redraw()
	_refresh_processing()

func _refresh_processing() -> void:
	var active := (_playing or _sway != null and sway) and speed_scale > 0.0 and not Engine.is_editor_hint()
	set_process(active and update_mode == UpdateMode.IDLE)
	set_physics_process(active and update_mode == UpdateMode.PHYSICS)

func _process(delta: float) -> void:
	advance(delta)

func _physics_process(delta: float) -> void:
	advance(delta)

## Explicit raw-source loader for local res:// tools. Exported games should use imported .plyanim Resources.
func load_source(path: String) -> Error:
	var result := PlyCompiler.load_path(path)
	if not result.ok:
		push_error("Ply: %s" % result.error)
		return ERR_INVALID_DATA
	asset = result.asset
	return OK

## Start an animation by stable ID or name. A non-null bool overrides its default loop.
## blend_seconds blends from the current authored pose; IK is applied once to the blended result.
func play(id_or_name: String, loop_override: Variant = null, blend_seconds: float = 0.0) -> bool:
	if asset == null or (loop_override != null and not loop_override is bool) or not is_finite(blend_seconds):
		return false
	if _pose.size() != asset.rest.size():
		_rebuild()
	var index := asset.animation_index(id_or_name)
	if index < 0:
		return false
	_begin_transition(blend_seconds)
	_mix = -1
	_advanced_animation = -2
	_animation = index
	_time = 0.0
	_loop = bool(asset.animations[index].loop) if loop_override == null else bool(loop_override)
	_playing = true
	_evaluate()
	_refresh_processing()
	var id := asset.animation_ids[index]
	# Time-zero timeline markers fire on a loop wrap, not on initial play.
	animation_started.emit(id)
	return true

func pause() -> void:
	_playing = false
	_refresh_processing()

func resume() -> void:
	if asset == null or (_animation < 0 and _mix < 0):
		return
	if not _loop and _time >= duration_seconds():
		return
	_playing = true
	_refresh_processing()

func stop(reset_pose: bool = true) -> void:
	_mix = -1
	_advanced_animation = -2
	_playing = false
	_animation = -1
	_time = 0.0
	_blend_duration = 0.0
	_blend_from.clear()
	if reset_pose and asset != null:
		_evaluate()
	_refresh_processing()

func is_playing() -> bool:
	return _playing

func current_animation() -> String:
	return asset.mix_ids[_mix] if asset != null and _mix >= 0 else (asset.animation_ids[_animation] if asset != null and _animation >= 0 else "")

func position_seconds() -> float:
	return _time

func duration_seconds() -> float:
	return float(asset.mixes[_mix].duration) if asset != null and _mix >= 0 else (float(asset.animations[_animation].duration) if asset != null and _animation >= 0 else 0.0)

## Seek samples the exact endpoint even when the clip loops. Forward seek can emit crossed events.
## Backward seek is a scrub, not retroactive event playback.
func seek(seconds: float, emit_events: bool = false) -> bool:
	if asset != null and _mix >= 0 and is_finite(seconds):
		var previous := _time
		var id := asset.mix_ids[_mix]
		var m: Dictionary = asset.mixes[_mix]
		_time = clampf(seconds, 0.0, duration_seconds())
		_blend_from.clear()
		_blend_duration = 0.0
		_evaluate()
		if emit_events and _time > previous:
			var result := _mixer.events_between(asset,m,previous,_time,false,MAX_EVENTS_PER_ADVANCE)
			_emit_mix_events(id,result.pending,result.skipped)
		return true
	if asset == null or _animation < 0 or not is_finite(seconds):
		return false
	var animation := asset.animations[_animation]
	var id := asset.animation_ids[_animation]
	var previous := _time
	_time = clampf(seconds, 0.0, float(animation.duration))
	_blend_from.clear()
	_blend_duration = 0.0
	_evaluate()
	if emit_events and _time > previous:
		var pending: Array[Dictionary] = []
		var skipped := _collect_segment(animation.events, previous, _time, false, pending)
		_emit_pending(id, pending, skipped)
	return true

## Advance from game code in manual mode; respects speed_scale. Pose and mesh buffers are reused.
func advance(delta: float) -> void:
	_advance_clip(delta)
	if _sway != null and sway and is_finite(delta) and delta > 0.0 and _still.size() == _world.size():
		if _sway.go(_still, _world, asset.bone_parents, _place(), minf(delta * speed_scale, 0.25), wind):
			queue_redraw()

## Starts the swinging anew, for example after the figure was put somewhere else.
func reset_sway() -> void:
	if _sway != null:
		_sway.reset()
		_evaluate()

## A sudden push for everything that swings, in pixels a second: a hit, a landing, a gust.
func push_sway(impulse: Vector2) -> void:
	if _sway != null:
		_sway.push(impulse)

func _place() -> Transform2D:
	return global_transform if is_inside_tree() else transform

func _advance_clip(delta: float) -> void:
	if not _playing or asset == null or (_animation < 0 and _mix < 0) or not is_finite(delta) or delta <= 0.0 or delta > 86400.0 or speed_scale <= 0.0:
		return
	var step := delta * speed_scale
	if _mix >= 0:
		_advance_mix(step)
		return
	var animation := asset.animations[_animation]
	var d: float = animation.duration
	var previous := _time
	var id := asset.animation_ids[_animation]
	var loops := 0
	var finished := false
	var skipped := 0
	var pending: Array[Dictionary] = []
	var events: Array = animation.events
	if _loop:
		var total := previous + step
		loops = int(floor(total / d))
		_time = fposmod(total, d)
		if not events.is_empty():
			if loops == 0:
				skipped += _collect_segment(events, previous, _time, false, pending)
			else:
				skipped += _collect_segment(events, previous, d, false, pending)
				var full_loops := loops - 1
				# Once the event budget is full, count the remainder without iterating loops.
				while full_loops > 0 and pending.size() < MAX_EVENTS_PER_ADVANCE:
					skipped += _collect_segment(events, 0.0, d, true, pending)
					full_loops -= 1
				skipped += full_loops * events.size()
				skipped += _collect_segment(events, 0.0, _time, true, pending)
	else:
		_time = minf(previous + step, d)
		if not events.is_empty():
			skipped += _collect_segment(events, previous, _time, false, pending)
		if _time >= d:
			finished = true
			_playing = false
			_refresh_processing()
	if _blend_duration > 0.0:
		_blend_elapsed = minf(_blend_elapsed + step, _blend_duration)
	_evaluate()
	# Commit time/pose before calling handlers; callbacks may start another clip.
	_emit_pending(id, pending, skipped)
	if loops > 0:
		animation_looped.emit(id, loops)
	if finished:
		animation_finished.emit(id)

func _event_lower(events: Array, time: float, inclusive: bool) -> int:
	var lo := 0
	var hi := events.size()
	while lo < hi:
		var m := (lo + hi) >> 1
		var t: float = events[m].time
		if t < time or (not inclusive and t == time):
			lo = m + 1
		else:
			hi = m
	return lo

func _collect_segment(events: Array, from: float, to: float, include_from: bool, pending: Array[Dictionary]) -> int:
	if events.is_empty() or from > to:
		return 0
	var begin := _event_lower(events, from, include_from)
	var end := _event_lower(events, to, false)
	var allowed := mini(end - begin, maxi(0, MAX_EVENTS_PER_ADVANCE - pending.size()))
	for i in range(begin, begin + allowed):
		pending.append(events[i])
	return end - begin - allowed

func _emit_pending(id: String, pending: Array[Dictionary], skipped: int) -> void:
	for e in pending:
		animation_event.emit(id, e.name, e.value, e.time)
	if skipped > 0:
		events_skipped.emit(id, skipped)

static func _bezier(t: float, x1: float, y1: float, x2: float, y2: float) -> float:
	if t <= 0.0:
		return 0.0
	if t >= 1.0:
		return 1.0
	var lo := 0.0
	var hi := 1.0
	for _iteration in 16:
		var m := (lo + hi) * 0.5
		var v := 1.0 - m
		var x := 3.0 * v * v * m * x1 + 3.0 * v * m * m * x2 + m * m * m
		if x < t:
			lo = m
		else:
			hi = m
	var p := (lo + hi) * 0.5
	var q := 1.0 - p
	return 3.0 * q * q * p * y1 + 3.0 * q * p * p * y2 + p * p * p

# The imported cubic keeps its authored control values. Ten uniformly
# parameterized segments approximate the x-to-y relationship, matching Rust.
static func _imported_bezier(t: float, x1: float, y1: float, x2: float, y2: float) -> float:
	if t <= 0.0:
		return 0.0
	if t >= 1.0:
		return 1.0
	var px := 0.0
	var py := 0.0
	for i in range(1, 11):
		var p := i / 10.0
		var q := 1.0 - p
		var nx := 3.0 * q * q * p * x1 + 3.0 * q * p * p * x2 + p * p * p
		var ny := 3.0 * q * q * p * y1 + 3.0 * q * p * p * y2 + p * p * p
		if t <= nx and nx > px:
			return py + (ny - py) * (t - px) / (nx - px)
		px = nx
		py = ny
	return 1.0

static func sample_track(track: Dictionary, time: float) -> float:
	var times: PackedFloat64Array = track.times
	var values: PackedFloat32Array = track.values
	if time <= times[0]:
		return values[0]
	var last := times.size() - 1
	if time >= times[last]:
		return values[last]
	var lo := 0
	var hi := last
	while hi - lo > 1:
		var mid := (hi + lo) >> 1
		if times[mid] <= time:
			lo = mid
		else:
			hi = mid
	var kind: int = track.kinds[lo]
	if kind == 1:
		return values[lo]
	var u := (time - times[lo]) / (times[hi] - times[lo])
	if kind == 2:
		var c: PackedFloat32Array = track.curves
		var offset := lo * 4
		u = _imported_bezier(u, c[offset], c[offset + 1], c[offset + 2], c[offset + 3]) if track.get("imported_curve", false) else _bezier(u, c[offset], c[offset + 1], c[offset + 2], c[offset + 3])
	# Rotation keys are scalar and can express full turns; don't lerp_angle authored keys.
	return lerpf(values[lo], values[hi], u)

func _evaluate() -> void:
	if asset == null:
		return
	for i in _pose.size():
		_pose[i] = asset.rest[i]
	if _mix >= 0:
		_mixer.sample(self, asset.mixes[_mix], _time)
	elif _animation >= 0:
		for track in asset.animations[_animation].tracks:
			if asset.imported_rig and _time < track.times[0]:
				continue
			var component: int = track.component
			var value := sample_track(track, _time)
			if component % 5 >= 3 and absf(value) < IK_EPS:
				value = -IK_EPS if value < 0.0 else IK_EPS
			_pose[component] = value
	if _blend_duration > 0.0 and _blend_from.size() == _pose.size():
		var amount := clampf(_blend_elapsed / _blend_duration, 0.0, 1.0)
		if amount < 1.0:
			for i in _pose.size():
				_pose[i] = _angle_mix(_blend_from[i], _pose[i], amount) if i % 5 == 2 else lerpf(_blend_from[i], _pose[i], amount)
		else:
			_blend_duration = 0.0
			_blend_from.clear()
	if not _bone_overrides.is_empty():
		_apply_bone_overrides()
	for i in _pose.size():
		if i % 5 >= 3 and absf(_pose[i]) < IK_EPS:
			_pose[i] = -IK_EPS if _pose[i] < 0.0 else IK_EPS
		_before_ik[i] = _pose[i]
	_forward_kinematics()
	for raw in asset.constraints:
		var c: Dictionary = raw if _constraint_overrides.is_empty() else _constraint_overrides.get(raw.id,raw)
		if _solve_ik(c):
			_forward_kinematics()
	skipped_imported_ik = 0
	if asset.imported_rig:
		for raw in asset.imported_ik:
			var c: Dictionary = raw if _constraint_overrides.is_empty() else _constraint_overrides.get(raw.id, raw)
			if not _solve_imported_ik(c):
				skipped_imported_ik += 1
	if asset.schema_version >= 3:
		_apply_live_constraints()
	if _sway != null and sway:
		_still = _world.duplicate()
		_sway.go(_still, _world, asset.bone_parents, _place(), 0.0, 0.0)
	if asset.schema_version >= 2:
		if _mix < 0:
			_evaluate_advanced()
		_apply_transition_visuals()
	queue_redraw()

# Locate the last key at/before the sample; a first key holds before its time.
static func _key_index(times: PackedFloat64Array, time: float) -> int:
	if time <= times[0]:
		return 0
	var lo := 0
	var hi := times.size()
	while hi - lo > 1:
		var mid := (hi + lo) >> 1
		if times[mid] <= time:
			lo = mid
		else:
			hi = mid
	return lo

static func _key_mix(track: Dictionary, index: int, time: float) -> float:
	var times: PackedFloat64Array = track.times
	if index + 1 >= times.size() or time <= times[index] or track.kinds[index] == 1:
		return 0.0
	var u := clampf((time - times[index]) / (times[index + 1] - times[index]), 0.0, 1.0)
	if track.kinds[index] == 2:
		var c: PackedFloat32Array = track.curves
		var i := index * 4
		return _imported_bezier(u, c[i], c[i + 1], c[i + 2], c[i + 3]) if track.get("imported_curve", false) else _bezier(u, c[i], c[i + 1], c[i + 2], c[i + 3])
	return u

func _evaluate_advanced() -> void:
	var changed := _advanced_animation != _animation
	if not changed and not _advanced_has_tracks:
		return
	if changed:
		_advanced_animation = _animation
		_advanced_has_tracks = false
		_animated_attachments.fill(-2)
		_slot_order = _base_slot_order
		for i in asset.slots.size():
			_authored_visibility[i] = 1 if asset.slots[i].visible else 0
			_authored_colors[i] = asset.slots[i].color
			_visible_slots[i] = _authored_visibility[i] if _visibility_override[i] < 0 else _visibility_override[i]
			_colors[i] = _authored_colors[i] if _color_override_set[i] == 0 else _color_override[i]
		for i in _deform_tracks.size():
			_deform_tracks[i] = {}
		if _animation >= 0:
			var incoming: Dictionary = asset.animations[_animation]
			_advanced_has_tracks = not (incoming.visibility_tracks.is_empty() and incoming.color_tracks.is_empty() and incoming.attachment_tracks.is_empty() and incoming.deform_tracks.is_empty() and incoming.draw_order.is_empty())
			for track in incoming.deform_tracks:
				_deform_tracks[track.attachment] = track
	var attachments_dirty := changed
	if _animation >= 0:
		var a: Dictionary = asset.animations[_animation]
		for track in a.visibility_tracks:
			var slot: int = track.slot
			_authored_visibility[slot] = int(asset.slots[slot].visible) if asset.imported_rig and _time < track.times[0] else track.values[_key_index(track.times, _time)]
			if _visibility_override[slot] < 0:
				_visible_slots[slot] = _authored_visibility[slot]
		for track in a.attachment_tracks:
			var slot: int = track.slot
			var value: int = -2 if asset.imported_rig and _time < track.times[0] else track.values[_key_index(track.times, _time)]
			if _animated_attachments[slot] != value:
				_animated_attachments[slot] = value
				attachments_dirty = true
		for track in a.color_tracks:
			var slot: int = track.slot
			var index := _key_index(track.times, _time)
			var values: PackedColorArray = track.values
			_authored_colors[slot] = asset.slots[slot].color if asset.imported_rig and _time < track.times[0] else values[index].lerp(values[mini(index + 1, values.size() - 1)], _key_mix(track, index, _time))
			if _color_override_set[slot] == 0:
				_colors[slot] = _authored_colors[slot]
		var order: Dictionary = a.draw_order
		if not order.is_empty():
			_slot_order = _base_slot_order if asset.imported_rig and _time < order.times[0] else order.values[_key_index(order.times, _time)]
		for track in a.deform_tracks:
			if asset.imported_rig and _time < track.times[0]:
				_deform_tracks[track.attachment] = {}
				continue
			_deform_tracks[track.attachment] = track
			var index := _key_index(track.times, _time)
			# Sample only the segment; dense offsets remain shared and are evaluated
			# lazily for a drawn/queried attachment. No per-frame arrays are created.
			_deform_indices[track.attachment] = index
			_deform_amounts[track.attachment] = _key_mix(track, index, _time)
	if attachments_dirty:
		_refresh_attachments()

func _forward_kinematics(subtree := PackedInt32Array()) -> void:
	var order := asset.bone_order if subtree.is_empty() else subtree
	for bone in order:
		var local := PlyCompiler.transform(_pose, bone * 5)
		var parent: int = asset.bone_parents[bone]
		if parent < 0:
			_world[bone] = local
		elif not asset.imported_rig or asset.imported_inherit[bone] == 0:
			_world[bone] = _world[parent] * local
		else:
			_world[bone] = PlyCompiler.compose(_world[parent], local, _pose[bone * 5 + 2], Vector2(_pose[bone * 5 + 3], _pose[bone * 5 + 4]), asset.imported_inherit[bone])

static func _near(a: float, b: float) -> bool:
	return absf(a - b) <= maxf(IK_EPS, IK_EPS * maxf(absf(a), absf(b)))

static func _angle_mix(a: float, b: float, amount: float) -> float:
	return a + (fposmod(b - a + PI, TAU) - PI) * amount

# The soft-reach quadratic and offset-aware triangle match the native
# imported solver. Never replace source keys with frame-by-frame poses.
static func _imported_soft_distance(distance: float, reach: float, softness: float) -> float:
	if softness <= 0.0 or distance <= reach - softness:
		return distance
	var q := clampf(distance - (reach - softness), 0.0, 2.0 * softness)
	return reach - softness + q - q * q / (4.0 * softness) + maxf(0.0, distance - (reach + softness))

func _solve_imported_ik(c: Dictionary) -> bool:
	if c.mix <= 0.0:
		return true
	var u: int = c.upper * 5
	var l: int = c.lower * 5
	var parent_i: int = asset.bone_parents[c.upper]
	var parent := _world[parent_i] if parent_i >= 0 else Transform2D.IDENTITY
	var sx := _pose[u + 3]
	var sy := _pose[u + 4]
	var lsx := _pose[l + 3]
	# The analytic triangle assumes a uniformly scaled, normally inherited
	# chain. Unsupported authored geometry skips cleanly instead of distorting.
	if not parent.is_finite() or absf(parent.determinant()) < 1e-8 or sx <= 0.0 or sy <= 0.0 or lsx <= 0.0:
		return false
	if absf(sx - sy) > maxf(1e-5, 1e-5 * maxf(absf(sx), absf(sy))) or asset.imported_inherit[c.upper] != 0 or asset.imported_inherit[c.lower] != 0:
		return false
	var delta := parent.affine_inverse() * _world[c.target].origin - Vector2(_pose[u], _pose[u + 1])
	var joint := Vector2(_pose[l] * sx, _pose[l + 1] * sy)
	var a := joint.length()
	var b := asset.bone_lengths[c.lower] * lsx * sx
	if not delta.is_finite() or a <= 1e-5 or b <= 1e-5:
		return false
	var reach := a + b
	var elbow_offset := joint.angle()
	var next_sx := sx
	var effective := _imported_soft_distance(delta.length(), reach, c.softness)
	if c.stretch and effective > reach:
		var factor: float = 1.0 + (effective / reach - 1.0) * c.mix
		next_sx *= factor
		var stretched := Vector2(_pose[l] * next_sx, _pose[l + 1] * sy)
		a = stretched.length()
		b *= factor
		elbow_offset = stretched.angle()
	var distance := clampf(effective, absf(a - b) + 1e-5, maxf(a + b - 1e-5, absf(a - b) + 1e-5))
	var bend: float = acos(clampf((distance * distance - a * a - b * b) / (2.0 * a * b), -1.0, 1.0)) * c.bend
	var first := delta.angle() - atan2(b * sin(bend), a + b * cos(bend))
	var up_rotation := _angle_mix(_pose[u + 2], first - elbow_offset, c.mix)
	var lo_rotation := _angle_mix(_pose[l + 2], bend + elbow_offset, c.mix)
	if not is_finite(next_sx) or not is_finite(up_rotation) or not is_finite(lo_rotation):
		return false
	_pose[u + 3] = next_sx
	_pose[u + 2] = up_rotation
	_pose[l + 2] = lo_rotation
	_forward_kinematics(c.get("affected", PackedInt32Array()))
	return true

func _solve_ik(c: Dictionary) -> bool:
	if c.mix <= 0.0:
		return false
	var upper: int = c.upper
	var lower: int = c.lower
	var u := upper * 5
	var l := lower * 5
	var sx := _pose[u + 3]
	var sy := _pose[u + 4]
	var sx_lower := _pose[l + 3]
	var len_upper := asset.bone_lengths[upper]
	var len_lower := asset.bone_lengths[lower]
	# Dynamic authored poses can invalidate the analytic chain. Skip, never introduce NaN.
	if sx <= IK_EPS or sx_lower <= IK_EPS or not _near(sx, sy) or len_upper <= 0.0 or len_lower <= 0.0:
		return false
	if not _near(_pose[l], len_upper) or not _near(_pose[l + 1], 0.0):
		return false
	var parent: int = asset.bone_parents[upper]
	var p := _world[parent] if parent >= 0 else Transform2D.IDENTITY
	if not p.is_finite() or not _world[c.target].is_finite() or absf(p.determinant()) < IK_EPS:
		return false
	var target: Vector2 = p.affine_inverse() * _world[c.target].origin
	var delta := target - Vector2(_pose[u], _pose[u + 1])
	var l1 := len_upper * sx
	var l2 := len_lower * sx * sx_lower
	if not is_finite(l1) or not is_finite(l2) or l1 <= IK_EPS or l2 <= IK_EPS or not delta.is_finite():
		return false
	var near := absf(l1 - l2) + IK_EPS
	var far := maxf(l1 + l2 - IK_EPS, near)
	var distance := clampf(delta.length(), near, far)
	var elbow := acos(clampf((distance * distance - l1 * l1 - l2 * l2) / (2.0 * l1 * l2), -1.0, 1.0)) * float(c.bend)
	var upper_goal := atan2(delta.y, delta.x) - atan2(l2 * sin(elbow), l1 + l2 * cos(elbow))
	_pose[u + 2] = _angle_mix(_pose[u + 2], upper_goal, c.mix)
	_pose[l + 2] = _angle_mix(_pose[l + 2], elbow, c.mix)
	return true

## Skeleton-space bone transform; multiply by global_transform for a world-space socket.
func bone_transform(id: String) -> Transform2D:
	if asset == null:
		return Transform2D.IDENTITY
	var i := asset.bone_ids.find(id)
	return _world[i] if i >= 0 and i < _world.size() and _world[i].is_finite() else Transform2D.IDENTITY

func global_bone_transform(id: String) -> Transform2D:
	return global_transform * bone_transform(id)

## Empty ID restores base slot attachments; otherwise select a skin by ID/name.
func set_skin(id_or_name: String) -> bool:
	if asset == null or _slot_attachment.size() != asset.slots.size():
		return false
	var index := -1 if id_or_name.is_empty() else asset.skin_index(id_or_name)
	if index < 0 and not id_or_name.is_empty():
		return false
	_skin_set = -1
	_skin_component_slots.clear()
	_skin = index
	_refresh_attachments()
	queue_redraw()
	return true

func _refresh_attachments() -> void:
	if asset == null:
		return
	for i in asset.slots.size():
		var attachment: int = asset.slots[i].attachment
		if not _skin_component_slots.is_empty():
			var replacement: int = _skin_component_slots[i]
			if replacement >= 0:
				attachment = replacement
		elif _skin_set >= 0:
			var replacement: int = asset.skin_sets[_skin_set].slots[i]
			if replacement >= 0:
				attachment = replacement
		elif _skin >= 0:
			var replacement: int = asset.skins[_skin].slots[i]
			if replacement >= 0:
				attachment = replacement
		if asset.schema_version >= 2 and _animated_attachments[i] != -2:
			attachment = _animated_attachments[i]
		if _transition_fraction() < 0.5 and i < _transition_attachments.size():
			attachment = _transition_attachments[i]
		if _overrides[i] != -2:
			attachment = _overrides[i]
		_slot_attachment[i] = attachment

## Override only this instance's slot. An empty ID hides it; clear_attachment_override restores the skin.
func set_attachment(slot_id: String, attachment_id: String) -> bool:
	if asset == null or _slot_attachment.size() != asset.slots.size():
		return false
	var slot := asset.slot_ids.find(slot_id)
	var attachment := -1 if attachment_id.is_empty() else asset.attachment_ids.find(attachment_id)
	if slot < 0 or (attachment < 0 and not attachment_id.is_empty()) or (attachment >= 0 and asset.attachments[attachment].slot != slot):
		return false
	_overrides[slot] = attachment
	_refresh_attachments()
	queue_redraw()
	return true

func clear_attachment_override(slot_id: String) -> bool:
	if asset == null or _slot_attachment.size() != asset.slots.size():
		return false
	var slot := asset.slot_ids.find(slot_id)
	if slot < 0:
		return false
	_overrides[slot] = -2
	_refresh_attachments()
	queue_redraw()
	return true

func set_slot_visible(slot_id: String, value: bool) -> bool:
	if asset == null or _slot_attachment.size() != asset.slots.size():
		return false
	var slot := asset.slot_ids.find(slot_id)
	if slot < 0:
		return false
	_visible_slots[slot] = 1 if value else 0
	if asset.schema_version >= 2:
		_visibility_override[slot] = _visible_slots[slot]
	queue_redraw()
	return true

func set_slot_color(slot_id: String, color: Color) -> bool:
	if asset == null or _slot_attachment.size() != asset.slots.size():
		return false
	var slot := asset.slot_ids.find(slot_id)
	if slot < 0 or not is_finite(color.r) or not is_finite(color.g) or not is_finite(color.b) or not is_finite(color.a):
		return false
	_colors[slot] = color.clamp()
	if asset.schema_version >= 2:
		_color_override[slot] = _colors[slot]
		_color_override_set[slot] = 1
	queue_redraw()
	return true

## Release explicit per-instance overrides so the authored channel can play again.
func clear_slot_visibility_override(slot_id: String) -> bool:
	if asset == null or _slot_attachment.size() != asset.slots.size():
		return false
	var slot := asset.slot_ids.find(slot_id)
	if slot < 0:
		return false
	if asset.schema_version >= 2:
		_visibility_override[slot] = -1
		_visible_slots[slot] = _authored_visibility[slot]
	else:
		_visible_slots[slot] = 1 if asset.slots[slot].visible else 0
	queue_redraw()
	return true

func clear_slot_color_override(slot_id: String) -> bool:
	if asset == null or _slot_attachment.size() != asset.slots.size():
		return false
	var slot := asset.slot_ids.find(slot_id)
	if slot < 0:
		return false
	if asset.schema_version >= 2:
		_color_override_set[slot] = 0
		_colors[slot] = _authored_colors[slot]
	else:
		_colors[slot] = asset.slots[slot].color
	queue_redraw()
	return true

func slot_visible(slot_id: String) -> bool:
	var slot := asset.slot_ids.find(slot_id) if asset != null else -1
	return slot >= 0 and slot < _visible_slots.size() and _visible_slots[slot] != 0

func slot_color(slot_id: String) -> Color:
	var slot := asset.slot_ids.find(slot_id) if asset != null else -1
	return _colors[slot] if slot >= 0 and slot < _colors.size() else Color.TRANSPARENT

## Stable slot IDs in evaluated back-to-front order.
func draw_order() -> PackedStringArray:
	var result := PackedStringArray()
	if asset != null:
		for slot in _effective_order():
			result.append(asset.slot_ids[slot])
	return result

func slot_attachment(slot_id: String) -> String:
	if asset == null:
		return ""
	var slot := asset.slot_ids.find(slot_id)
	if slot < 0 or slot >= _slot_attachment.size():
		return ""
	var index := _slot_attachment[slot]
	return asset.attachment_ids[index] if index >= 0 else ""

func _mesh_positions(index: int, matrix: Transform2D) -> PackedVector2Array:
	var mesh: Dictionary = asset.attachments[index].mesh
	var points: PackedVector2Array = mesh.points
	var offsets: PackedInt32Array = mesh.offsets
	var bones: PackedInt32Array = mesh.bones
	var weights: PackedFloat32Array = mesh.weights
	var local_points: PackedVector2Array = mesh.local_points
	var result := _mesh_buffers[index]
	# Legacy and unblended authored deformation keeps the original tight kernel.
	if _mix < 0 and _blend_duration <= 0.0 and asset.schema_version >= 2 and not _deform_tracks[index].is_empty():
		var deform: Dictionary = _deform_tracks[index]
		var deform_values: PackedVector2Array = deform.values
		var left := _deform_indices[index] * points.size()
		var right := mini(_deform_indices[index] + 1, deform.times.size() - 1) * points.size()
		var amount := _deform_amounts[index]
		var basis: Dictionary = mesh.deform_basis
		for i in points.size():
			var delta := deform_values[left + i].lerp(deform_values[right + i], amount)
			var begin := offsets[i]
			var end := offsets[i + 1]
			if begin == end:
				result[i] = matrix * (points[i] + delta)
			else:
				var world_point := Vector2.ZERO
				for j in range(begin, end):
					var local := local_points[j]
					if delta != Vector2.ZERO:
						var conversion: Transform2D = basis[bones[j]]
						local += conversion.basis_xform(delta)
					world_point += (_world[bones[j]] * local) * weights[j]
				result[i] = world_point
			if not result[i].is_finite():
				return PackedVector2Array()
	elif _has_pose_deform(index):
		# Resolve the authored segment and transition once per attachment, not
		# once per vertex. The exact same interpolation is reused below.
		var mixed := _mix >= 0
		var values := PackedVector2Array()
		var left := 0
		var right := 0
		var amount := 0.0
		if mixed:
			values = _mixer.deforms[index]
		elif asset.schema_version >= 2 and not _deform_tracks[index].is_empty():
			var deform: Dictionary = _deform_tracks[index]
			values = deform.values
			left = _deform_indices[index] * points.size()
			right = mini(_deform_indices[index] + 1, deform.times.size() - 1) * points.size()
			amount = _deform_amounts[index]
		var fraction := _transition_fraction()
		var previous := PackedVector2Array()
		if fraction < 1.0 and index < _transition_deforms.size():
			previous = _transition_deforms[index]
		var has_target := not values.is_empty()
		var has_previous := not previous.is_empty()
		var basis: Dictionary = mesh.deform_basis
		for i in points.size():
			var delta := Vector2.ZERO
			if has_target:
				delta = values[i] if mixed else values[left + i].lerp(values[right + i],amount)
			if fraction < 1.0:
				delta = previous[i].lerp(delta,fraction) if has_previous else Vector2.ZERO.lerp(delta,fraction)
			var begin := offsets[i]
			var end := offsets[i + 1]
			if begin == end:
				result[i] = matrix * (points[i] + delta)
			else:
				var world_point := Vector2.ZERO
				for j in range(begin, end):
					var local := local_points[j]
					if delta != Vector2.ZERO:
						var conversion: Transform2D = basis[bones[j]]
						local += conversion.basis_xform(delta)
					world_point += (_world[bones[j]] * local) * weights[j]
				result[i] = world_point
			if not result[i].is_finite():
				return PackedVector2Array()
	else:
		# Keep the v1/unkeyed fast path identical: no deform lookups or vector work.
		for i in points.size():
			var begin := offsets[i]
			var end := offsets[i + 1]
			if begin == end:
				result[i] = matrix * points[i]
			else:
				var world_point := Vector2.ZERO
				for j in range(begin, end):
					world_point += (_world[bones[j]] * local_points[j]) * weights[j]
				result[i] = world_point
			if not result[i].is_finite():
				return PackedVector2Array()
	_mesh_buffers[index] = result
	return result

## For debugging/socket verification, return deformed skeleton-space mesh points.
func mesh_points(attachment_id: String) -> PackedVector2Array:
	if asset == null or _world.size() != asset.bone_ids.size():
		return PackedVector2Array()
	var index := asset.attachment_ids.find(attachment_id)
	if index < 0 or asset.attachments[index].mesh.is_empty():
		return PackedVector2Array()
	var attachment := asset.attachments[index]
	var matrix: Transform2D = _world[asset.slots[attachment.slot].bone] * attachment.transform
	return _mesh_positions(index, matrix).duplicate()

## Four transformed quad corners or the mesh's deformed vertices, in skeleton space.
func attachment_points(attachment_id: String) -> PackedVector2Array:
	if asset == null or _world.size() != asset.bone_ids.size():
		return PackedVector2Array()
	var index := asset.attachment_ids.find(attachment_id)
	if index < 0:
		return PackedVector2Array()
	var attachment := asset.attachments[index]
	if not attachment.mesh.is_empty():
		return mesh_points(attachment_id)
	var matrix: Transform2D = _world[asset.slots[attachment.slot].bone] * attachment.transform
	var size: Vector2 = attachment.size
	return PackedVector2Array([matrix * Vector2.ZERO, matrix * Vector2(size.x, 0), matrix * size, matrix * Vector2(0, size.y)])

func _draw() -> void:
	if asset == null or _world.size() != asset.bone_ids.size():
		return
	var order := _effective_order()
	_prepare_clip_windows(order)
	for slot in order:
		var attachment_index := _slot_attachment[slot]
		if attachment_index < 0 or _visible_slots[slot] == 0 or _colors[slot].a <= 0.0:
			continue
		var attachment := asset.attachments[attachment_index]
		var texture: Texture2D = attachment.texture
		if texture == null:
			continue
		var matrix: Transform2D = _world[asset.slots[slot].bone] * attachment.transform
		if not matrix.is_finite():
			continue
		var tint := _colors[slot]
		var mesh: Dictionary = attachment.mesh
		var clip := -1 if asset.clipping.is_empty() else _clip_for_slot(slot)
		if clip >= 0:
			draw_set_transform_matrix(Transform2D.IDENTITY)
			var points: PackedVector2Array
			var uv: PackedVector2Array
			var indices: PackedInt32Array
			if mesh.is_empty():
				var size: Vector2 = attachment.size
				points = PackedVector2Array([matrix*Vector2.ZERO,matrix*Vector2(size.x,0),matrix*size,matrix*Vector2(0,size.y)])
				uv=PackedVector2Array([Vector2.ZERO,Vector2.RIGHT,Vector2.ONE,Vector2.DOWN])
				indices=PackedInt32Array([0,1,2,0,2,3])
			else:
				points=_mesh_positions(attachment_index,matrix)
				uv=mesh.uv
				indices=mesh.triangles
			_clip_mesh(points,uv,indices,_clip_world[clip])
			if not _clip_indices.is_empty():
				RenderingServer.canvas_item_add_triangle_array(get_canvas_item(),_clip_indices,_clip_points,PackedColorArray([tint]),_clip_uv,PackedInt32Array(),PackedFloat32Array(),texture.get_rid())
		elif mesh.is_empty():
			draw_set_transform_matrix(matrix)
			draw_texture_rect(texture, Rect2(Vector2.ZERO, attachment.size), false, tint)
		else:
			draw_set_transform_matrix(Transform2D.IDENTITY)
			var points := _mesh_positions(attachment_index, matrix)
			if points.is_empty():
				continue
			RenderingServer.canvas_item_add_triangle_array(get_canvas_item(), mesh.triangles, points, PackedColorArray([tint]), mesh.uv, PackedInt32Array(), PackedFloat32Array(), texture.get_rid())
	draw_set_transform_matrix(Transform2D.IDENTITY)

func _apply_live_constraints() -> void:
	skipped_live_constraints = 0
	for raw in asset.live_ik:
		var c: Dictionary = raw if _constraint_overrides.is_empty() else _constraint_overrides.get(raw.id,raw)
		if c.mix<=0.0:
			continue
		if _solve_live_ik(c):
			_forward_kinematics()
		else:
			skipped_live_constraints+=1
	for raw in asset.transform_constraints:
		var c: Dictionary = raw if _constraint_overrides.is_empty() else _constraint_overrides.get(raw.id,raw)
		if c.translate_mix==0.0 and c.rotate_mix==0.0 and c.scale_mix==0.0:
			continue
		if _solve_transform_constraint(c):
			_forward_kinematics()
		else:
			skipped_live_constraints += 1
	_path_control_cache.resize(asset.path_constraints.size())
	_path_length_cache.resize(asset.path_constraints.size())
	for index in asset.path_constraints.size():
		var raw := asset.path_constraints[index]
		var c: Dictionary = raw if _constraint_overrides.is_empty() else _constraint_overrides.get(raw.id,raw)
		if c.translate_mix==0.0 and c.rotate_mix==0.0:
			continue
		if _solve_path_constraint(c,index):
			_forward_kinematics()
		else:
			skipped_live_constraints += 1

func _constraint_parent(bone: int) -> Transform2D:
	var parent := asset.bone_parents[bone]
	return _world[parent] if parent >= 0 else Transform2D.IDENTITY

static func _safe_constraint_scale(v: float) -> float:
	return (-IK_EPS if v < 0.0 else IK_EPS) if absf(v) < IK_EPS else v

func _solve_transform_constraint(c: Dictionary) -> bool:
	if c.translate_mix == 0.0 and c.rotate_mix == 0.0 and c.scale_mix == 0.0:
		return true
	var parent := _constraint_parent(c.bone)
	if not parent.is_finite() or absf(parent.determinant()) < IK_EPS:
		return false
	var goal: Transform2D = parent.affine_inverse() * _world[c.target] * c.offset
	var sx := goal.x.length()
	if not goal.is_finite() or sx < IK_EPS:
		return false
	var sy := goal.determinant() / sx
	if absf(sy)<IK_EPS:
		return false
	var k: int = c.bone * 5
	var x := lerpf(_pose[k],goal.origin.x,c.translate_mix)
	var y := lerpf(_pose[k+1],goal.origin.y,c.translate_mix)
	var rotation := _angle_mix(_pose[k+2],goal.x.angle(),c.rotate_mix)
	var scale_x := _safe_constraint_scale(lerpf(_pose[k+3],sx,c.scale_mix))
	var scale_y := _safe_constraint_scale(lerpf(_pose[k+4],sy,c.scale_mix))
	for value in [x,y,rotation,scale_x,scale_y]:
		if not is_finite(value) or absf(value)>1e7:
			return false
	_pose[k]=x
	_pose[k+1]=y
	_pose[k+2]=rotation
	_pose[k+3]=scale_x
	_pose[k+4]=scale_y
	return true

const PATH_DIVISIONS := 32
func _path_cubic(segment: int, t: float) -> Vector2:
	var i := segment * 3
	var s := 1.0-t
	return _path_points[i]*(s*s*s) + _path_points[i+1]*(3.0*s*s*t) + _path_points[i+2]*(3.0*s*t*t) + _path_points[i+3]*(t*t*t)

func _path_tangent(segment: int, t: float) -> Vector2:
	var i := segment * 3
	var s := 1.0-t
	return (_path_points[i+1]-_path_points[i])*(3.0*s*s)+(_path_points[i+2]-_path_points[i+1])*(6.0*s*t)+(_path_points[i+3]-_path_points[i+2])*(3.0*t*t)

func _solve_path_constraint(c: Dictionary,index: int) -> bool:
	if c.translate_mix == 0.0 and c.rotate_mix == 0.0:
		return true
	_path_points.resize(c.points.size())
	# Compiled assets cached by an older v3 importer have only anchor_ids.
	# Preserve those projects without forcing reimport or accessing absent keys.
	var weighted: bool=c.has("weight_offsets") and not c.weight_bones.is_empty()
	for i in _path_points.size():
		if not weighted or c.weight_offsets[i]==c.weight_offsets[i+1]:
			_path_points[i] = _world[c.anchors[i]] * c.points[i]
		else:
			var value:=Vector2.ZERO
			for j in range(c.weight_offsets[i],c.weight_offsets[i+1]):
				value+=(_world[c.weight_bones[j]]*c.weight_points[j])*c.weight_values[j]
			_path_points[i]=value
		if not _path_points[i].is_finite():
			return false
	var length := 0.0
	if _path_control_cache[index]==_path_points and not _path_length_cache[index].is_empty():
		_path_lengths=_path_length_cache[index]
		length=_path_lengths[-1]
	else:
		var segments := (_path_points.size()-1)/3
		_path_lengths.resize(segments*PATH_DIVISIONS+1)
		_path_lengths[0]=0.0
		var previous := _path_points[0]
		for segment in segments:
			for j in range(1,PATH_DIVISIONS+1):
				var value := _path_cubic(segment,float(j)/PATH_DIVISIONS)
				length += value.distance_to(previous)
				if not is_finite(length):
					return false
				_path_lengths[segment*PATH_DIVISIONS+j]=length
				previous=value
		_path_control_cache[index]=_path_points.duplicate()
		_path_length_cache[index]=_path_lengths.duplicate()
		length=_path_lengths[-1]
	if length<=IK_EPS:
		return false
	var driver: float = _pose[c.driver*5] if c.driver>=0 else 0.0
	_path_updates.resize(c.followers.size())
	for i in c.followers.size():
		var bone: int = c.followers[i]
		var fraction: float = c.position+driver+c.offsets[i].x
		fraction = fposmod(fraction,1.0) if c.closed else clampf(fraction,0.0,1.0)
		var distance := fraction*length
		var lo := 1
		var hi := _path_lengths.size()-1
		while lo < hi:
			var mid := (lo+hi)>>1
			if _path_lengths[mid]<distance:
				lo=mid+1
			else:
				hi=mid
		var segment := (lo-1)/PATH_DIVISIONS
		var a := _path_lengths[lo-1]
		var b := _path_lengths[lo]
		var u := (distance-a)/(b-a) if b-a>IK_EPS else 0.0
		var t := (float((lo-1)%PATH_DIVISIONS)+u)/PATH_DIVISIONS
		var pos := _path_cubic(segment,t)
		var direction := _path_tangent(segment,t)
		if direction.length_squared()<IK_EPS*IK_EPS:
			direction = _path_cubic(segment,minf(t+0.001,1.0))-_path_cubic(segment,maxf(t-0.001,0.0))
		var parent := _constraint_parent(bone)
		if not parent.is_finite() or absf(parent.determinant()) < IK_EPS:
			return false
		var inv := parent.affine_inverse()
		pos = inv * pos
		direction = inv.basis_xform(direction)
		var k := bone*5
		var x := lerpf(_pose[k],pos.x,c.translate_mix)
		var y := lerpf(_pose[k+1],pos.y,c.translate_mix)
		var rotation := _pose[k+2]
		if direction.length_squared()>IK_EPS*IK_EPS:
			rotation = _angle_mix(rotation,direction.angle()+c.offsets[i].y,c.rotate_mix)
		if not is_finite(x) or not is_finite(y) or not is_finite(rotation) or maxf(absf(x),maxf(absf(y),absf(rotation)))>1e7:
			return false
		_path_updates[i]=Vector3(x,y,rotation)
	for i in c.followers.size():
		var k: int = c.followers[i]*5
		var v := _path_updates[i]
		_pose[k]=v.x
		_pose[k+1]=v.y
		_pose[k+2]=v.z
	return true

func _prepare_clip_windows(order: PackedInt32Array) -> void:
	if asset.clipping.is_empty():
		return
	_clip_ranks.resize(asset.slots.size())
	for rank in order.size():
		_clip_ranks[order[rank]]=rank
	_clip_world.resize(asset.clipping.size())
	for i in asset.clipping.size():
		var c := asset.clipping[i]
		var matrix := _world[c.bone]
		var triangles := PackedVector2Array()
		if matrix.is_finite() and absf(matrix.determinant())>=1e-8:
			for k in range(0,c.triangles.size(),3):
				var a: Vector2 = matrix*c.points[c.triangles[k]]
				var b: Vector2 = matrix*c.points[c.triangles[k+1]]
				var d: Vector2 = matrix*c.points[c.triangles[k+2]]
				var area := (b-a).cross(d-a)
				if not is_finite(area) or absf(area)<1e-8:
					continue
				triangles.append(a)
				triangles.append(b if area>0 else d)
				triangles.append(d if area>0 else b)
		_clip_world[i]=triangles

func _clip_for_slot(slot: int) -> int:
	for i in range(asset.clipping.size()-1,-1,-1):
		var c := asset.clipping[i]
		var rank := _clip_ranks[slot]
		if _clip_ranks[c.start]<=rank and rank<=_clip_ranks[c.end]:
			return i
	return -1

func _clip_mesh(points: PackedVector2Array,uv: PackedVector2Array,indices: PackedInt32Array,mask: PackedVector2Array) -> void:
	_clip_points.clear()
	_clip_uv.clear()
	_clip_indices.clear()
	for k in range(0,indices.size(),3):
		var p0 := points[indices[k]]
		var p1 := points[indices[k+1]]
		var p2 := points[indices[k+2]]
		var lo := p0.min(p1).min(p2)
		var hi := p0.max(p1).max(p2)
		if not lo.is_finite() or not hi.is_finite():
			continue
		for j in range(0,mask.size(),3):
			var ma := mask[j]
			var mb := mask[j+1]
			var mc := mask[j+2]
			var mlo := ma.min(mb).min(mc)
			var mhi := ma.max(mb).max(mc)
			if hi.x<mlo.x or hi.y<mlo.y or mhi.x<lo.x or mhi.y<lo.y:
				continue
			_clip_poly.resize(3)
			_clip_poly_uv.resize(3)
			_clip_poly[0]=p0
			_clip_poly[1]=p1
			_clip_poly[2]=p2
			_clip_poly_uv[0]=uv[indices[k]]
			_clip_poly_uv[1]=uv[indices[k+1]]
			_clip_poly_uv[2]=uv[indices[k+2]]
			for e in 3:
				if _clip_poly.is_empty():
					break
				var origin := mask[j+e]
				var edge := mask[j+(e+1)%3]-origin
				_clip_next.clear()
				_clip_next_uv.clear()
				var prev := _clip_poly[-1]
				var prev_uv := _clip_poly_uv[-1]
				var d0 := edge.cross(prev-origin)
				for l in _clip_poly.size():
					var cur := _clip_poly[l]
					var cur_uv := _clip_poly_uv[l]
					var d1 := edge.cross(cur-origin)
					if (d0>=0.0)!=(d1>=0.0):
						var t := clampf(d0/(d0-d1),0.0,1.0)
						_clip_next.append(prev.lerp(cur,t))
						_clip_next_uv.append(prev_uv.lerp(cur_uv,t))
					if d1>=0.0:
						_clip_next.append(cur)
						_clip_next_uv.append(cur_uv)
					prev=cur
					prev_uv=cur_uv
					d0=d1
				var swap := _clip_poly
				_clip_poly=_clip_next
				_clip_next=swap
				swap=_clip_poly_uv
				_clip_poly_uv=_clip_next_uv
				_clip_next_uv=swap
			if _clip_poly.size()<3:
				continue
			var base := _clip_points.size()
			if base+_clip_poly.size()>1200000:
				_clip_points.clear()
				_clip_uv.clear()
				_clip_indices.clear()
				return
			_clip_points.append_array(_clip_poly)
			_clip_uv.append_array(_clip_poly_uv)
			for l in range(1,_clip_poly.size()-1):
				if absf((_clip_poly[l]-_clip_poly[0]).cross(_clip_poly[l+1]-_clip_poly[0]))>1e-8:
					_clip_indices.append(base)
					_clip_indices.append(base+l)
					_clip_indices.append(base+l+1)

## Persistent per-instance authored local value. Applies before live constraints,
## so moving an independent target or path anchor updates the solved skeleton.
func set_bone_component(id: String, property: String, value: float) -> bool:
	if asset==null or not is_finite(value) or absf(value)>1e7:
		return false
	var bone := asset.bone_ids.find(id)
	var component := ["x","y","rotation","scale_x","scale_y"].find(property)
	if bone<0 or component<0:
		return false
	_bone_overrides[bone*5+component]=value
	_evaluate()
	return true

## Set local x/y in one update (useful for pointer-controlled IK targets).
func set_bone_position(id: String, value: Vector2) -> bool:
	if asset==null or not value.is_finite() or maxf(absf(value.x),absf(value.y))>1e7:
		return false
	var bone := asset.bone_ids.find(id)
	if bone<0:
		return false
	_bone_overrides[bone*5]=value.x
	_bone_overrides[bone*5+1]=value.y
	_evaluate()
	return true

func clear_bone_override(id: String) -> bool:
	if asset==null:
		return false
	var bone := asset.bone_ids.find(id)
	if bone<0:
		return false
	for component in 5:
		_bone_overrides.erase(bone*5+component)
	_evaluate()
	return true

func _apply_bone_overrides() -> void:
	for component in _bone_overrides:
		_pose[component]=_bone_overrides[component]

func _solve_live_ik(c: Dictionary) -> bool:
	var u: int = c.upper*5
	var parent := _constraint_parent(c.upper)
	if not parent.is_finite() or absf(parent.determinant())<IK_EPS:
		return false
	var delta: Vector2 = parent.affine_inverse()*_world[c.target].origin-Vector2(_pose[u],_pose[u+1])
	var len1: float = asset.bone_lengths[c.upper]*_pose[u+3]
	var distance := delta.length()
	if not delta.is_finite() or not is_finite(distance) or not is_finite(len1) or len1<=IK_EPS:
		return false
	if c.lower<0:
		var angle := _pose[u+2]
		if distance>IK_EPS:
			angle=_angle_mix(angle,delta.angle(),c.mix)
		var sx:=_pose[u+3]
		if c.stretch:
			sx*=1.0+(clampf(distance/len1,1.0,c.max_stretch)-1.0)*c.mix
		if not is_finite(sx) or absf(sx)>1e7 or not is_finite(angle) or absf(angle)>1e7:
			return false
		_pose[u+2]=angle
		_pose[u+3]=sx
		return true
	var l: int = c.lower*5
	if _pose[u+3]<=IK_EPS or not _near(_pose[u+3],_pose[u+4]) or _pose[l+3]<=IK_EPS or not _near(_pose[l],asset.bone_lengths[c.upper]) or not _near(_pose[l+1],0.0):
		return false
	var len2: float=asset.bone_lengths[c.lower]*_pose[u+3]*_pose[l+3]
	if len2<=IK_EPS or not is_finite(len2):
		return false
	var factor:=1.0
	if c.stretch:
		factor+= (clampf(distance/(len1+len2),1.0,c.max_stretch)-1.0)*c.mix
	var a:=len1*factor
	var b:=len2*factor
	var near:=absf(a-b)+IK_EPS
	var far:=maxf(a+b-IK_EPS,near)
	var d:=clampf(distance,near,far)
	var elbow:=acos(clampf((d*d-a*a-b*b)/(2.0*a*b),-1.0,1.0))*float(c.bend)
	var goal:=delta.angle()-atan2(b*sin(elbow),a+b*cos(elbow))
	var up_angle:=_angle_mix(_pose[u+2],goal,c.mix)
	var low_angle:=_angle_mix(_pose[l+2],elbow,c.mix)
	var sx:=_pose[u+3]*factor
	var sy:=_pose[u+4]*factor
	if not is_finite(up_angle) or not is_finite(low_angle) or not is_finite(sx) or not is_finite(sy) or maxf(maxf(absf(up_angle),absf(low_angle)),maxf(absf(sx),absf(sy)))>1e7:
		return false
	_pose[u+2]=up_angle
	_pose[l+2]=low_angle
	_pose[u+3]=sx
	_pose[u+4]=sy
	return true


## Play a saved mix. The source clocks are synchronized by normalized phase;
## set_mix_direction and set_mix_layer_weight are instance-local game controls.
func play_mix(id_or_name: String, loop_override: Variant = null, blend_seconds: float = 0.0) -> bool:
	if asset == null or (loop_override != null and not loop_override is bool) or not is_finite(blend_seconds):
		return false
	if _pose.size() != asset.rest.size():
		_rebuild()
	var index := asset.mix_index(id_or_name)
	if index < 0:
		return false
	_begin_transition(blend_seconds)
	_animation = -1
	_mix = index
	_time = 0.0
	_loop = bool(asset.mixes[index].loop) if loop_override == null else bool(loop_override)
	_mixer.prepare(asset, asset.mixes[index])
	_playing = true
	_evaluate()
	_refresh_processing()
	animation_started.emit(asset.mix_ids[index])
	return true

func _advance_mix(step: float) -> void:
	var d := duration_seconds()
	var id := asset.mix_ids[_mix]
	var m: Dictionary = asset.mixes[_mix]
	var previous := _time
	var loops := 0
	var finished := false
	if _loop:
		loops = int(floor((_time + step)/d))
		_time = fposmod(_time + step, d)
	else:
		_time = minf(_time + step, d)
		if _time >= d:
			finished = true
			_playing = false
			_refresh_processing()
	var pending: Array[Dictionary] = []
	var skipped := 0
	if loops == 0:
		var result := _mixer.events_between(asset,m,previous,_time,false,MAX_EVENTS_PER_ADVANCE)
		pending.assign(result.pending)
		skipped += result.skipped
	else:
		var first := _mixer.events_between(asset,m,previous,d,false,MAX_EVENTS_PER_ADVANCE)
		pending.assign(first.pending)
		skipped += first.skipped
		if loops > 1:
			var full := _mixer.events_between(asset,m,0.0,d,true,MAX_EVENTS_PER_ADVANCE)
			var remaining := loops-1
			var count: int = full.pending.size()+full.skipped
			while remaining > 0 and pending.size() < MAX_EVENTS_PER_ADVANCE and count > 0:
				var take := mini(MAX_EVENTS_PER_ADVANCE-pending.size(),full.pending.size())
				for i in take:
					pending.append(full.pending[i])
				skipped += count-take
				remaining -= 1
				if take == 0:
					break
			skipped += remaining*count
		var last := _mixer.events_between(asset,m,0.0,_time,true,MAX_EVENTS_PER_ADVANCE-pending.size())
		pending.append_array(last.pending)
		skipped += last.skipped
	if _blend_duration > 0.0:
		_blend_elapsed = minf(_blend_elapsed + step, _blend_duration)
	_evaluate()
	_emit_mix_events(id,pending,skipped)
	if loops > 0:
		animation_looped.emit(id, loops)
	if finished:
		animation_finished.emit(id)

func _emit_mix_events(id: String, pending: Array[Dictionary], skipped: int) -> void:
	for event in pending:
		mix_event.emit(id,event.layer,event.animation,event.name,event.value,event.event_time)
	if skipped > 0:
		events_skipped.emit(id,skipped)

func set_mix_direction(layer: int, direction: Vector2) -> bool:
	if _mix < 0 or layer < 0 or layer >= _mixer.directions.size() or not direction.is_finite() or asset.mixes[_mix].layers[layer].points.is_empty():
		return false
	_mixer.set_direction(layer,asset.mixes[_mix].layers[layer],direction.clamp(Vector2(-1,-1),Vector2(1,1)))
	_evaluate()
	return true

func set_mix_layer_weight(layer: int, weight: float) -> bool:
	if _mix < 0 or layer < 0 or layer >= _mixer.layer_weights.size() or not is_finite(weight):
		return false
	_mixer.layer_weights[layer] = clampf(weight, 0.0, 1.0)
	_evaluate()
	return true

func select_skin_set(id_or_name: String) -> bool:
	if asset == null or _slot_attachment.size() != asset.slots.size():
		return false
	var index := asset.skin_set_index(id_or_name)
	if index < 0:
		return false
	_skin_set = index
	_skin_component_slots.clear()
	_refresh_attachments()
	queue_redraw()
	return true


func _transition_fraction() -> float:
	return clampf(_blend_elapsed / _blend_duration, 0.0, 1.0) if _blend_duration > 0.0 else 1.0

func _effective_order() -> PackedInt32Array:
	return _transition_order if _transition_fraction() < 0.5 and not _transition_order.is_empty() else _slot_order

func _clear_transition_visuals() -> void:
	_transition_visibility.clear()
	_transition_colors.clear()
	_transition_attachments.clear()
	_transition_order.clear()
	_transition_deforms.clear()

func _has_target_deform(index: int) -> bool:
	if _mix >= 0:
		return not _mixer.deforms[index].is_empty()
	return asset.schema_version >= 2 and not _deform_tracks[index].is_empty()

func _has_pose_deform(index: int) -> bool:
	return _has_target_deform(index) or (_transition_fraction() < 1.0 and index < _transition_deforms.size() and not _transition_deforms[index].is_empty())

func _target_deform(index: int, vertex: int, count: int) -> Vector2:
	if _mix >= 0:
		return _mixer.deforms[index][vertex] if not _mixer.deforms[index].is_empty() else Vector2.ZERO
	if asset.schema_version >= 2 and not _deform_tracks[index].is_empty():
		var deform: Dictionary = _deform_tracks[index]
		var left := _deform_indices[index] * count
		var right := mini(_deform_indices[index] + 1, deform.times.size() - 1) * count
		return deform.values[left + vertex].lerp(deform.values[right + vertex], _deform_amounts[index])
	return Vector2.ZERO

func _pose_deform(index: int, vertex: int, count: int) -> Vector2:
	var target := _target_deform(index,vertex,count)
	var fraction := _transition_fraction()
	if fraction < 1.0:
		var old := Vector2.ZERO
		if index < _transition_deforms.size() and not _transition_deforms[index].is_empty():
			old = _transition_deforms[index][vertex]
		return old.lerp(target,fraction)
	return target

## Capture the already displayed pose before changing state. Interrupting a
## transition starts from its actual interpolated result, not the old clip endpoint.
func _begin_transition(seconds: float) -> void:
	var duration := clampf(seconds, 0.0, 60.0)
	if duration <= 0.0:
		_blend_duration = 0.0
		_blend_elapsed = 0.0
		_blend_from.clear()
		_clear_transition_visuals()
		return
	var previous_deforms: Array[PackedVector2Array] = []
	if asset.schema_version >= 2:
		previous_deforms.resize(asset.attachments.size())
		for i in asset.attachments.size():
			if asset.attachments[i].mesh.is_empty() or not _has_pose_deform(i):
				continue
			var count: int = asset.attachments[i].mesh.points.size()
			previous_deforms[i].resize(count)
			for j in count:
				previous_deforms[i][j] = _pose_deform(i,j,count)
	_transition_visibility = _visible_slots.duplicate()
	_transition_colors = _colors.duplicate()
	_transition_attachments = _slot_attachment.duplicate()
	_transition_order = _effective_order().duplicate()
	_transition_deforms = previous_deforms
	_blend_duration = duration
	_blend_elapsed = 0.0
	_blend_from = _before_ik.duplicate()

func _apply_transition_visuals() -> void:
	var fraction := _transition_fraction()
	var had := not _transition_colors.is_empty()
	if not had:
		return
	for i in asset.slots.size():
		if _visibility_override[i] < 0:
			_visible_slots[i] = _transition_visibility[i] if fraction < 0.5 else _authored_visibility[i]
		if _color_override_set[i] == 0:
			_colors[i] = _transition_colors[i].lerp(_authored_colors[i],fraction)
	_refresh_attachments()
	if fraction >= 1.0:
		_clear_transition_visuals()

## Per-instance live constraint controls. Setters validate before changing
## anything; they do not mutate shared PlyAsset data or start processing.
static func _valid_mix(v: float) -> bool:
	return is_finite(v) and v>=0.0 and v<=1.0

func _constraint_copy(items: Array[Dictionary],id: String) -> Dictionary:
	for c in items:
		if c.id==id:
			return _constraint_overrides.get(id,c).duplicate()
	return {}

func _set_constraint(id: String,c: Dictionary) -> bool:
	if c.is_empty():
		return false
	_constraint_overrides[id]=c
	_evaluate()
	return true

## Set translation, rotation and scale influence of a transform link.
func set_transform_constraint_mix(id: String,translation: float,rotation: float,scale: float) -> bool:
	if asset==null or not _valid_mix(translation) or not _valid_mix(rotation) or not _valid_mix(scale):
		return false
	var c := _constraint_copy(asset.transform_constraints,id)
	if c.is_empty():return false
	c.translate_mix=translation
	c.rotate_mix=rotation
	c.scale_mix=scale
	return _set_constraint(id,c)

## Replace authored offset TRS, expressed in the target bone's local space.
func set_transform_constraint_offset(id: String,position: Vector2,rotation: float,scale: Vector2 = Vector2.ONE) -> bool:
	if asset==null or not position.is_finite() or not scale.is_finite() or not is_finite(rotation) or maxf(absf(position.x),absf(position.y))>1e7 or absf(rotation)>1e7 or minf(absf(scale.x),absf(scale.y))<IK_EPS or maxf(absf(scale.x),absf(scale.y))>1e7:
		return false
	var c := _constraint_copy(asset.transform_constraints,id)
	if c.is_empty():return false
	c.offset=Transform2D(rotation,scale,0.0,position)
	return _set_constraint(id,c)

## Normalized path position; closed wraps, open clamps, driver X still adds.
func set_path_constraint_position(id: String,position: float) -> bool:
	if asset==null or not is_finite(position) or absf(position)>1e7:
		return false
	var c := _constraint_copy(asset.path_constraints,id)
	if c.is_empty():return false
	c.position=position
	return _set_constraint(id,c)

func set_path_constraint_mix(id: String,translation: float,rotation: float) -> bool:
	if asset==null or not _valid_mix(translation) or not _valid_mix(rotation):
		return false
	var c := _constraint_copy(asset.path_constraints,id)
	if c.is_empty():return false
	c.translate_mix=translation
	c.rotate_mix=rotation
	return _set_constraint(id,c)

## Supports legacy 2-bone, flexible one/two-bone, and v4 imported IK.
func set_ik_constraint_mix(id: String,mix: float,bend: int = 1) -> bool:
	if asset==null or not _valid_mix(mix) or bend not in [-1,1]:
		return false
	var c := _constraint_copy(asset.constraints,id)
	if c.is_empty():c=_constraint_copy(asset.live_ik,id)
	if c.is_empty():c=_constraint_copy(asset.imported_ik,id)
	if c.is_empty():return false
	c.mix=mix
	c.bend=bend
	return _set_constraint(id,c)

## Stretch applies only to flexible IK. Legacy v1/v2 chain stays unchanged.
func set_live_ik_stretch(id: String,stretch: bool,max_stretch: float = 1.5) -> bool:
	if asset==null or not is_finite(max_stretch) or max_stretch<1.0 or max_stretch>4.0:
		return false
	var c := _constraint_copy(asset.live_ik,id)
	if c.is_empty():return false
	c.stretch=stretch
	c.max_stretch=max_stretch
	return _set_constraint(id,c)

func clear_constraint_override(id: String) -> bool:
	if not _constraint_overrides.has(id):
		return false
	_constraint_overrides.erase(id)
	_evaluate()
	return true

## Compose arbitrary ordered skin IDs on this instance, without preauthoring
## every combination. Default single skin is the base; later components win.
## Empty restores the project's default skin or skin set. Validate all input
## before replacing the cached mapping; animated/manual slot overrides retain
## their normal priority. No work is done until a caller explicitly changes it.
func set_skin_components(ids: PackedStringArray) -> bool:
	if asset == null or _slot_attachment.size() != asset.slots.size() or ids.size()>16:
		return false
	var components:=PackedInt32Array()
	var seen:Dictionary={}
	for id in ids:
		var index:=asset.skin_ids.find(id)
		if index<0 or seen.has(index):
			return false
		seen[index]=true
		components.append(index)
	if components.is_empty():
		_skin_component_slots.clear()
		_skin = asset.default_skin
		_skin_set = asset.default_skin_set
	else:
		var mapping:=PackedInt32Array()
		mapping.resize(asset.slots.size())
		mapping.fill(-1)
		if asset.default_skin>=0:
			var base:PackedInt32Array=asset.skins[asset.default_skin].slots
			for i in mapping.size():
				mapping[i]=base[i]
		for index in components:
			var replacements:PackedInt32Array=asset.skins[index].slots
			for i in mapping.size():
				if replacements[i]>=0:
					mapping[i]=replacements[i]
		_skin_component_slots=mapping
		_skin = -1
		_skin_set = -1
	_refresh_attachments()
	queue_redraw()
	return true
