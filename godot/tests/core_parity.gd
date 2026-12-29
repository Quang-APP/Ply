extends SceneTree
## Cross-runtime test: the actual Rust editor exporter and its independently sampled poses.

func _initialize() -> void:
	call_deferred("_run")

func _run() -> void:
	var asset := load("res://tests/fixtures/core_export/rig.plyanim") as PlyAsset
	if asset == null:
		push_error("Actual Rust export could not be imported.")
		quit(1)
		return
	var json := JSON.new()
	if json.parse(FileAccess.get_file_as_string("res://tests/fixtures/core_export/expected-poses.json")) != OK:
		push_error("Cannot read Rust reference pose samples.")
		quit(1)
		return
	var samples: Array = json.data
	var player := PlyPlayer.new()
	player.asset = asset
	player.update_mode = PlyPlayer.UpdateMode.MANUAL
	root.add_child(player)
	var bone_checks := 0
	var point_checks := 0
	var max_bone := 0.0
	var max_point := 0.0
	var failures := 0
	for sample in samples:
		if not player.play(sample.animation, false) or not player.seek(sample.time):
			push_error("Cannot sample actual Rust animation " + str(sample.animation))
			failures += 1
			continue
		for id in sample.bones:
			var t := player.bone_transform(id)
			var got := [t.x.x, t.x.y, t.y.x, t.y.y, t.origin.x, t.origin.y]
			var expected: Array = sample.bones[id]
			for i in 6:
				var distance := absf(float(got[i]) - float(expected[i]))
				max_bone = maxf(max_bone, distance)
				bone_checks += 1
				# The Rust reference uses f32; Godot's analytic acos intermediates are
				# double. At near-straight IK joints, allow 1/100 pixel translation.
				var tolerance := 0.01 if i >= 4 else 0.0001
				if distance > tolerance:
					failures += 1
					push_error("%s at %s bone %s component %d got %.7f expected %.7f" % [sample.animation, sample.time, id, i, got[i], expected[i]])
		for id in sample.attachments:
			var points := player.attachment_points(id)
			var expected: Array = sample.attachments[id]
			if points.size() != expected.size():
				failures += 1
				push_error("Vertex count differs for " + id)
				continue
			for i in points.size():
				var ref := Vector2(expected[i][0], expected[i][1])
				var distance := points[i].distance_to(ref)
				max_point = maxf(max_point, distance)
				point_checks += 1
				if distance > 0.01:
					failures += 1
					push_error("%s at %s attachment %s vertex %d got %s expected %s" % [sample.animation, sample.time, id, i, points[i], ref])
	player.queue_free()
	print("Rust → Godot parity: %d poses, %d bone components, %d attachment vertices; max matrix/translation error %.8f, max vertex error %.8f px, %d failed." % [samples.size(), bone_checks, point_checks, max_bone, max_point, failures])
	quit(0 if failures == 0 else 1)
