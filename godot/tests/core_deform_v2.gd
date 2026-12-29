extends SceneTree
## Real Rust-exported v2 weighted/unweighted deform samples vs native Godot Resource.
func _initialize() -> void:
	call_deferred("run")
func run() -> void:
	var asset := load("res://tests/fixtures/core_deform_v2/rig.plyanim") as PlyAsset
	if asset == null or asset.schema_version != 2:
		push_error("Rust v2 deform fixture was not imported.");quit(1);return
	var samples: Array = JSON.parse_string(FileAccess.get_file_as_string("res://tests/fixtures/core_deform_v2/expected-deform.json"))
	var p:=PlyPlayer.new();p.asset=asset;p.update_mode=PlyPlayer.UpdateMode.MANUAL;root.add_child(p);p.play(asset.animation_ids[0]);p.pause()
	var failed:=0
	var count:=0
	var worst:=0.0
	for s in samples:
		p.seek(s.time)
		for draw in s.draw:
			var mesh := p.mesh_points(draw.attachment)
			var corners := p.attachment_points(draw.attachment)
			if mesh.size()!=draw.positions.size() or mesh!=corners or p.slot_attachment(draw.slot)!=draw.attachment:
				failed+=1;push_error("Rust deform attachment/mesh mismatch at %s" % s.time);continue
			for i in mesh.size():
				var error:=mesh[i].distance_to(Vector2(draw.positions[i][0],draw.positions[i][1]));worst=maxf(worst,error);count+=1
				if error>0.005:
					failed+=1;push_error("Rust deform mismatch %.5fs vertex %d: %.8f px" % [s.time,i,error])
	print("Rust v2 deform → Godot: %d samples, %d vertices, max error %.8f px, %d failed." % [samples.size(),count,worst,failed])
	quit(0 if failed==0 else 1)
