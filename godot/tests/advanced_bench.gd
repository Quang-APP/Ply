extends SceneTree
## Optional CPU-only playback benchmark; no GPU draw cost or universal FPS claim.
func _initialize() -> void:
	call_deferred("run")
func bench(asset: PlyAsset, label: String) -> void:
	var players: Array[PlyPlayer] = []
	for i in 80:
		var p:=PlyPlayer.new();p.asset=asset;p.update_mode=PlyPlayer.UpdateMode.MANUAL;root.add_child(p);p.play(asset.animation_ids[0]);players.append(p)
	for i in 10:
		for p in players:p.advance(1.0/60)
	var start:=Time.get_ticks_usec()
	for i in 120:
		for p in players:p.advance(1.0/60)
	var elapsed:=(Time.get_ticks_usec()-start)/1000.0
	print("%s: 80 rigs x 120 sampled frames = %.2f ms; %.3f ms/update frame" % [label,elapsed,elapsed/120])
	for p in players:root.remove_child(p);p.free()
func run() -> void:
	var v2 := load("res://tests/fixtures/advanced/rig.plyanim") as PlyAsset
	var raw: Dictionary=JSON.parse_string(FileAccess.get_file_as_string("res://tests/fixtures/advanced/rig.plyanim"))
	raw.version=1
	for a in raw.animations:
		for field in ["visibility_tracks","color_tracks","attachment_tracks","draw_order_keys","deform_tracks"]:a.erase(field)
	var compiled:=PlyCompiler.new().compile(raw,"res://tests/fixtures/advanced")
	if not compiled.ok or v2==null:quit(1);return
	for i in 3:
		if i%2==0:bench(compiled.asset,"Same rig v1");bench(v2,"Same rig v2")
		else:bench(v2,"Same rig v2");bench(compiled.asset,"Same rig v1")
	quit()
