extends SceneTree
## Actual Godot runtime, not a substitute evaluator. Run after editor import.

var failures: Array[String] = []
var checks := 0
var received: Array[String] = []
var loops := 0
var finished := 0
var skipped := 0

func _initialize() -> void:
	call_deferred("_run")

func _check(ok: bool, label: String) -> void:
	checks += 1
	if not ok:
		failures.append(label)
		push_error("FAILED: " + label)

func _near(a: float, b: float, label: String, tolerance: float = 0.005) -> void:
	_check(absf(a - b) <= tolerance, "%s: got %s expected %s" % [label, a, b])

func _vector(a: Vector2, b: Vector2, label: String, tolerance: float = 0.005) -> void:
	_check(a.distance_to(b) <= tolerance, "%s: got %s expected %s" % [label, a, b])

func _t(x: float = 0, y: float = 0, r: float = 0, sx: float = 1, sy: float = 1) -> Dictionary:
	return {"x": x, "y": y, "rotation": r, "scale_x": sx, "scale_y": sy}

func _key(time: float, value: float, interpolation: String = "linear", curve: Array = [0.25, 0.1, 0.25, 1.0]) -> Dictionary:
	return {"time": time, "value": value, "interpolation": interpolation, "curve": curve}

func _attachment(id: String, slot: String, mesh: Variant = null) -> Dictionary:
	return {"id": id, "name": id, "slot": slot, "texture": "textures/arm_upper.png", "width": 82, "height": 32, "transform": _t(2, 3), "mesh": mesh}

func _doc() -> Dictionary:
	var verts := [
		{"x": 0, "y": 0, "u": 0, "v": 0, "weights": []},
		{"x": 10, "y": 0, "u": 1, "v": 0, "weights": [{"bone": "root", "weight": 0.25, "x": 1, "y": 2}, {"bone": "child", "weight": 0.75, "x": 3, "y": 4}]},
		{"x": 0, "y": 10, "u": 0, "v": 1, "weights": [{"bone": "child", "weight": 1.0, "x": 0, "y": 5}]}
	]
	return {
		"schema": "ply.runtime", "version": 1, "canvas": {"width": 100, "height": 100},
		"bones": [
			{"id": "root", "name": "Root", "parent": null, "rest": _t(10, 20), "length": 10},
			{"id": "child", "name": "Child", "parent": "root", "rest": _t(10, 0), "length": 10}
		],
		"slots": [
			{"id": "slot", "name": "Slot", "bone": "child", "attachment": "quad", "visible": true, "color": [1, 1, 1, 1]},
			{"id": "other_slot", "name": "Other", "bone": "root", "attachment": null, "visible": false}
		],
		"attachments": [
			_attachment("quad", "slot"), _attachment("mesh", "slot", {"vertices": verts, "triangles": [0, 1, 2]}), _attachment("other", "other_slot")
		],
		"skins": [{"id": "mesh_skin", "name": "Mesh skin", "slots": {"slot": "mesh"}}],
		"default_skin": null,
		"animations": [
			{"id": "motion", "name": "Motion", "duration": 1.0, "loop": true,
			 "tracks": [
				{"bone": "root", "property": "x", "keys": [_key(0.2, 20, "step"), _key(0.6, 40), _key(0.8, 60)]},
				{"bone": "root", "property": "rotation", "keys": [_key(0, 0), _key(1, TAU)]},
				{"bone": "root", "property": "y", "keys": [_key(0, 0, "bezier"), _key(1, 100)]}
			 ],
			 "events": [{"time": 0.0, "name": "start", "value": ""}, {"time": 0.25, "name": "quarter", "value": "a"}, {"time": 0.5, "name": "half", "value": "b"}, {"time": 1.0, "name": "end", "value": ""}]
			},
			{"id": "other", "name": "Other", "duration": 1.0, "loop": false, "tracks": [{"bone": "root", "property": "x", "keys": [_key(0, 100)]}], "events": []},
			{"id": "scale", "name": "Scale", "duration": 1.0, "loop": false, "tracks": [{"bone": "child", "property": "scale_x", "keys": [_key(0, -1), _key(1, 1)]}], "events": []}
		],
		"constraints": []
	}

func _player(data: PlyAsset) -> PlyPlayer:
	var player := PlyPlayer.new()
	player.asset = data
	player.update_mode = PlyPlayer.UpdateMode.MANUAL
	root.add_child(player)
	return player

func _invalid(doc: Dictionary, label: String) -> void:
	var result := PlyCompiler.new().compile(doc, "res://demo/assets")
	_check(not result.ok and not result.error.is_empty(), label + " rejected")

func _run() -> void:
	var imported := load("res://demo/assets/courier.plyanim") as PlyAsset
	_check(imported != null, "actual .plyanim imported as PlyAsset")
	if imported == null:
		quit(1)
		return
	_check(imported.bone_ids.size() == 16 and imported.slots.size() == 13 and imported.animations.size() == 3, "compiled demo counts")
	_check(load("res://demo/assets/courier.plyanim") == imported, "Godot resource cache shares an asset")
	_check(imported.attachments[0].texture is Texture2D and imported.attachments[0].texture.resource_path.begins_with("res://"), "external texture resource dependency")
	var demo := _player(imported)
	_check(not demo.is_processing() and not demo.is_physics_processing(), "idle player schedules no frame callbacks")
	_check(demo.play("wave", false), "play imported animation by ID")
	demo.seek(0.35)
	var elbow := demo.bone_transform("forearm_r")
	var tip := elbow * Vector2(52, 0)
	_vector(tip, demo.bone_transform("hand_target").origin, "imported two-bone IK reaches animated target", 0.03)
	var ribbon := demo.mesh_points("scarf_base")
	_check(ribbon.size() == 14 and ribbon[0].is_finite(), "weighted mesh deforms imported rig")
	_check(demo.set_skin("violet") and demo.slot_attachment("helmet") == "helmet_violet", "imported skin selection")
	demo.queue_free()

	var document := _doc()
	var compiler := PlyCompiler.new()
	var result := compiler.compile(document, "res://demo/assets")
	_check(result.ok, "independent numeric fixture compiles: " + str(result.get("error", "")))
	if not result.ok:
		quit(1)
		return
	var asset: PlyAsset = result.asset
	var p := _player(asset)
	_vector(p.bone_transform("root").origin, Vector2(10, 20), "root rest position")
	_vector(p.bone_transform("child").origin, Vector2(20, 20), "parent-child FK")
	var points := p.mesh_points("mesh")
	_vector(points[0], Vector2(22, 23), "mixed mesh unweighted vertex transform")
	_vector(points[1], Vector2(20, 23.5), "weighted mesh sum of bone-local positions")
	_vector(points[2], Vector2(20, 25), "single-bone weighted vertex")
	_check(p.set_skin("mesh_skin") and p.slot_attachment("slot") == "mesh", "skin override")
	_check(not p.set_attachment("slot", "other"), "forbid wrong-slot attachment")
	_check(p.set_attachment("slot", "") and p.slot_attachment("slot").is_empty(), "explicit hide attachment")
	_check(p.clear_attachment_override("slot") and p.slot_attachment("slot") == "mesh", "clear attachment restores skin")
	_check(p.set_skin("") and p.slot_attachment("slot") == "quad", "base skin fallback")
	_check(p.set_slot_visible("slot", false) and p.set_slot_color("slot", Color(0.4, 0.5, 0.6, 0.7)), "runtime slot operations")
	_check(p.set_slot_visible("slot", true), "slot restore")
	p.animation_event.connect(func(_id: String, name: String, value: String, _time: float): received.append(name + ":" + value))
	p.animation_looped.connect(func(_id: String, n: int): loops += n)
	p.animation_finished.connect(func(_id: String): finished += 1)
	p.events_skipped.connect(func(_id: String, n: int): skipped += n)
	_check(p.play("Motion"), "play by name")
	_near(p.bone_transform("root").origin.x, 20.0, "first key held before its time")
	_check(received.is_empty(), "initial play does not fire an uncrossed time-zero marker")
	p.seek(0.4)
	_near(p.bone_transform("root").origin.x, 20.0, "left key step interpolation")
	p.seek(0.7)
	_near(p.bone_transform("root").origin.x, 50.0, "linear interpolation")
	p.seek(0.25)
	_vector(p.bone_transform("root").x, Vector2(0, 1), "scalar rotation supports full authored turn")
	p.seek(0.5)
	_near(p.bone_transform("root").origin.y, 80.24, "Bezier time inversion", 0.02)
	p.seek(1.0)
	_near(p.bone_transform("root").origin.x, 60, "endpoint exact on looping clip")
	p.seek(0.0)
	received.clear()
	p.advance(0.55)
	_check(received == ["quarter:a", "half:b"], "forward events ordered exactly once")
	p.advance(0.6)
	_check(received == ["quarter:a", "half:b", "end:", "start:"], "loop boundary events end then zero")
	_near(p.position_seconds(), 0.15, "loop modulo")
	_check(loops == 1, "loop signal")
	p.pause()
	var old := p.position_seconds()
	p.advance(0.5)
	_near(p.position_seconds(), old, "pause stops advance")
	_check(not p.is_processing() and not p.is_physics_processing(), "paused player has no callbacks")
	p.resume()
	p.speed_scale = 2.0
	p.advance(0.1)
	_near(p.position_seconds(), old + 0.2, "manual speed scale")
	p.speed_scale = 1.0
	p.seek(0.6)
	_check(p.play("other", false, 0.2), "crossfade starts")
	_near(p.bone_transform("root").origin.x, 40, "crossfade preserves starting pose")
	p.advance(0.1)
	_near(p.bone_transform("root").origin.x, 70, "crossfade midpoint")
	p.advance(0.1)
	_near(p.bone_transform("root").origin.x, 100, "crossfade end")
	p.advance(2.0)
	_check(finished == 1 and not p.is_playing(), "non-loop ends once")
	p.advance(1.0)
	_check(finished == 1, "finished signal not repeated")
	p.play("scale")
	p.seek(0.5)
	_near(p.bone_transform("child").x.length(), 0.0001, "scale interpolates through safe epsilon", 0.000001)
	p.stop()
	_vector(p.bone_transform("child").origin, Vector2(20, 20), "stop restores rest")
	p.update_mode = PlyPlayer.UpdateMode.IDLE
	p.play("motion")
	_check(p.is_processing() and not p.is_physics_processing(), "playing idle mode callback enabled")
	p.speed_scale = 0.0
	_check(not p.is_processing(), "zero speed schedules no frames")
	p.speed_scale = 1.0
	p.update_mode = PlyPlayer.UpdateMode.PHYSICS
	_check(not p.is_processing() and p.is_physics_processing(), "physics mode callback enabled")
	p.pause()
	_check(not p.is_physics_processing(), "pause disables physics callback")
	p.update_mode = PlyPlayer.UpdateMode.MANUAL
	p.play("motion")
	received.clear()
	p.advance(5000)
	_check(skipped > 0 and received.size() <= PlyPlayer.MAX_EVENTS_PER_ADVANCE, "large delta uses bounded event budget")
	p.queue_free()

	var bad := document.duplicate(true)
	bad.version = 99
	_invalid(bad, "unknown version")
	bad = document.duplicate(true)
	bad.bones[1].id = "root"
	_invalid(bad, "duplicate bone ID")
	bad = document.duplicate(true)
	bad.bones[0].parent = "child"
	_invalid(bad, "parent cycle")
	bad = document.duplicate(true)
	bad.slots[0].attachment = "other"
	_invalid(bad, "cross-slot attachment")
	bad = document.duplicate(true)
	bad.attachments[0].texture = "../secret.png"
	_invalid(bad, "path traversal")
	bad = document.duplicate(true)
	bad.attachments[0].texture = "/etc/passwd.png"
	_invalid(bad, "absolute path")
	bad = document.duplicate(true)
	bad.attachments[0].texture = "res://outside.png"
	_invalid(bad, "absolute res path")
	bad = document.duplicate(true)
	bad.attachments[0].texture = "textures/not-present.png"
	_invalid(bad, "missing texture")
	bad = document.duplicate(true)
	bad.attachments[1].mesh.vertices[1].weights[0].weight = 0.9
	_invalid(bad, "bad mesh weight sum")
	bad = document.duplicate(true)
	bad.attachments[1].mesh.triangles[0] = 50
	_invalid(bad, "invalid triangle index")
	bad = document.duplicate(true)
	bad.animations[0].tracks[0].keys[1].time = 0.1
	_invalid(bad, "nonascending keys")
	bad = document.duplicate(true)
	bad.bones[0].rest.x = NAN
	_invalid(bad, "nonfinite transform")
	bad = document.duplicate(true)
	bad.animations[0].tracks[0].keys[0].curve = [-1, 0, 1, 1]
	_invalid(bad, "invalid Bezier")
	bad = document.duplicate(true)
	bad.constraints = [{"id": "bad", "name": "Bad", "upper": "root", "lower": "child", "target": "child", "mix": 1, "bend": 1}]
	_invalid(bad, "IK target cycle")
	_check(compiler.compile(document, "res://demo/assets").ok, "compiler instance reusable")

	# Runtime update-only benchmark, no graphics timing claim.
	var players: Array[PlyPlayer] = []
	for _i in 80:
		var v := _player(imported)
		v.play("idle")
		players.append(v)
	var start := Time.get_ticks_usec()
	for _frame in 120:
		for v in players:
			v.advance(1.0 / 60.0)
	var elapsed := float(Time.get_ticks_usec() - start) / 1000.0
	print("Ply update benchmark: 80 rigs × 120 frames = %.1f ms total (%.3f ms per simulated frame; excludes GPU draws)" % [elapsed, elapsed / 120.0])
	for v in players:
		v.queue_free()
	print("Ply runtime: %d checks, %d failed." % [checks, failures.size()])
	quit(0 if failures.is_empty() else 1)
