extends SceneTree
## Real export parity and direct runtime interruption tests.
var checks := 0
var failures := 0
var max_distance := 0.0
func _initialize() -> void:
	call_deferred("_run")
func expect(value: bool, message: String) -> void:
	checks += 1
	if not value:
		failures += 1
		push_error(message)
func close(got: float, expected: float, message: String, tolerance: float = 0.0002) -> void:
	var d := absf(got-expected)
	max_distance = maxf(max_distance,d)
	expect(d <= tolerance,"%s got %.7f expected %.7f" % [message,got,expected])
func matrix_close(a: Transform2D,b: Transform2D,message:String) -> void:
	close(a.x.x,b.x.x,message)
	close(a.x.y,b.x.y,message)
	close(a.y.x,b.y.x,message)
	close(a.y.y,b.y.y,message)
	close(a.origin.x,b.origin.x,message)
	close(a.origin.y,b.origin.y,message)
func color_close(a: Color,b: Color,message:String) -> void:
	close(a.r,b.r,message)
	close(a.g,b.g,message)
	close(a.b,b.b,message)
	close(a.a,b.a,message)
func points_close(a: PackedVector2Array,b: PackedVector2Array,message:String) -> void:
	expect(a.size()==b.size(),message+" count")
	for i in mini(a.size(),b.size()):
		close(a[i].x,b[i].x,message)
		close(a[i].y,b[i].y,message)
func _run() -> void:
	var asset := load("res://tests/fixtures/mix_v3/rig.plyanim") as PlyAsset
	expect(asset != null,"imported exact Rust composition")
	if asset == null:
		quit(1)
		return
	var samples: Array = JSON.parse_string(FileAccess.get_file_as_string("res://tests/fixtures/mix_v3/expected.json"))
	var player := PlyPlayer.new()
	player.asset = asset
	player.update_mode = PlyPlayer.UpdateMode.MANUAL
	root.add_child(player)
	for sample in samples:
		expect(player.play_mix(sample.mix,false),"play mix")
		expect(player.seek(sample.time),"seek mix")
		for id in sample.bones:
			var matrix := player.bone_transform(id)
			var got := [matrix.x.x,matrix.x.y,matrix.y.x,matrix.y.y,matrix.origin.x,matrix.origin.y]
			for i in 6:
				close(got[i],sample.bones[id][i],sample.mix+" bone "+id)
		for slot in sample.slots:
			expect(player.slot_visible(slot.id)==slot.visible,"visibility "+slot.id)
			expect(player.slot_attachment(slot.id)==slot.attachment,"attachment "+slot.id)
			var c := player.slot_color(slot.id)
			color_close(c,Color(slot.color[0],slot.color[1],slot.color[2],slot.color[3]),"slot color")
		expect(Array(player.draw_order())==sample.order,"draw order")
		var verts := player.mesh_points("base")
		expect(verts.size()==sample.vertices.size(),"mesh count")
		for i in verts.size():
			close(verts[i].x,sample.vertices[i][0],"mesh x")
			close(verts[i].y,sample.vertices[i][1],"mesh y")
	# Instance-specific directional input reaches an exact source point, then
	# blend weight zero restores setup; the imported resource is unmodified.
	expect(player.play_mix("direction",false),"play direction")
	expect(player.set_mix_direction(0,Vector2(1,0)),"set direction")
	expect(player.seek(1.0),"seek direction")
	var arm := player.bone_transform("arm")
	var c := player.slot_color("shirt")
	expect(player.set_mix_layer_weight(0,0.0),"set mix weight zero")
	close(player.bone_transform("arm").origin.x,2.0,"weight zero rest")
	expect(player.set_mix_layer_weight(0,1.0),"restore weight")
	matrix_close(player.bone_transform("arm"),arm,"weight restore")
	expect(player.play("overlay",false),"overlay direct")
	player.seek(2.0)
	matrix_close(player.bone_transform("arm"),arm,"exact directional sample")
	color_close(player.slot_color("shirt"),c,"exact directional tint")
	# Actual crossfade interrupt: capture displayed state at partial transition.
	player.play_mix("mix",false)
	player.seek(0.85)
	var old_arm := player.bone_transform("arm")
	var old_color := player.slot_color("shirt")
	var old_mesh := player.mesh_points("base")
	var old_att := player.slot_attachment("shirt")
	var old_visible := player.slot_visible("shirt")
	player.play("overlay",false,0.5)
	matrix_close(player.bone_transform("arm"),old_arm,"transition starts current pose")
	color_close(player.slot_color("shirt"),old_color,"transition starts current tint")
	points_close(player.mesh_points("base"),old_mesh,"transition starts current deform")
	expect(player.slot_attachment("shirt")==old_att,"transition starts current attachment")
	expect(player.slot_visible("shirt")==old_visible,"transition starts current visibility")
	player.advance(0.2)
	var partial_arm := player.bone_transform("arm")
	var partial_color := player.slot_color("shirt")
	var partial_mesh := player.mesh_points("base")
	player.play_mix("direction",false,0.7)
	matrix_close(player.bone_transform("arm"),partial_arm,"interrupt bone continuity")
	color_close(player.slot_color("shirt"),partial_color,"interrupt tint continuity")
	points_close(player.mesh_points("base"),partial_mesh,"interrupt deform continuity")
	player.advance(0.7)
	var direct := PlyPlayer.new()
	direct.asset = asset
	direct.update_mode = PlyPlayer.UpdateMode.MANUAL
	root.add_child(direct)
	direct.play_mix("direction",false)
	direct.seek(0.7)
	matrix_close(player.bone_transform("arm"),direct.bone_transform("arm"),"transition target bone")
	color_close(player.slot_color("shirt"),direct.slot_color("shirt"),"transition target tint")
	points_close(player.mesh_points("base"),direct.mesh_points("base"),"transition target deformation")
	# Skin combinations and independent player runtime override state.
	player.stop()
	expect(player.select_skin_set("style"),"skin set")
	expect(player.slot_attachment("shirt")=="green" and player.slot_attachment("hat")=="hat1","ordered skin/default")
	expect(player.set_skin("shirt-r"),"single skin")
	expect(player.slot_attachment("shirt")=="red" and player.slot_attachment("hat")=="hat0","single skin old semantics")
	expect(direct.select_skin_set("style"),"other player skin set unaffected")
	# Marker times on normalized phase clocks; every active layer, no initial event.
	var marks: Array = []
	player.mix_event.connect(func(_mix: String,layer: int,_clip: String,name: String,_v: String,_time:float): marks.append([layer,name]))
	player.play_mix("mix",true)
	player.advance(0.7)
	expect(marks==[[0,"step"],[1,"action"]],"layer events at first interval")
	player.pause()
	player.advance(0.5)
	expect(marks.size()==2,"paused no events")
	player.resume()
	player.advance(1.0)
	expect(marks==[[0,"step"],[1,"action"],[2,"aim"]],"additive layer marker")
	player.advance(1.0)
	expect(marks==[[0,"step"],[1,"action"],[2,"aim"],[0,"step"],[1,"action"]],"outer loop marker order")
	player.play_mix("direction",false)
	marks.clear()
	player.set_mix_direction(0,Vector2(1,0))
	player.advance(0.7)
	expect(marks==[[0,"action"]],"dominant directional event")
	player.seek(0.2,false)
	expect(marks.size()==1,"backward scrub silent")
	player.seek(0.7,true)
	expect(marks==[[0,"action"],[0,"action"]],"explicit forward seek emits")
	# Invalid v3 input fails cleanly, older schemas reject v3 fields.
	var raw: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://tests/fixtures/mix_v3/rig.plyanim"))
	raw.version = 2
	expect(not PlyCompiler.new().compile(raw,"res://tests/fixtures/mix_v3").ok,"v2 rejects mix")
	raw.version = 3
	raw.mixes[0].layers[0].source.animation = "missing"
	expect(not PlyCompiler.new().compile(raw,"res://tests/fixtures/mix_v3").ok,"missing clip rejected")
	player.queue_free()
	direct.queue_free()
	print("Mix v3 checks: %d, failures: %d, max difference %.8f" % [checks,failures,max_distance])
	quit(1 if failures > 0 else 0)
