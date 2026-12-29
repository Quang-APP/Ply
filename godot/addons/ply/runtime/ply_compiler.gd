@tool
class_name PlyCompiler
extends RefCounted
## Checks the versioned JSON contract once and compiles IDs and key data into dense indices.
## No scripts, absolute paths or external filesystem/network requests are accepted.

const MAX_FILE_BYTES := 64 * 1024 * 1024
const MAX_TEXTURE_PIXELS := 64 * 1024 * 1024
const MAX_BONES := 4096
const MAX_SLOTS := 4096
const MAX_ATTACHMENTS := 4096
const MAX_VERTICES := 200000
const MAX_WEIGHTS := 1000000
const MAX_KEYS := 500000
const MAX_EVENTS := 100000
const MAX_ANIMATIONS := 1024
const PROPERTIES := ["x", "y", "rotation", "scale_x", "scale_y"]
const DEFAULT_CURVE := Vector4(0.25, 0.1, 0.25, 1.0)

var _error := ""
var _asset: PlyAsset
var _base := ""
var _bone_map: Dictionary = {}
var _slot_map: Dictionary = {}
var _attachment_map: Dictionary = {}
var _skin_map: Dictionary = {}
var _animation_map: Dictionary = {}
var _textures: Dictionary = {}
var _vertices := 0
var _weights := 0
var _keys := 0
var _events := 0
var _texture_pixels := 0

static func load_path(path: String) -> Dictionary:
	if not _safe_res_path(path) or _linked_path(path):
		return {"ok": false, "error": "Ply source must be a regular res:// file, without linked or traversing paths."}
	var f := FileAccess.open(path, FileAccess.READ)
	if f == null:
		return {"ok": false, "error": "Cannot open Ply source: %s" % error_string(FileAccess.get_open_error())}
	if f.get_length() > MAX_FILE_BYTES:
		return {"ok": false, "error": "Ply source exceeds 64 MiB."}
	var json := JSON.new()
	var error := json.parse(f.get_as_text())
	f.close()
	if error != OK:
		return {"ok": false, "error": "Invalid JSON at line %d: %s" % [json.get_error_line(), json.get_error_message()]}
	return PlyCompiler.new().compile(json.data, path.get_base_dir())

static func _safe_res_path(path: String) -> bool:
	if not path.begins_with("res://") or path.contains("\\"):
		return false
	var relative := path.trim_prefix("res://")
	return _safe_relative(relative)

static func _safe_relative(path: String) -> bool:
	if path.is_empty() or path.begins_with("/") or path.contains("\\") or path.contains(":") or path.length() > 1024:
		return false
	for c in path:
		if c.unicode_at(0) < 32 or c.unicode_at(0) == 127:
			return false
	for component in path.split("/", true):
		if component.is_empty() or component == "." or component == "..":
			return false
	return true

static func _linked_path(path: String) -> bool:
	# The editor scans source directories; never follow symbolic links beyond the project.
	# In an exported PCK, paths are virtual and the previously validated .res is loaded instead.
	var parent := "res://"
	for part in path.trim_prefix("res://").split("/", false):
		var directory := DirAccess.open(parent)
		if directory != null and directory.is_link(part):
			return true
		parent = parent.path_join(part)
	return false

func compile(document: Variant, base: String) -> Dictionary:
	_error = ""
	_bone_map.clear()
	_slot_map.clear()
	_attachment_map.clear()
	_skin_map.clear()
	_animation_map.clear()
	_textures.clear()
	_vertices = 0
	_weights = 0
	_keys = 0
	_events = 0
	_texture_pixels = 0
	_asset = PlyAsset.new()
	_base = "res://" if base in ["res:", "res:/", "res://"] else base.trim_suffix("/")
	if _base != "res://" and not _safe_res_path(_base):
		return {"ok": false, "error": "Invalid asset directory."}
	var data := _object(document, "document")
	if data.get("schema") != "ply.runtime" or _integer(data.get("version"), "version", 1, 1) != 1:
		return {"ok": false, "error": "Unsupported Ply schema or version; expected ply.runtime v1."}
	var canvas := _object(data.get("canvas"), "canvas")
	_asset.canvas_size = Vector2i(_integer(canvas.get("width"), "canvas.width", 1, 8192), _integer(canvas.get("height"), "canvas.height", 1, 8192))
	_compile_bones(_array(data.get("bones", []), "bones", MAX_BONES))
	_compile_slots(_array(data.get("slots", []), "slots", MAX_SLOTS))
	_compile_attachments(_array(data.get("attachments", []), "attachments", MAX_ATTACHMENTS))
	_resolve_slot_attachments(_array(data.get("slots", []), "slots", MAX_SLOTS))
	_compile_skins(_array(data.get("skins", []), "skins", MAX_ATTACHMENTS), data.get("default_skin"))
	_compile_animations(_array(data.get("animations", []), "animations", MAX_ANIMATIONS))
	_compile_constraints(_array(data.get("constraints", []), "constraints", MAX_BONES))
	if not _error.is_empty():
		return {"ok": false, "error": _error}
	return {"ok": true, "asset": _asset}

func _fail(message: String) -> void:
	if _error.is_empty():
		_error = message

func _object(value: Variant, label: String) -> Dictionary:
	if not value is Dictionary:
		_fail("%s must be an object." % label)
		return {}
	return value

func _array(value: Variant, label: String, limit: int) -> Array:
	if not value is Array or value.size() > limit:
		_fail("%s must be an array of at most %d entries." % [label, limit])
		return []
	return value

func _text(value: Variant, label: String, limit: int = 256, allow_empty: bool = false) -> String:
	if not value is String or value.length() > limit or (value.is_empty() and not allow_empty):
		_fail("%s must be a string (max %d characters)." % [label, limit])
		return ""
	return value

func _num(value: Variant, label: String, low: float = -1e7, high: float = 1e7) -> float:
	if not (value is float or value is int):
		_fail("%s must be numeric." % label)
		return 0.0
	var n := float(value)
	if not is_finite(n) or n < low or n > high:
		_fail("%s is outside the allowed finite range." % label)
		return 0.0
	return n

func _integer(value: Variant, label: String, low: int, high: int) -> int:
	var n := _num(value, label, float(low), float(high))
	if n != floor(n):
		_fail("%s must be an integer." % label)
	return int(n)

func _bool(value: Variant, label: String) -> bool:
	if not value is bool:
		_fail("%s must be boolean." % label)
		return false
	return value

func _id(value: Variant, label: String, table: Dictionary, index: int) -> String:
	var id := _text(value, label, 128)
	if id.to_utf8_buffer().size() > 128:
		_fail("Stable ID exceeds 128 UTF-8 bytes.")
	for c in id:
		if c.unicode_at(0) < 32 or c.unicode_at(0) == 127:
			_fail("Stable ID contains a control character.")
	if table.has(id):
		_fail("Duplicate %s: %s" % [label, id])
	table[id] = index
	return id

func _ref(value: Variant, label: String, table: Dictionary, nullable: bool = false) -> int:
	if value == null and nullable:
		return -1
	var id := _text(value, label)
	if not table.has(id):
		_fail("Unknown %s: %s" % [label, id])
		return -1
	return table[id]

func _transform(value: Variant, label: String) -> PackedFloat32Array:
	var t := _object(value, label)
	var scale_x := _num(t.get("scale_x", 1), label + ".scale_x")
	var scale_y := _num(t.get("scale_y", 1), label + ".scale_y")
	if absf(scale_x) < 0.0001 or absf(scale_y) < 0.0001:
		_fail("%s has singular scale." % label)
	return PackedFloat32Array([
		_num(t.get("x", 0), label + ".x"),
		_num(t.get("y", 0), label + ".y"),
		_num(t.get("rotation", 0), label + ".rotation"),
		scale_x, scale_y
	])

static func transform(values: PackedFloat32Array, offset: int = 0) -> Transform2D:
	return Transform2D(values[offset + 2], Vector2(values[offset + 3], values[offset + 4]), 0.0, Vector2(values[offset], values[offset + 1]))

func _compile_bones(items: Array) -> void:
	var count := items.size()
	_asset.bone_parents.resize(count)
	_asset.bone_lengths.resize(count)
	_asset.rest.resize(count * 5)
	var children: Array = []
	children.resize(count)
	for i in count:
		children[i] = []
		var b := _object(items[i], "bone %d" % i)
		var id := _id(b.get("id"), "bone id", _bone_map, i)
		_asset.bone_ids.append(id)
		_asset.bone_names.append(_text(b.get("name", id), "bone name", 4096, true))
		_asset.bone_lengths[i] = _num(b.get("length", 0), "bone length", 0, 1e6)
		var rest_values := _transform(b.get("rest", {}), "bone rest")
		for k in 5:
			_asset.rest[i * 5 + k] = rest_values[k]
	for i in count:
		var b := _object(items[i], "bone")
		var parent := _ref(b.get("parent"), "bone parent", _bone_map, true)
		_asset.bone_parents[i] = parent
		if parent == i:
			_fail("Bone cannot parent itself.")
		elif parent >= 0:
			children[parent].append(i)
		else:
			_asset.bone_order.append(i)
	var cursor := 0
	while cursor < _asset.bone_order.size():
		var bone: int = _asset.bone_order[cursor]
		cursor += 1
		for child in children[bone]:
			_asset.bone_order.append(child)
	if _asset.bone_order.size() != count:
		_fail("Bone hierarchy contains a cycle.")

func _compile_slots(items: Array) -> void:
	for i in items.size():
		var s := _object(items[i], "slot")
		var id := _id(s.get("id"), "slot id", _slot_map, i)
		_asset.slot_ids.append(id)
		var rgba := _array(s.get("color", [1, 1, 1, 1]), "slot color", 4)
		if rgba.size() != 4:
			_fail("Slot color requires four channels.")
			rgba = [1, 1, 1, 1]
		_asset.slots.append({
			"name": _text(s.get("name", id), "slot name", 4096, true),
			"bone": _ref(s.get("bone"), "slot bone", _bone_map),
			"attachment": -1,
			"visible": _bool(s.get("visible", true), "slot visible"),
			"color": Color(_num(rgba[0], "r", 0, 1), _num(rgba[1], "g", 0, 1), _num(rgba[2], "b", 0, 1), _num(rgba[3], "a", 0, 1))
		})

func _texture(value: Variant) -> Texture2D:
	var relative := _text(value, "texture path", 511)
	if not _safe_relative(relative) or relative.get_extension() != "png":
		_fail("Texture must be a safe relative PNG path: %s" % relative)
		return null
	var path := _base.path_join(relative)
	if not _safe_res_path(path) or _linked_path(path):
		_fail("Unsafe or linked texture path: %s" % relative)
		return null
	if _textures.has(path):
		return _textures[path]
	# Inspect the original PNG header when present, before loading its texture.
	# Exported Godot projects may remap PNGs to imported textures with no source file.
	if FileAccess.file_exists(path):
		var source := FileAccess.open(path, FileAccess.READ)
		if source == null or source.get_length() < 33 or source.get_length() > MAX_FILE_BYTES:
			_fail("Texture source is missing, truncated or oversized: %s" % relative)
			return null
		var header := source.get_buffer(16)
		source.big_endian = true
		var w := source.get_32()
		var h := source.get_32()
		if header.slice(0, 8) != PackedByteArray([137, 80, 78, 71, 13, 10, 26, 10]) or header.slice(12, 16).get_string_from_ascii() != "IHDR" or not _texture_dimensions(w, h):
			_fail("Invalid or oversized PNG texture: %s" % relative)
			return null
		if _texture_pixels + w * h > MAX_TEXTURE_PIXELS:
			_fail("Combined texture pixel budget exceeded.")
			return null
	if not ResourceLoader.exists(path, "Texture2D"):
		_fail("Texture missing or not imported: %s" % relative)
		return null
	var resource := ResourceLoader.load(path, "Texture2D")
	if not resource is Texture2D:
		_fail("Texture is not a Godot Texture2D: %s" % relative)
		return null
	var size := Vector2i(resource.get_width(), resource.get_height())
	if not _texture_dimensions(size.x, size.y) or _texture_pixels + size.x * size.y > MAX_TEXTURE_PIXELS:
		_fail("Combined texture pixel budget exceeded or texture dimensions invalid.")
		return null
	_texture_pixels += size.x * size.y
	_textures[path] = resource
	return resource

static func _texture_dimensions(w: int, h: int) -> bool:
	return w > 0 and h > 0 and w <= 8192 and h <= 8192 and w * h <= 32 * 1024 * 1024

func _compile_attachments(items: Array) -> void:
	for i in items.size():
		var a := _object(items[i], "attachment")
		var id := _id(a.get("id"), "attachment id", _attachment_map, i)
		_asset.attachment_ids.append(id)
		var mesh: Dictionary = {}
		if a.get("mesh") != null:
			mesh = _compile_mesh(_object(a.mesh, "mesh"))
		_asset.attachments.append({
			"name": _text(a.get("name", id), "attachment name", 4096, true),
			"slot": _ref(a.get("slot"), "attachment slot", _slot_map),
			"texture": _texture(a.get("texture")),
			"size": Vector2(_integer(a.get("width"), "attachment width", 1, 8192), _integer(a.get("height"), "attachment height", 1, 8192)),
			"transform": transform(_transform(a.get("transform", {}), "attachment transform")),
			"mesh": mesh
		})
		if not _error.is_empty():
			return

func _compile_mesh(mesh: Dictionary) -> Dictionary:
	var items := _array(mesh.get("vertices"), "mesh vertices", MAX_VERTICES)
	_vertices += items.size()
	if _vertices > MAX_VERTICES or items.size() < 3:
		_fail("Mesh vertex limit exceeded or mesh has fewer than three vertices.")
		return {}
	var points := PackedVector2Array()
	var uv := PackedVector2Array()
	var offsets := PackedInt32Array([0])
	var bones := PackedInt32Array()
	var influences := PackedFloat32Array()
	var local_points := PackedVector2Array()
	points.resize(items.size())
	uv.resize(items.size())
	for i in items.size():
		var v := _object(items[i], "vertex")
		points[i] = Vector2(_num(v.get("x"), "vertex x"), _num(v.get("y"), "vertex y"))
		uv[i] = Vector2(_num(v.get("u"), "vertex u", 0, 1), _num(v.get("v"), "vertex v", 0, 1))
		var weights := _array(v.get("weights", []), "vertex weights", 16)
		_weights += weights.size()
		if _weights > MAX_WEIGHTS:
			_fail("Mesh influence limit exceeded.")
			return {}
		var total := 0.0
		var seen: Dictionary = {}
		for w in weights:
			var weight := _object(w, "weight")
			var bone := _ref(weight.get("bone"), "weight bone", _bone_map)
			var amount := _num(weight.get("weight"), "weight", 0, 1)
			total += amount
			if seen.has(bone):
				_fail("A vertex repeats a bone influence.")
			seen[bone] = true
			bones.append(bone)
			influences.append(amount)
			local_points.append(Vector2(_num(weight.get("x"), "weight x"), _num(weight.get("y"), "weight y")))
		if not weights.is_empty() and absf(total - 1.0) > 0.002:
			_fail("Vertex weights must sum to one.")
		offsets.append(bones.size())
	var raw_indices := _array(mesh.get("triangles"), "mesh triangles", MAX_VERTICES * 6)
	if raw_indices.size() < 3 or raw_indices.size() % 3 != 0:
		_fail("Mesh triangles must contain index triplets.")
	var indices := PackedInt32Array()
	for i in raw_indices.size():
		indices.append(_integer(raw_indices[i], "triangle index", 0, items.size() - 1))
	return {"points": points, "uv": uv, "triangles": indices, "offsets": offsets, "bones": bones, "weights": influences, "local_points": local_points}

func _resolve_slot_attachments(items: Array) -> void:
	for i in mini(items.size(), _asset.slots.size()):
		var slot := _object(items[i], "slot")
		var attachment := _ref(slot.get("attachment"), "slot attachment", _attachment_map, true)
		if attachment >= 0 and attachment < _asset.attachments.size():
			if _asset.attachments[attachment].slot != i:
				_fail("Slot attachment belongs to another slot.")
			_asset.slots[i].attachment = attachment

func _compile_skins(items: Array, default_id: Variant) -> void:
	for i in items.size():
		var s := _object(items[i], "skin")
		var id := _id(s.get("id"), "skin id", _skin_map, i)
		_asset.skin_ids.append(id)
		var replacements := _object(s.get("slots", {}), "skin slots")
		var mapping := PackedInt32Array()
		mapping.resize(_asset.slots.size())
		mapping.fill(-1)
		for slot_id in replacements:
			var slot := _ref(slot_id, "skin slot", _slot_map)
			var attachment := _ref(replacements[slot_id], "skin attachment", _attachment_map)
			if slot >= 0 and attachment >= 0 and attachment < _asset.attachments.size():
				if _asset.attachments[attachment].slot != slot:
					_fail("Skin attachment belongs to another slot.")
				mapping[slot] = attachment
		_asset.skins.append({"name": _text(s.get("name", id), "skin name", 4096, true), "slots": mapping})
	_asset.default_skin = _ref(default_id, "default skin", _skin_map, true)

func _compile_animations(items: Array) -> void:
	for i in items.size():
		var animation := _object(items[i], "animation")
		var id := _id(animation.get("id"), "animation id", _animation_map, i)
		_asset.animation_ids.append(id)
		var duration := _num(animation.get("duration"), "animation duration", 0.01, 3600)
		var track_ids: Dictionary = {}
		var tracks: Array[Dictionary] = []
		for raw_track in _array(animation.get("tracks", []), "animation tracks", MAX_BONES * 5):
			var t := _object(raw_track, "track")
			var bone := _ref(t.get("bone"), "track bone", _bone_map)
			var prop := PROPERTIES.find(t.get("property"))
			if prop < 0:
				_fail("Unsupported animation track property.")
				continue
			var component := bone * 5 + prop
			if track_ids.has(component):
				_fail("Duplicate animation track for bone property.")
			track_ids[component] = true
			var keys := _array(t.get("keys"), "track keys", MAX_KEYS)
			_keys += keys.size()
			if _keys > MAX_KEYS:
				_fail("Animation key limit exceeded.")
				return
			if keys.is_empty():
				continue
			var times := PackedFloat64Array()
			var values := PackedFloat32Array()
			var kinds := PackedByteArray()
			var curves := PackedFloat32Array()
			var previous := -1.0
			for raw_key in keys:
				var k := _object(raw_key, "key")
				var t0 := _num(k.get("time"), "key time", 0, duration)
				if t0 <= previous:
					_fail("Track keys must be strictly increasing in time.")
				previous = t0
				times.append(t0)
				values.append(_num(k.get("value"), "key value"))
				var kind := ["linear", "step", "bezier"].find(k.get("interpolation", "linear"))
				if kind < 0:
					_fail("Unsupported key interpolation.")
				kinds.append(maxi(kind, 0))
				var curve := DEFAULT_CURVE
				if k.get("curve") != null:
					var c := _array(k.curve, "Bezier curve", 4)
					if c.size() != 4:
						_fail("Bezier curve requires four control coordinates.")
					else:
						curve = Vector4(_num(c[0], "Bezier x1", 0, 1), _num(c[1], "Bezier y1", 0, 1), _num(c[2], "Bezier x2", 0, 1), _num(c[3], "Bezier y2", 0, 1))
				curves.append_array(PackedFloat32Array([curve.x, curve.y, curve.z, curve.w]))
			tracks.append({"component": component, "times": times, "values": values, "kinds": kinds, "curves": curves})
		var events: Array[Dictionary] = []
		for raw_event in _array(animation.get("events", []), "events", MAX_EVENTS):
			_events += 1
			if _events > MAX_EVENTS:
				_fail("Animation event limit exceeded.")
				return
			var event := _object(raw_event, "event")
			var event_name := _text(event.get("name"), "event name")
			var event_value := _text(event.get("value", ""), "event value", 4096, true)
			if event_name.strip_edges().is_empty() or event_name.to_utf8_buffer().size() > 256 or event_value.to_utf8_buffer().size() > 4096:
				_fail("Invalid event name or value.")
			events.append({"time": _num(event.get("time"), "event time", 0, duration), "name": event_name, "value": event_value, "order": events.size()})
		events.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.time < b.time or (a.time == b.time and a.order < b.order))
		_asset.animations.append({"name": _text(animation.get("name", id), "animation name", 4096, true), "duration": duration, "loop": _bool(animation.get("loop", true), "animation loop"), "tracks": tracks, "events": events})

func _compile_constraints(items: Array) -> void:
	var seen: Dictionary = {}
	for i in items.size():
		var c := _object(items[i], "constraint")
		var id := _id(c.get("id"), "constraint id", seen, i)
		var upper := _ref(c.get("upper"), "IK upper", _bone_map)
		var lower := _ref(c.get("lower"), "IK lower", _bone_map)
		var target := _ref(c.get("target"), "IK target", _bone_map)
		var bend := _integer(c.get("bend", 1), "IK bend", -1, 1)
		if bend == 0:
			_fail("IK bend must be -1 or 1.")
		if upper >= 0 and lower >= 0 and target >= 0:
			if _asset.bone_parents[lower] != upper:
				_fail("IK lower must be a direct child of upper.")
			var ancestor := target
			var remaining := _asset.bone_ids.size()
			while ancestor >= 0 and remaining > 0:
				if ancestor == upper or ancestor == lower:
					_fail("IK target may not be in its own constrained chain.")
					break
				ancestor = _asset.bone_parents[ancestor]
				remaining -= 1
		_asset.constraints.append({"id": id, "name": _text(c.get("name", id), "constraint name", 4096, true), "upper": upper, "lower": lower, "target": target, "mix": _num(c.get("mix", 1), "IK mix", 0, 1), "bend": bend})
