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
const MAX_DEFORM_OFFSETS := 3200000
const MAX_ORDER_INDICES := 2000000
const ADVANCED_FIELDS := ["visibility_tracks", "color_tracks", "attachment_tracks", "draw_order_keys", "deform_tracks"]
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
var _deform_offsets := 0
var _order_indices := 0
var _rest_world: Array[Transform2D] = []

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
	_deform_offsets = 0
	_order_indices = 0
	_rest_world.clear()
	_asset = PlyAsset.new()
	_base = "res://" if base in ["res:", "res:/", "res://"] else base.trim_suffix("/")
	if _base != "res://" and not _safe_res_path(_base):
		return {"ok": false, "error": "Invalid asset directory."}
	var data := _object(document, "document")
	var version := _integer(data.get("version"), "version", 1, 4)
	if data.get("schema") != "ply.runtime" or not _error.is_empty():
		return {"ok": false, "error": "Unsupported Ply schema or version; expected ply.runtime v1, v2, v3 or v4."}
	_asset.schema_version = version
	var canvas := _object(data.get("canvas"), "canvas")
	_asset.canvas_size = Vector2i(_integer(canvas.get("width"), "canvas.width", 1, 8192), _integer(canvas.get("height"), "canvas.height", 1, 8192))
	_compile_bones(_array(data.get("bones", []), "bones", MAX_BONES))
	if not _error.is_empty():
		return {"ok": false, "error": _error}
	_compile_imported_rig(data.get("imported_rig"))
	if not _error.is_empty():
		return {"ok": false, "error": _error}
	_compile_slots(_array(data.get("slots", []), "slots", MAX_SLOTS))
	_compile_attachments(_array(data.get("attachments", []), "attachments", MAX_ATTACHMENTS))
	_resolve_slot_attachments(_array(data.get("slots", []), "slots", MAX_SLOTS))
	_compile_skins(_array(data.get("skins", []), "skins", MAX_ATTACHMENTS), data.get("default_skin"))
	_compile_animations(_array(data.get("animations", []), "animations", MAX_ANIMATIONS))
	_compile_constraints(_array(data.get("constraints", []), "constraints", MAX_BONES))
	_compile_sway(data)
	_compile_live_constraints(data)
	_compile_clipping(data)

	if _error.is_empty():
		PlyMixing.compile(self, data)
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

# Imported rigs preserve the authored transform inheritance modes.
# Indices: normal, only_translation, no_scale, no_rotation_or_reflection.
static func compose(parent: Transform2D, local: Transform2D, angle: float, scale: Vector2, inherit: int) -> Transform2D:
	if inherit == 0:
		return parent * local
	var position := parent * local.origin
	if inherit == 1:
		return Transform2D(local.x, local.y, position)
	if inherit == 2:
		var x := parent.basis_xform(Vector2.from_angle(angle)).normalized()
		if x == Vector2.ZERO:
			x = Vector2.RIGHT
		var handed := -1.0 if parent.determinant() < 0.0 else 1.0
		return Transform2D(x * scale.x, Vector2(-x.y, x.x) * handed * scale.y, position)
	var axis := parent.x.normalized()
	if axis == Vector2.ZERO:
		axis = Vector2.RIGHT
	var perp := Vector2(-axis.y, axis.x)
	var stripped := Transform2D(Vector2(axis.dot(parent.x), perp.dot(parent.x)), Vector2(axis.dot(parent.y), perp.dot(parent.y)), Vector2.ZERO)
	if stripped.determinant() < 0.0:
		stripped.y = -stripped.y
	return Transform2D(stripped.basis_xform(local.x), stripped.basis_xform(local.y), position)

func _scalar_curve(c: Array) -> Vector4:
	if _asset.imported_rig:
		return Vector4(_num(c[0], "Bezier x1", -0.02, 1.02), _num(c[1], "Bezier y1", -10000, 10000), _num(c[2], "Bezier x2", -0.02, 1.02), _num(c[3], "Bezier y2", -10000, 10000))
	return Vector4(_num(c[0], "Bezier x1", 0, 1), _num(c[1], "Bezier y1", 0, 1), _num(c[2], "Bezier x2", 0, 1), _num(c[3], "Bezier y2", 0, 1))

func _compile_imported_rig(value: Variant) -> void:
	if value == null:
		return
	if _asset.schema_version < 4:
		_fail("Imported rig compatibility requires Ply runtime v4.")
		return
	var imported := _object(value, "imported rig")
	var inherit := _object(imported.get("inherit", {}), "imported inheritance")
	if inherit.size() > _asset.bone_ids.size():
		_fail("Imported inheritance exceeds bone count.")
		return
	_asset.imported_rig = true
	_asset.imported_inherit.resize(_asset.bone_ids.size())
	_asset.imported_inherit.fill(0)
	for id in inherit:
		var bone := _ref(id, "imported inheritance bone", _bone_map)
		var mode := ["normal", "only_translation", "no_scale", "no_rotation_or_reflection"].find(inherit[id])
		if bone < 0 or mode < 0:
			_fail("Invalid imported inheritance mode.")
			return
		_asset.imported_inherit[bone] = mode
	var seen := {}
	# Cache affected descendants for the common small/medium rig. Bound the
	# total index allocation; very large chains retain full-FK fallback.
	var index_budget := MAX_ORDER_INDICES
	for raw in _array(imported.get("ik", []), "imported IK", _asset.bone_ids.size()):
		var c := _object(raw, "imported IK constraint")
		var id := _id(c.get("id"), "imported IK id", seen, seen.size())
		var upper := _ref(c.get("upper"), "imported upper bone", _bone_map)
		var lower := _ref(c.get("lower"), "imported lower bone", _bone_map)
		var target := _ref(c.get("target"), "imported IK target", _bone_map)
		var bend := _integer(c.get("bend"), "imported bend", -1, 1)
		if upper < 0 or lower < 0 or target < 0 or bend == 0 or _asset.bone_parents[lower] != upper or _depends(target, upper) or _asset.bone_lengths[lower] <= 0.0:
			_fail("Invalid imported IK geometry.")
			return
		var affected := PackedInt32Array()
		if index_budget >= _asset.bone_ids.size():
			var member := PackedByteArray()
			member.resize(_asset.bone_ids.size())
			member[upper] = 1
			for bone in _asset.bone_order:
				var parent := _asset.bone_parents[bone]
				if member[bone] != 0 or (parent >= 0 and member[parent] != 0):
					member[bone] = 1
					affected.append(bone)
			index_budget -= affected.size()
		_asset.imported_ik.append({"id": id, "upper": upper, "lower": lower, "target": target, "bend": bend, "mix": _num(c.get("mix"), "imported IK mix", 0, 1), "softness": _num(c.get("softness"), "imported IK softness", 0), "stretch": _bool(c.get("stretch"), "imported IK stretch"), "affected": affected})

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
						curve = _scalar_curve(c)
				curves.append_array(PackedFloat32Array([curve.x, curve.y, curve.z, curve.w]))
			tracks.append({"component": component, "times": times, "values": values, "kinds": kinds, "curves": curves, "imported_curve": _asset.imported_rig})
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
		var compiled := {"name": _text(animation.get("name", id), "animation name", 4096, true), "duration": duration, "loop": _bool(animation.get("loop", true), "animation loop"), "tracks": tracks, "events": events}
		if _asset.schema_version == 1:
			for field in ADVANCED_FIELDS:
				if animation.has(field) and not (animation[field] is Array and animation[field].is_empty()):
					_fail("Advanced animation field '%s' requires runtime v2." % field)
		else:
			_compile_advanced(animation, compiled, duration)
		_asset.animations.append(compiled)


# Advanced channels are compiled to packed key arrays once. A discrete key
# carries no interpolation; color and deformation use the outgoing easing.
func _key_times(keys: Array, duration: float, label: String) -> PackedFloat64Array:
	_keys += keys.size()
	if _keys > MAX_KEYS:
		_fail("Combined animation key limit exceeded.")
		return PackedFloat64Array()
	var times := PackedFloat64Array()
	var previous := -1.0
	for raw in keys:
		var k := _object(raw, label)
		var t0 := _num(k.get("time"), label + " time", 0.0, duration)
		if t0 <= previous:
			_fail("%s times must be strictly increasing." % label)
		if not k.has("value"):
			_fail("%s requires an explicit value." % label)
		previous = t0
		times.append(t0)
	return times

func _easings(keys: Array) -> Dictionary:
	var kinds := PackedByteArray()
	var curves := PackedFloat32Array()
	for raw in keys:
		var k := _object(raw, "interpolated key")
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
				curve = _scalar_curve(c)
		curves.append_array(PackedFloat32Array([curve.x, curve.y, curve.z, curve.w]))
	return {"kinds": kinds, "curves": curves}

func _compile_advanced(animation: Dictionary, compiled: Dictionary, duration: float) -> void:
	for field in ["visibility_tracks", "color_tracks", "attachment_tracks"]:
		var tracks: Array[Dictionary] = []
		var seen: Dictionary = {}
		for raw in _array(animation.get(field, []), field, MAX_SLOTS):
			var t := _object(raw, field)
			var slot := _ref(t.get("slot"), "animated slot", _slot_map)
			if slot < 0:
				return
			if seen.has(slot):
				_fail("Duplicate %s for slot." % field)
				return
			seen[slot] = true
			var keys := _array(t.get("keys"), field + " keys", MAX_KEYS)
			var times := _key_times(keys, duration, field + " key")
			if not _error.is_empty():
				return
			if keys.is_empty():
				_fail("Advanced slot track requires at least one key.")
				return
			var track := {"slot": slot, "times": times}
			if field == "visibility_tracks":
				var visibility := PackedByteArray()
				for k in keys:
					visibility.append(1 if _bool(k.value, "visibility key value") else 0)
				track.values = visibility
			elif field == "attachment_tracks":
				var attachments := PackedInt32Array()
				for k in keys:
					var attachment := _ref(k.value, "attachment key value", _attachment_map, true)
					if attachment >= 0 and _asset.attachments[attachment].slot != slot:
						_fail("Animated attachment belongs to a different slot.")
					attachments.append(attachment)
				track.values = attachments
			else:
				var colors := PackedColorArray()
				for k in keys:
					var rgba := _array(k.value, "color key value", 4)
					if rgba.size() != 4:
						_fail("Animated color requires four channels.")
						return
					colors.append(Color(_num(rgba[0], "r", 0, 1), _num(rgba[1], "g", 0, 1), _num(rgba[2], "b", 0, 1), _num(rgba[3], "a", 0, 1)))
				track.values = colors
				track.merge(_easings(keys))
				track.imported_curve = _asset.imported_rig
			tracks.append(track)
		compiled[field] = tracks
	compiled.draw_order = {}
	var order_keys := _array(animation.get("draw_order_keys", []), "draw order keys", MAX_KEYS)
	var order_times := _key_times(order_keys, duration, "draw order key")
	if not _error.is_empty():
		return
	if not order_keys.is_empty():
		var orders: Array[PackedInt32Array] = []
		for k in order_keys:
			var order := _array(k.value, "draw order value", MAX_SLOTS)
			_order_indices += order.size()
			if _order_indices > MAX_ORDER_INDICES or order.size() != _asset.slots.size():
				_fail("Draw order must be a complete slot permutation within the index budget.")
				return
			var indices := PackedInt32Array()
			var seen: Dictionary = {}
			for id in order:
				var slot := _ref(id, "draw order slot", _slot_map)
				if slot < 0 or seen.has(slot):
					_fail("Draw order has an invalid or duplicate slot.")
					return
				seen[slot] = true
				indices.append(slot)
			orders.append(indices)
		compiled.draw_order = {"times": order_times, "values": orders}
	var deforms: Array[Dictionary] = []
	var seen_deforms: Dictionary = {}
	for raw in _array(animation.get("deform_tracks", []), "deform tracks", MAX_ATTACHMENTS):
		var track := _object(raw, "deform track")
		var attachment := _ref(track.get("attachment"), "deform attachment", _attachment_map)
		if attachment < 0 or seen_deforms.has(attachment):
			_fail("Invalid or duplicate deform track.")
			return
		seen_deforms[attachment] = true
		var mesh: Dictionary = _asset.attachments[attachment].mesh
		if mesh.is_empty():
			_fail("Deform tracks require a mesh attachment.")
			return
		var keys := _array(track.get("keys"), "deform keys", MAX_KEYS)
		var times := _key_times(keys, duration, "deform key")
		if not _error.is_empty():
			return
		if keys.is_empty():
			_fail("Deform track requires at least one key.")
			return
		var count: int = mesh.points.size()
		_deform_offsets += count * keys.size()
		if _deform_offsets > MAX_DEFORM_OFFSETS:
			_fail("Combined deformation offset budget exceeded.")
			return
		var values := PackedVector2Array()
		values.resize(count * keys.size())
		for i in keys.size():
			var offsets := _array(keys[i].value, "deform offsets", MAX_VERTICES)
			if offsets.size() != count:
				_fail("Each deform key must contain one offset pair per mesh vertex.")
				return
			for j in count:
				var offset := _array(offsets[j], "deform offset", 2)
				if offset.size() != 2:
					_fail("Deform offsets must be [dx,dy] pairs.")
					return
				values[i * count + j] = Vector2(_num(offset[0], "deform dx"), _num(offset[1], "deform dy"))
		if not mesh.has("deform_basis"):
			_compile_deform_basis(attachment)
		var result := {"attachment": attachment, "times": times, "values": values, "vertex_count": count}
		result.merge(_easings(keys))
		result.imported_curve = _asset.imported_rig
		deforms.append(result)
	compiled.deform_tracks = deforms

func _compile_deform_basis(attachment_index: int) -> void:
	if _rest_world.is_empty():
		_rest_world.resize(_asset.bone_ids.size())
		for bone in _asset.bone_order:
			var local := transform(_asset.rest, bone * 5)
			var parent: int = _asset.bone_parents[bone]
			_rest_world[bone] = compose(_rest_world[parent], local, _asset.rest[bone * 5 + 2], Vector2(_asset.rest[bone * 5 + 3], _asset.rest[bone * 5 + 4]), _asset.imported_inherit[bone] if _asset.imported_rig else 0) if parent >= 0 else local
	var attachment: Dictionary = _asset.attachments[attachment_index]
	var mesh: Dictionary = attachment.mesh
	var slot_bone: int = _asset.slots[attachment.slot].bone
	if slot_bone < 0 or _rest_world.size() != _asset.bone_order.size():
		_fail("Deform references an invalid rest hierarchy.")
		return
	var rest_attachment: Transform2D = _rest_world[slot_bone] * attachment.transform
	var basis: Dictionary = {}
	for bone in mesh.bones:
		if basis.has(bone):
			continue
		if bone < 0 or not _rest_world[bone].is_finite() or absf(_rest_world[bone].determinant()) == 0.0:
			_fail("Deform influence has a singular rest transform.")
			return
		var conversion: Transform2D = _rest_world[bone].affine_inverse() * rest_attachment
		conversion.origin = Vector2.ZERO
		if not conversion.is_finite():
			_fail("Deform rest conversion is non-finite.")
			return
		basis[bone] = conversion
	mesh.deform_basis = basis

func _compile_constraints(items: Array) -> void:
	var seen: Dictionary = {}
	for c in _asset.imported_ik:
		seen[c.id] = true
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

# Ordered v3 constraints share the legacy IK ID namespace.
func _depends(child: int, ancestor: int) -> bool:
	while child >= 0:
		if child == ancestor:
			return true
		child = _asset.bone_parents[child]
	return false

# Hair, tails and clothes. Bones below one that sways follow its settings unless they have their own.
func _compile_sway(data: Dictionary) -> void:
	var own: Dictionary = {}
	for item in _array(data.get("sway", []), "sway", MAX_BONES):
		var c := _object(item, "sway")
		var bone := _ref(c.get("bone"), "swaying bone", _bone_map)
		if own.has(bone):
			_fail("Duplicate sway.")
			return
		var turn := TAU * 4.5 * pow(0.75 / 4.5, _num(c.get("soft", 0.5), "sway softness", 0, 1))
		var pull := turn * turn
		own[bone] = {"pull": pull, "drag": 2.0 * turn * (0.8 - 0.68 * _num(c.get("bounce", 0.4), "sway bounce", 0, 1)), "fall": pull * _num(c.get("weight", 0), "sway weight", 0, 1), "wind": pull * _num(c.get("wind", 0), "sway wind", -1, 1) * 0.7}
	if own.is_empty() or not _error.is_empty():
		return
	for bone in _asset.bone_order:
		if not own.has(bone) and own.has(_asset.bone_parents[bone]):
			own[bone] = own[_asset.bone_parents[bone]]
		if own.has(bone):
			var spring: Dictionary = own[bone].duplicate()
			spring.bone = bone
			spring.length = _asset.bone_lengths[bone]
			_asset.sway.append(spring)

func _compile_live_constraints(data: Dictionary) -> void:
	var live_ik := _array(data.get("live_ik", []), "live IK constraints", MAX_BONES)
	var transforms := _array(data.get("transform_constraints", []), "transform constraints", MAX_BONES)
	var paths := _array(data.get("path_constraints", []), "path constraints", MAX_BONES)
	if _asset.schema_version < 3 and (not live_ik.is_empty() or not transforms.is_empty() or not paths.is_empty()):
		_fail("Live path/transform constraints require Ply v3.")
		return
	if live_ik.size()+transforms.size() + paths.size() + _asset.constraints.size() > MAX_BONES:
		_fail("Too many constraints.")
		return
	var seen: Dictionary = {}
	for group in [_asset.constraints, _asset.imported_ik]:
		for c in group:
			seen[c.id] = true
	for item in live_ik:
		var c := _object(item,"live IK constraint")
		var id := _id(c.get("id"),"constraint id",seen,seen.size())
		var upper := _ref(c.get("upper"),"upper bone",_bone_map)
		var lower := _ref(c.get("lower"),"lower bone",_bone_map,true)
		var target := _ref(c.get("target"),"target bone",_bone_map)
		var bend := _integer(c.get("bend",1),"bend",-1,1)
		var stretch = c.get("stretch",false)
		if bend==0 or not stretch is bool or upper>=0 and target>=0 and _depends(target,upper) or lower>=0 and _asset.bone_parents[lower]!=upper:
			_fail("Invalid live IK constraint.")
		_asset.live_ik.append({"id":id,"name":_text(c.get("name",id),"constraint name",4096,true),"upper":upper,"lower":lower,"target":target,"bend":bend,"mix":_num(c.get("mix",1),"IK mix",0,1),"stretch":stretch,"max_stretch":_num(c.get("max_stretch",1.5),"maximum stretch",1,4)})
	for item in transforms:
		var c := _object(item, "transform constraint")
		var id := _id(c.get("id"), "constraint id", seen, seen.size())
		var bone := _ref(c.get("bone"), "driven bone", _bone_map)
		var target := _ref(c.get("target"), "target bone", _bone_map)
		if bone >= 0 and target >= 0 and _depends(target, bone):
			_fail("Transform target cannot depend on its driven bone.")
		_asset.transform_constraints.append({"id": id, "name": _text(c.get("name",id),"constraint name",4096,true), "bone": bone, "target":target, "translate_mix": _num(c.get("translate_mix",1),"translation mix",0,1), "rotate_mix": _num(c.get("rotate_mix",1),"rotation mix",0,1), "scale_mix": _num(c.get("scale_mix",0),"scale mix",0,1), "offset":transform(_transform(c.get("offset",{}),"constraint offset"))})
	var total_points := 0
	var total_followers := 0
	for item in paths:
		var c := _object(item,"path constraint")
		var id := _id(c.get("id"),"constraint id",seen,seen.size())
		var controls := _array(c.get("points"),"path points",4096)
		var followers := _array(c.get("followers"),"path followers",4096)
		total_points += controls.size()
		total_followers += followers.size()
		var closed = c.get("closed",false)
		if not closed is bool or controls.size()<4 or (controls.size()-1)%3 != 0 or followers.is_empty() or total_points>4096 or total_followers>4096:
			_fail("Invalid cubic path point/follower count.")
			return
		var anchor_ids := PackedInt32Array()
		var points := PackedVector2Array()
		var weight_offsets:=PackedInt32Array([0])
		var weight_bones:=PackedInt32Array()
		var weight_points:=PackedVector2Array()
		var weight_values:=PackedFloat32Array()
		var driver := _ref(c.get("driver"),"path driver",_bone_map,true)
		for item_point in controls:
			var point := _object(item_point,"path point")
			anchor_ids.append(_ref(point.get("bone"),"point anchor",_bone_map))
			points.append(Vector2(_num(point.get("x"),"point x"),_num(point.get("y"),"point y")))
			var weights:=_array(point.get("weights",[]),"path weights",16)
			var weight_seen:Dictionary={}
			var total:=0.0
			for item_weight in weights:
				var w:=_object(item_weight,"path influence")
				var bone:=_ref(w.get("bone"),"path influence bone",_bone_map)
				var weight:=_num(w.get("weight"),"path influence weight",0,1)
				if weight<=0.0 or weight_seen.has(bone):
					_fail("Invalid or duplicate path influence.")
				weight_seen[bone]=true
				total+=weight
				weight_bones.append(bone)
				weight_points.append(Vector2(_num(w.get("x"),"influence x"),_num(w.get("y"),"influence y")))
				weight_values.append(weight)
			if not weights.is_empty() and absf(total-1.0)>0.002:
				_fail("Path weights must sum to one.")
			weight_offsets.append(weight_bones.size())
		if closed:
			if anchor_ids[0]!=anchor_ids[-1] or points[0]!=points[-1] or weight_offsets[1] != weight_offsets[-1]-weight_offsets[-2]:
				_fail("Closed cubic paths must repeat first point and weights.")
			else:
				for k in weight_offsets[1]:
					var j:=weight_offsets[-2]+k
					if weight_bones[k]!=weight_bones[j] or weight_points[k]!=weight_points[j] or weight_values[k]!=weight_values[j]:
						_fail("Closed cubic path endpoint weights differ.")
		var driven := PackedInt32Array()
		var offsets := PackedVector2Array()
		var driven_set: Dictionary = {}
		for item_follower in followers:
			var f := _object(item_follower,"path follower")
			var bone := _ref(f.get("bone"),"follower bone",_bone_map)
			if driven_set.has(bone):
				_fail("Duplicate path follower.")
			driven_set[bone]=true
			driven.append(bone)
			offsets.append(Vector2(_num(f.get("position"),"follower position"),_num(f.get("rotation_offset",0),"rotation offset")))
			if bone >= 0:
				if driver >= 0 and _depends(driver,bone):
					_fail("Path driver depends on a follower.")
				for anchor in anchor_ids:
					if anchor >= 0 and _depends(anchor,bone):
						_fail("Path anchor depends on a follower.")
				for anchor in weight_bones:
					if anchor >= 0 and _depends(anchor,bone):
						_fail("Path influence depends on a follower.")
		for bone in driven:
			if bone < 0:
				continue
			var parent := _asset.bone_parents[bone]
			while parent >= 0:
				if driven_set.has(parent):
					_fail("Path followers cannot be ancestors of other followers.")
					break
				parent = _asset.bone_parents[parent]
		_asset.path_constraints.append({"id":id,"name":_text(c.get("name",id),"path name",4096,true),"closed":closed,"anchors":anchor_ids,"points":points,"weight_offsets":weight_offsets,"weight_bones":weight_bones,"weight_points":weight_points,"weight_values":weight_values,"driver":driver,"position":_num(c.get("position",0),"path position"),"followers":driven,"offsets":offsets,"translate_mix":_num(c.get("translate_mix",1),"path translate mix",0,1),"rotate_mix":_num(c.get("rotate_mix",1),"path rotate mix",0,1)})

static func _clip_on_segment(a: Vector2,b: Vector2,p: Vector2) -> bool:
	return absf((b-a).cross(p-a))<0.000001 and p.x>=minf(a.x,b.x)-0.000001 and p.x<=maxf(a.x,b.x)+0.000001 and p.y>=minf(a.y,b.y)-0.000001 and p.y<=maxf(a.y,b.y)+0.000001

static func _clip_edges_intersect(a: Vector2,b: Vector2,c: Vector2,d: Vector2) -> bool:
	var ab_c := (b-a).cross(c-a)
	var ab_d := (b-a).cross(d-a)
	var cd_a := (d-c).cross(a-c)
	var cd_b := (d-c).cross(b-c)
	return ((ab_c>0.0)!=(ab_d>0.0) and (cd_a>0.0)!=(cd_b>0.0)) or _clip_on_segment(a,b,c) or _clip_on_segment(a,b,d) or _clip_on_segment(c,d,a) or _clip_on_segment(c,d,b)

func _compile_clipping(data: Dictionary) -> void:
	var items := _array(data.get("clipping",[]),"clipping windows",64)
	if _asset.schema_version<3 and not items.is_empty():
		_fail("Clipping requires Ply v3.")
		return
	var seen: Dictionary={}
	for group in [_asset.constraints,_asset.live_ik,_asset.transform_constraints,_asset.path_constraints,_asset.imported_ik]:
		for c in group:
			seen[c.id]=true
	var max_ears := 0
	for item in items:
		var c := _object(item,"clip window")
		var id := _id(c.get("id"),"clip id",seen,seen.size())
		var bone := _ref(c.get("bone"),"clip anchor",_bone_map)
		var start := _ref(c.get("start_slot"),"clip first slot",_slot_map)
		var end := _ref(c.get("end_slot"),"clip last slot",_slot_map)
		var raw := _array(c.get("polygon"),"polygon",64)
		if raw.size()<3:
			_fail("Clipping requires at least three vertices.")
			return
		var points := PackedVector2Array()
		for item_point in raw:
			var p := _array(item_point,"polygon point",2)
			if p.size()!=2:
				_fail("Invalid polygon point.")
				return
			points.append(Vector2(_num(p[0],"polygon x"),_num(p[1],"polygon y")))
		var n := points.size()
		for i in n:
			if points[i].distance_squared_to(points[(i+1)%n])<0.0001:
				_fail("Duplicate clipping point.")
				return
			for j in range(i+2,n):
				if i==0 and j==n-1:
					continue
				if _clip_edges_intersect(points[i],points[(i+1)%n],points[j],points[(j+1)%n]):
					_fail("Self-intersecting clipping polygon.")
					return
		var triangles := Geometry2D.triangulate_polygon(points)
		if triangles.size() != (n-2)*3:
			_fail("Invalid clipping polygon.")
			return
		max_ears=maxi(max_ears,n-2)
		_asset.clipping.append({"id":id,"name":_text(c.get("name",id),"clip name",4096,true),"bone":bone,"start":start,"end":end,"points":points,"triangles":triangles})
	var tris:=0
	for a in _asset.attachments:
		tris += 2 if a.mesh.is_empty() else a.mesh.triangles.size()/3
	if tris*max_ears*6>1200000:
		_fail("Clipping geometry exceeds the supported work budget.")
