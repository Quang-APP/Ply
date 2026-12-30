@tool
class_name PlyMixing
extends RefCounted
## Optional v3 animation composition. Cached compiled indices and per-player buffers.
const MAX_LAYERS := 16
const MAX_POINTS := 8
const EPS := 0.000001
var _sum := PackedFloat32Array()
var _weight := PackedFloat32Array()
var _color_sum := PackedColorArray()
var _color_weight := PackedFloat32Array()
var _visibility := PackedInt32Array()
var _visibility_weight := PackedFloat32Array()
var _attachment := PackedInt32Array()
var _attachment_weight := PackedFloat32Array()
var _deform_sum: Array[PackedVector2Array] = []
var _deform_weight := PackedFloat32Array()
var _touched := PackedInt32Array()
var deforms: Array[PackedVector2Array] = []
var _active := PackedInt32Array()
var directions := PackedVector2Array()
var layer_weights := PackedFloat32Array()
var _direction_weights: Array[PackedFloat32Array] = []

static func compile(compiler: PlyCompiler, data: Dictionary) -> void:
	var a: PlyAsset = compiler._asset
	var mixes: Array = compiler._array(data.get("mixes", []), "mixes", 256)
	var sets: Array = compiler._array(data.get("skin_sets", []), "skin_sets", 4096)
	if a.schema_version < 3:
		if not mixes.is_empty() or not sets.is_empty() or data.get("default_skin_set") != null:
			compiler._fail("Composition requires runtime v3.")
		return
	var set_map := {}
	for raw in sets:
		var s := compiler._object(raw, "skin set")
		var id := compiler._id(s.get("id"), "skin set id", set_map, a.skin_sets.size())
		if compiler._skin_map.has(id):
			compiler._fail("Skin and skin set IDs must differ.")
		var chosen := compiler._array(s.get("skins"), "skin components", MAX_LAYERS)
		var seen := {}
		var slots := PackedInt32Array()
		slots.resize(a.slots.size())
		slots.fill(-1)
		if a.default_skin >= 0:
			slots = a.skins[a.default_skin].slots.duplicate()
		for raw_id in chosen:
			var index := compiler._ref(raw_id, "skin component", compiler._skin_map)
			if index < 0 or index >= a.skins.size():
				continue
			if seen.has(index):
				compiler._fail("Duplicate skin component.")
			seen[index] = true
			var replacements: PackedInt32Array = a.skins[index].slots
			for i in replacements.size():
				if replacements[i] >= 0:
					slots[i] = replacements[i]
		a.skin_set_ids.append(id)
		a.skin_sets.append({"name": compiler._text(s.get("name", id), "skin set name", 4096, true), "slots": slots})
	a.default_skin_set = compiler._ref(data.get("default_skin_set"), "default skin set", set_map, true)
	var mix_map := {}
	for raw in mixes:
		var m := compiler._object(raw, "mix")
		var id := compiler._id(m.get("id"), "mix id", mix_map, a.mixes.size())
		if compiler._animation_map.has(id):
			compiler._fail("Animation and mix IDs must differ.")
		var duration := compiler._num(m.get("duration"), "mix duration", 0.01, 3600.0)
		var layers: Array = compiler._array(m.get("layers"), "mix layers", MAX_LAYERS)
		if layers.is_empty():
			compiler._fail("Mix needs a layer.")
		var compiled_layers: Array[Dictionary] = []
		for raw_layer in layers:
			var l := compiler._object(raw_layer, "mix layer")
			var source := compiler._object(l.get("source"), "mix source")
			var kind: Variant = source.get("type")
			var clips := PackedInt32Array()
			var points := PackedVector2Array()
			var direction := Vector2.ZERO
			if kind == "clip":
				clips.append(compiler._ref(source.get("animation"), "layer animation", compiler._animation_map))
			elif kind == "directional":
				var input := compiler._array(source.get("points"), "directional points", MAX_POINTS)
				if input.size() < 2:
					compiler._fail("Directional blend needs at least two points.")
				for raw_point in input:
					var point := compiler._object(raw_point, "directional point")
					var pos := Vector2(compiler._num(point.get("x"), "point x", -1.0, 1.0), compiler._num(point.get("y"), "point y", -1.0, 1.0))
					for old in points:
						if old.distance_squared_to(pos) <= EPS * EPS:
							compiler._fail("Duplicate directional point.")
					points.append(pos)
					clips.append(compiler._ref(point.get("animation"), "point animation", compiler._animation_map))
				direction = Vector2(compiler._num(source.get("x", 0.0), "direction x", -1.0, 1.0), compiler._num(source.get("y", 0.0), "direction y", -1.0, 1.0))
			else:
				compiler._fail("Unknown mix source.")
			var weight := compiler._num(l.get("weight", 1.0), "layer weight", 0.0, 1.0)
			var mode: Variant = l.get("mode", "override")
			if mode != "override" and mode != "additive":
				compiler._fail("Unknown mix mode.")
			var start := compiler._num(l.get("start", 0.0), "layer start", 0.0, duration)
			var end := duration if l.get("end") == null else compiler._num(l.get("end"), "layer end", start, duration)
			if end <= start:
				compiler._fail("Layer end must follow start.")
			var fade_in := compiler._num(l.get("fade_in", 0.0), "fade in", 0.0, maxf(0.0, end - start))
			var fade_out := compiler._num(l.get("fade_out", 0.0), "fade out", 0.0, maxf(0.0, end - start))
			var rate := compiler._num(l.get("rate", 1.0), "layer rate", 0.0, 8.0)
			var phase := compiler._num(l.get("phase", 0.0), "layer phase", -8.0, 8.0)
			var all := l.get("mask") == null
			var mask := PackedByteArray()
			mask.resize(a.bone_ids.size())
			mask.fill(1 if all else 0)
			if not all:
				var roots := compiler._array(l.get("mask"), "layer mask", 4096)
				for root in roots:
					var index := compiler._ref(root, "mask bone", compiler._bone_map)
					if index >= 0 and index < mask.size():
						if mask[index] != 0:
							compiler._fail("Duplicate mask root.")
						mask[index] = 1
				for i in a.bone_order:
					var parent := a.bone_parents[i]
					if parent >= 0 and mask[parent] != 0:
						mask[i] = 1
			var slot_mask := PackedByteArray()
			for slot in a.slots:
				slot_mask.append(mask[slot.bone])
			var attachment_mask := PackedByteArray()
			for attachment in a.attachments:
				attachment_mask.append(slot_mask[attachment.slot])
			compiled_layers.append({"clips": clips, "points": points, "direction": direction, "weight": weight, "additive": mode == "additive", "start": start,
				"end": end, "fade_in": fade_in, "fade_out": fade_out, "rate": rate, "phase": phase, "all": all, "mask": mask, "slots": slot_mask, "attachments": attachment_mask})
		a.mix_ids.append(id)
		a.mixes.append({"name": compiler._text(m.get("name", id), "mix name", 4096, true), "duration": duration, "loop": compiler._bool(m.get("loop", true), "mix loop"), "layers": compiled_layers})

func prepare(a: PlyAsset, mix: Dictionary) -> void:
	_sum.resize(a.rest.size())
	_weight.resize(a.rest.size())
	_color_sum.resize(a.slots.size())
	_color_weight.resize(a.slots.size())
	_visibility.resize(a.slots.size())
	_visibility_weight.resize(a.slots.size())
	_attachment.resize(a.slots.size())
	_attachment_weight.resize(a.slots.size())
	_deform_weight.resize(a.attachments.size())
	_deform_weight.fill(0)
	_deform_sum.resize(a.attachments.size())
	deforms.resize(a.attachments.size())
	for i in a.attachments.size():
		_deform_sum[i] = PackedVector2Array()
		deforms[i] = PackedVector2Array()
	_touched.clear()
	_active.clear()
	directions.clear()
	layer_weights.clear()
	_direction_weights.clear()
	for layer in mix.layers:
		directions.append(layer.direction)
		layer_weights.append(layer.weight)
		_direction_weights.append(direction_weights(layer.points,layer.direction))

static func direction_weights(points: PackedVector2Array, point: Vector2) -> PackedFloat32Array:
	var weights := PackedFloat32Array()
	weights.resize(points.size() if not points.is_empty() else 1)
	if points.is_empty():
		weights[0] = 1.0
		return weights
	var total := 0.0
	for i in points.size():
		var d := points[i].distance_squared_to(point)
		if d <= EPS * EPS:
			weights.fill(0.0)
			weights[i] = 1.0
			return weights
		weights[i] = 1.0 / d
		total += weights[i]
	for i in weights.size():
		weights[i] /= total
	return weights

static func _gain(layer: Dictionary, weight: float, time: float) -> float:
	if time < layer.start or time > layer.end:
		return 0.0
	var enter := clampf((time - layer.start) / layer.fade_in, 0.0, 1.0) if layer.fade_in > 0 else 1.0
	var leave := clampf((layer.end - time) / layer.fade_out, 0.0, 1.0) if layer.fade_out > 0 else 1.0
	return weight * minf(enter, leave)

static func _sample_time(a: Dictionary, layer: Dictionary, time: float, duration: float) -> float:
	var phase: float = (time - layer.start) * layer.rate / duration + layer.phase
	if a.loop:
		return a.duration if phase > 0.0 and absf(phase - floor(phase)) < EPS and time == duration else fposmod(phase, 1.0) * a.duration
	return clampf(phase, 0.0, 1.0) * a.duration

func sample(player: PlyPlayer, mix: Dictionary, time: float) -> void:
	var a := player.asset
	for i in _active:
		deforms[i].clear()
	_active.clear()
	player._animated_attachments.fill(-2)
	player._slot_order = player._base_slot_order
	for i in a.slots.size():
		player._authored_visibility[i] = int(a.slots[i].visible)
		player._authored_colors[i] = a.slots[i].color
	for li in mix.layers.size():
		var layer: Dictionary = mix.layers[li]
		var gain := _gain(layer, layer_weights[li], time)
		if gain <= 0.0:
			continue
		_sum.fill(0.0)
		_weight.fill(0.0)
		_color_sum.fill(Color(0,0,0,0))
		_color_weight.fill(0.0)
		_visibility.fill(-1)
		_visibility_weight.fill(0.0)
		_attachment.fill(-2)
		_attachment_weight.fill(0.0)
		for i in _touched:
			_deform_sum[i].clear()
			_deform_weight[i] = 0.0
		_touched.clear()
		var order := PackedInt32Array()
		var order_weight := 0.0
		var ws := _direction_weights[li]
		for n in layer.clips.size():
			var weight := ws[n]
			if weight <= 0.0:
				continue
			var clip: Dictionary = a.animations[layer.clips[n]]
			var at := _sample_time(clip, layer, time, mix.duration)
			for track in clip.tracks:
				var component: int = track.component
				if layer.mask[component / 5] != 0 and (not a.imported_rig or at >= track.times[0]):
					_sum[component] += PlyPlayer.sample_track(track, at) * weight
					_weight[component] += weight
			for track in clip.color_tracks:
				var i: int = track.slot
				if layer.slots[i] != 0 and (not a.imported_rig or at >= track.times[0]):
					var k := PlyPlayer._key_index(track.times, at)
					var color: Color = track.values[k].lerp(track.values[mini(k+1, track.values.size()-1)], PlyPlayer._key_mix(track,k,at))
					_color_sum[i] += color * weight
					_color_weight[i] += weight
			if not layer.additive:
				for track in clip.visibility_tracks:
					var i: int = track.slot
					if layer.slots[i] != 0 and weight > _visibility_weight[i] and (not a.imported_rig or at >= track.times[0]):
						_visibility[i] = track.values[PlyPlayer._key_index(track.times, at)]
						_visibility_weight[i] = weight
				for track in clip.attachment_tracks:
					var i: int = track.slot
					if layer.slots[i] != 0 and weight > _attachment_weight[i] and (not a.imported_rig or at >= track.times[0]):
						_attachment[i] = track.values[PlyPlayer._key_index(track.times, at)]
						_attachment_weight[i] = weight
				if layer.all and not clip.draw_order.is_empty() and weight > order_weight and (not a.imported_rig or at >= clip.draw_order.times[0]):
					order = clip.draw_order.values[PlyPlayer._key_index(clip.draw_order.times, at)]
					order_weight = weight
			for track in clip.deform_tracks:
				var i: int = track.attachment
				if layer.attachments[i] == 0 or (a.imported_rig and at < track.times[0]):
					continue
				var points: int = a.attachments[i].mesh.points.size()
				var k := PlyPlayer._key_index(track.times, at)
				var next := mini(k+1, track.times.size()-1)
				var u := PlyPlayer._key_mix(track,k,at)
				if _deform_weight[i] == 0.0:
					_touched.append(i)
					_deform_sum[i].resize(points)
					_deform_sum[i].fill(Vector2.ZERO)
				for j in points:
					_deform_sum[i][j] += track.values[k*points+j].lerp(track.values[next*points+j],u)*weight
				_deform_weight[i] += weight
		for i in _sum.size():
			if _weight[i] > 0.0:
				var value: float = player._pose[i] + (_sum[i] - a.rest[i] * _weight[i])*gain if layer.additive else player._pose[i]*(1.0-_weight[i]*gain)+_sum[i]*gain
				if not is_finite(value) or absf(value) > 1e7:
					continue
				if i % 5 >= 3 and absf(value) < 0.0001:
					value = -0.0001 if value < 0.0 else 0.0001
				player._pose[i] = value
		for i in a.slots.size():
			if _color_weight[i] > 0.0:
				var color: Color = player._authored_colors[i] + (_color_sum[i] - a.slots[i].color*_color_weight[i])*gain if layer.additive else player._authored_colors[i]*(1.0-_color_weight[i]*gain)+_color_sum[i]*gain
				player._authored_colors[i] = Color(clampf(color.r,0,1),clampf(color.g,0,1),clampf(color.b,0,1),clampf(color.a,0,1))
			if gain >= 0.5:
				if _visibility[i] >= 0:
					player._authored_visibility[i] = _visibility[i]
				if _attachment[i] != -2:
					player._animated_attachments[i] = _attachment[i]
		if gain >= 0.5 and order_weight > 0.0:
			player._slot_order = order
		for i in _touched:
			if deforms[i].is_empty():
				_active.append(i)
				deforms[i].resize(_deform_sum[i].size())
				deforms[i].fill(Vector2.ZERO)
			for j in deforms[i].size():
				deforms[i][j] = deforms[i][j]+_deform_sum[i][j]*gain if layer.additive else deforms[i][j]*(1.0-gain*_deform_weight[i])+_deform_sum[i][j]*gain
	for i in a.slots.size():
		player._visible_slots[i] = player._authored_visibility[i] if player._visibility_override[i] < 0 else player._visibility_override[i]
		player._colors[i] = player._authored_colors[i] if player._color_override_set[i] == 0 else player._color_override[i]
	player._refresh_attachments()


func set_direction(layer_index: int, layer: Dictionary, direction: Vector2) -> void:
	directions[layer_index] = direction
	_direction_weights[layer_index] = direction_weights(layer.points, direction)

## Markers emit once per participating layer. A 2D source uses its dominant
## point (stable order on equal weights), preventing duplicated footsteps.
## The caller limits work across outer loops as well.
func events_between(a: PlyAsset, mix: Dictionary, from: float, to: float, include_from: bool, budget: int) -> Dictionary:
	var pending: Array[Dictionary] = []
	var skipped := 0
	for li in mix.layers.size():
		var layer: Dictionary = mix.layers[li]
		if layer.rate <= 0.0 or layer_weights[li] <= 0.0 or to < layer.start or from > layer.end:
			continue
		var ws := _direction_weights[li]
		var dominant := 0
		for i in ws.size():
			if ws[i] > ws[dominant]:
				dominant = i
		var clip_index: int = layer.clips[dominant]
		var clip: Dictionary = a.animations[clip_index]
		if clip.events.is_empty():
			continue
		var begin := maxf(from, layer.start)
		var end := minf(to, layer.end)
		var first_phase: float = (begin-layer.start)*layer.rate/mix.duration+layer.phase
		var last_phase: float = (end-layer.start)*layer.rate/mix.duration+layer.phase
		# Only visit intersecting clip cycles and binary-search event keys,
		# not all authored event markers each frame.
		var first_cycle := int(floor(first_phase))-1
		var last_cycle := int(floor(last_phase))
		if not clip.loop:
			first_cycle = maxi(first_cycle,0)
			last_cycle = mini(last_cycle,0)
		for cycle in range(first_cycle,last_cycle+1):
			var left := maxf(0.0,(first_phase-cycle)*clip.duration)
			var right := minf(clip.duration,(last_phase-cycle)*clip.duration)
			if right < left:
				continue
			var lo := _event_index(clip.events,left-1e-7)
			var hi := _event_index(clip.events,right+1e-7)
			for k in range(lo,hi):
				var event: Dictionary = clip.events[k]
				var q: float = event.time/clip.duration
				var when: float = layer.start+(float(cycle)+q-layer.phase)*mix.duration/layer.rate
				if (not include_from and when <= from+1e-6) or when < begin-1e-6 or when > end+1e-6 or _gain(layer,layer_weights[li],when) <= 0.0:
					continue
				pending.append({"time":when,"layer":li,"animation":a.animation_ids[clip_index],"name":event.name,"value":event.value,"event_time":event.time,"order":event.order})
				if pending.size() > budget*2 + 64:
					pending.sort_custom(_event_order)
					skipped += pending.size()-budget
					pending.resize(budget)
	pending.sort_custom(_event_order)
	if pending.size() > budget:
		skipped += pending.size()-budget
		pending.resize(budget)
	return {"pending":pending,"skipped":skipped}

static func _event_order(a: Dictionary,b: Dictionary) -> bool:
	if a.time != b.time:
		return a.time < b.time
	if a.layer != b.layer:
		return a.layer < b.layer
	return a.order < b.order


static func _event_index(events: Array,time: float) -> int:
	var lo := 0
	var hi := events.size()
	while lo < hi:
		var mid := (lo+hi)>>1
		if float(events[mid].time) < time:
			lo = mid+1
		else:
			hi = mid
	return lo
