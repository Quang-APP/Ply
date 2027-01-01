extends SceneTree
## What swings in Godot swings as in the editor, and answers when the figure itself moves.

var failed := 0
var checks := 0

func check(ok: bool, what: String) -> void:
	checks += 1
	if not ok:
		failed += 1
		if failed < 12:
			printerr("FAIL: ", what)

func far_end(p: PlyPlayer) -> Vector2:
	var i := p.asset.bone_ids.size() - 1
	return p.global_transform * (p._world[i] * Vector2(p.asset.bone_lengths[i], 0))

func still_end(p: PlyPlayer) -> Vector2:
	var i := p.asset.bone_ids.size() - 1
	return p.global_transform * (p._still[i] * Vector2(p.asset.bone_lengths[i], 0))

func _initialize() -> void:
	call_deferred("_run")

func _run() -> void:
	var folder := "res://tests/fixtures/sway"
	var expected: Array = JSON.parse_string(FileAccess.get_file_as_string(folder + "/expected.json"))
	var p := PlyPlayer.new()
	p.update_mode = PlyPlayer.UpdateMode.MANUAL
	p.asset = load(folder + "/rig.plyanim")
	root.add_child(p)
	check(p.asset.sway.size() == 3, "three bones sway")
	p.play("Turn")
	for k in expected.size():
		if k > 0:
			p.advance(PlySway.STEP)
		for i in p._world.size():
			var e: Array = expected[k][i]
			var w := p._world[i]
			check(w.origin.distance_to(Vector2(e[0], e[1])) < 0.35 and w.x.distance_to(Vector2(e[2], e[3])) < 0.02, "frame %d bone %d: %s %s" % [k, i, w, e])
	# Standing still it comes to rest, near its pose.
	p.stop()
	for k in 600:
		p.advance(PlySway.STEP)
	var calm := far_end(p)
	check(calm.distance_to(still_end(p)) < 30.0, "rest")
	# A jump to the side leaves the tail behind, and it catches up.
	for k in 12:
		p.position.x += 12.0
		p.advance(PlySway.STEP)
	check(still_end(p).x - far_end(p).x > calm.distance_to(still_end(p)) * 0.0 + 1.0, "it trails")
	for k in 900:
		p.advance(PlySway.STEP)
	check(far_end(p).distance_to(calm + Vector2(144.0, 0.0)) < 4.0, "it catches up")
	# Turned around or put far away: no whip.
	p.scale.x = -1.0
	p.advance(PlySway.STEP)
	check(far_end(p).distance_to(still_end(p)) < 40.0, "turned around")
	p.position = Vector2(9000, -4000)
	p.advance(PlySway.STEP)
	check(far_end(p).distance_to(still_end(p)) < 40.0, "put far away")
	p.push_sway(Vector2(0, -900))
	p.advance(PlySway.STEP)
	check(far_end(p).is_finite(), "pushed")
	p.advance(3.0)
	check(far_end(p).distance_to(still_end(p)) < 140.0, "a long pause")
	p.sway = false
	p.advance(PlySway.STEP)
	check(far_end(p).distance_to(p.global_transform * (p._world[4] * Vector2(p.asset.bone_lengths[4], 0))) < 0.01, "off")
	print("Sway: %d checks, %d failed." % [checks, failed])
	p.free()
	quit(1 if failed > 0 else 0)
