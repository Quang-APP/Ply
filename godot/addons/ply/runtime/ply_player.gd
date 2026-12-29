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

var _animation := -1
var _time := 0.0
var _loop := false
var _playing := false
var _skin := -1
var _pose := PackedFloat32Array()
var _before_ik := PackedFloat32Array()
var _world: Array[Transform2D] = []
var _slot_attachment := PackedInt32Array()
var _overrides := PackedInt32Array()
var _visible_slots := PackedByteArray()
var _colors := PackedColorArray()
var _mesh_buffers: Array[PackedVector2Array] = []
var _blend_from := PackedFloat32Array()
var _blend_duration := 0.0
var _blend_elapsed := 0.0

func _ready() -> void:
	_rebuild()
	if not Engine.is_editor_hint() and not autoplay.is_empty():
		play(autoplay)

func _rebuild() -> void:
	_playing = false
	_animation = -1
	_time = 0.0
	_blend_from.clear()
	_blend_duration = 0.0
	_blend_elapsed = 0.0
	_pose.clear()
	_before_ik.clear()
	_world.clear()
	_slot_attachment.clear()
	_overrides.clear()
	_visible_slots.clear()
	_colors.clear()
	_mesh_buffers.clear()
	if asset != null:
		var count := asset.bone_ids.size()
		_pose.resize(count * 5)
		_before_ik.resize(count * 5)
		_world.resize(count)
		for i in count:
			_world[i] = Transform2D.IDENTITY
		var slots := asset.slots.size()
		_slot_attachment.resize(slots)
		_overrides.resize(slots)
		_overrides.fill(-2) # -2 inherits; -1 explicitly hides an attachment.
		_visible_slots.resize(slots)
		_colors.resize(slots)
		for i in slots:
			_visible_slots[i] = 1 if asset.slots[i].visible else 0
			_colors[i] = asset.slots[i].color
		_mesh_buffers.resize(asset.attachments.size())
		for i in asset.attachments.size():
			var mesh: Dictionary = asset.attachments[i].mesh
			if not mesh.is_empty():
				var buffer := PackedVector2Array()
				buffer.resize(mesh.points.size())
				_mesh_buffers[i] = buffer
		_skin = asset.default_skin
		_refresh_attachments()
		_evaluate()
	else:
		_skin = -1
		queue_redraw()
	_refresh_processing()

func _refresh_processing() -> void:
	var active := _playing and speed_scale > 0.0 and not Engine.is_editor_hint()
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
	_blend_duration = clampf(blend_seconds, 0.0, 60.0)
	_blend_elapsed = 0.0
	_blend_from = _before_ik.duplicate() if _blend_duration > 0.0 else PackedFloat32Array()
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
	if asset == null or _animation < 0:
		return
	if not _loop and _time >= float(asset.animations[_animation].duration):
		return
	_playing = true
	_refresh_processing()

func stop(reset_pose: bool = true) -> void:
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
	return asset.animation_ids[_animation] if asset != null and _animation >= 0 else ""

func position_seconds() -> float:
	return _time

func duration_seconds() -> float:
	return float(asset.animations[_animation].duration) if asset != null and _animation >= 0 else 0.0

## Seek samples the exact endpoint even when the clip loops. Forward seek can emit crossed events.
## Backward seek is a scrub, not retroactive event playback.
func seek(seconds: float, emit_events: bool = false) -> bool:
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
	if not _playing or asset == null or _animation < 0 or not is_finite(delta) or delta <= 0.0 or delta > 86400.0 or speed_scale <= 0.0:
		return
	var step := delta * speed_scale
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
		u = _bezier(u, c[offset], c[offset + 1], c[offset + 2], c[offset + 3])
	# Rotation keys are scalar and can express full turns; don't lerp_angle authored keys.
	return lerpf(values[lo], values[hi], u)

func _evaluate() -> void:
	if asset == null:
		return
	for i in _pose.size():
		_pose[i] = asset.rest[i]
	if _animation >= 0:
		for track in asset.animations[_animation].tracks:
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
	for i in _pose.size():
		if i % 5 >= 3 and absf(_pose[i]) < IK_EPS:
			_pose[i] = -IK_EPS if _pose[i] < 0.0 else IK_EPS
		_before_ik[i] = _pose[i]
	_forward_kinematics()
	for c in asset.constraints:
		if _solve_ik(c):
			_forward_kinematics()
	queue_redraw()

func _forward_kinematics() -> void:
	for bone in asset.bone_order:
		var local := PlyCompiler.transform(_pose, bone * 5)
		var parent: int = asset.bone_parents[bone]
		_world[bone] = _world[parent] * local if parent >= 0 else local

static func _near(a: float, b: float) -> bool:
	return absf(a - b) <= maxf(IK_EPS, IK_EPS * maxf(absf(a), absf(b)))

static func _angle_mix(a: float, b: float, amount: float) -> float:
	return a + (fposmod(b - a + PI, TAU) - PI) * amount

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
	if asset == null:
		return false
	var index := -1 if id_or_name.is_empty() else asset.skin_index(id_or_name)
	if index < 0 and not id_or_name.is_empty():
		return false
	_skin = index
	_refresh_attachments()
	queue_redraw()
	return true

func _refresh_attachments() -> void:
	if asset == null:
		return
	for i in asset.slots.size():
		var attachment: int = asset.slots[i].attachment
		if _skin >= 0:
			var replacement: int = asset.skins[_skin].slots[i]
			if replacement >= 0:
				attachment = replacement
		if _overrides[i] != -2:
			attachment = _overrides[i]
		_slot_attachment[i] = attachment

## Override only this instance's slot. An empty ID hides it; clear_attachment_override restores the skin.
func set_attachment(slot_id: String, attachment_id: String) -> bool:
	if asset == null:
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
	if asset == null:
		return false
	var slot := asset.slot_ids.find(slot_id)
	if slot < 0:
		return false
	_overrides[slot] = -2
	_refresh_attachments()
	queue_redraw()
	return true

func set_slot_visible(slot_id: String, value: bool) -> bool:
	if asset == null:
		return false
	var slot := asset.slot_ids.find(slot_id)
	if slot < 0:
		return false
	_visible_slots[slot] = 1 if value else 0
	queue_redraw()
	return true

func set_slot_color(slot_id: String, color: Color) -> bool:
	if asset == null:
		return false
	var slot := asset.slot_ids.find(slot_id)
	if slot < 0 or not is_finite(color.r) or not is_finite(color.g) or not is_finite(color.b) or not is_finite(color.a):
		return false
	_colors[slot] = color.clamp()
	queue_redraw()
	return true

func slot_attachment(slot_id: String) -> String:
	if asset == null:
		return ""
	var slot := asset.slot_ids.find(slot_id)
	if slot < 0:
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
	if asset == null:
		return PackedVector2Array()
	var index := asset.attachment_ids.find(attachment_id)
	if index < 0 or asset.attachments[index].mesh.is_empty():
		return PackedVector2Array()
	var attachment := asset.attachments[index]
	var matrix: Transform2D = _world[asset.slots[attachment.slot].bone] * attachment.transform
	return _mesh_positions(index, matrix).duplicate()

## Four transformed quad corners or the mesh's deformed vertices, in skeleton space.
func attachment_points(attachment_id: String) -> PackedVector2Array:
	if asset == null:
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
	for slot in asset.slots.size():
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
		if mesh.is_empty():
			draw_set_transform_matrix(matrix)
			draw_texture_rect(texture, Rect2(Vector2.ZERO, attachment.size), false, tint)
		else:
			draw_set_transform_matrix(Transform2D.IDENTITY)
			var points := _mesh_positions(attachment_index, matrix)
			if points.is_empty():
				continue
			RenderingServer.canvas_item_add_triangle_array(get_canvas_item(), mesh.triangles, points, PackedColorArray([tint]), mesh.uv, PackedInt32Array(), PackedFloat32Array(), texture.get_rid())
	draw_set_transform_matrix(Transform2D.IDENTITY)
