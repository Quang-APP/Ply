extends SceneTree
## Independent original v2 schema + reference math fixture, real imported Godot Resource.
var failures: Array[String] = []
var checks := 0
var events: Array[String] = []
func _initialize() -> void:
	call_deferred("_run")
func check(ok: bool, label: String) -> void:
	checks += 1
	if not ok:
		failures.append(label)
		push_error("FAILED: " + label)
func vector_check(a: Vector2, b: Array, label: String) -> void:
	check(a.distance_to(Vector2(b[0], b[1])) < 0.005, "%s: %s != %s" % [label,a,b])
func matrix_check(a: Transform2D, b: Array, label: String) -> void:
	vector_check(a.x,b.slice(0,2),label+" x")
	vector_check(a.y,b.slice(2,4),label+" y")
	vector_check(a.origin,b.slice(4,6),label+" origin")
func player(asset: PlyAsset) -> PlyPlayer:
	var p := PlyPlayer.new()
	p.asset = asset
	p.update_mode = PlyPlayer.UpdateMode.MANUAL
	root.add_child(p)
	return p
func invalid(doc: Dictionary, label: String) -> void:
	var result := PlyCompiler.new().compile(doc, "res://tests/fixtures/advanced")
	check(not result.ok and not result.error.is_empty(),label+" rejected")
func _run() -> void:
	var asset := load("res://tests/fixtures/advanced/rig.plyanim") as PlyAsset
	check(asset != null and asset.schema_version == 2,"v2 actual importer/resource")
	if asset == null:
		quit(1)
		return
	var gold: Array = JSON.parse_string(FileAccess.get_file_as_string("res://tests/fixtures/advanced/expected.json"))
	var not_ready := PlyPlayer.new();not_ready.asset=asset
	check(not not_ready.set_slot_visible("front",false) and not not_ready.set_attachment("back","red"),"pre-tree slot mutation rejected safely")
	check(not_ready.slot_attachment("back").is_empty() and not_ready.mesh_points("mesh").is_empty(),"pre-tree queries return empty safely")
	not_ready.free()
	var p := player(asset)
	check(p.slot_attachment("back") == "green","default skin before animation")
	check(p.play("advanced"), "play advanced")
	p.pause()
	for row in gold:
		var t: float = row.time
		check(p.seek(t),"seek %.2f" % t)
		for bone in row.world:
			matrix_check(p.bone_transform(bone),row.world[bone],"bone %s at %.2f" % [bone,t])
		var points := p.mesh_points("mesh")
		check(points.size()==row.mesh.size(),"mesh count")
		for i in mini(points.size(),row.mesh.size()):
			vector_check(points[i],row.mesh[i],"mesh %d at %.2f" % [i,t])
		var c := p.slot_color("back")
		check(absf(c.r-row.color[0])<0.0001 and absf(c.g-row.color[1])<0.0001 and absf(c.b-row.color[2])<0.0001 and absf(c.a-row.color[3])<0.0001,"color %.2f" % t)
		check(p.slot_visible("front")==row.visible,"visibility %.2f" % t)
		check(p.slot_attachment("back")==("" if row.attachment==null else row.attachment),"attachment %.2f" % t)
		check(p.draw_order()==PackedStringArray(row.order),"draw order %.2f" % t)
	check(p.seek(.5),"seek .5")
	p.set_skin("")
	check(p.slot_attachment("back")=="green","animated attachment overrides base after skin switch")
	p.set_skin("alternate")
	check(p.set_attachment("back","red"),"instance attachment override")
	check(p.set_slot_color("back",Color(1,0,1,1)),"instance color override")
	check(p.set_slot_visible("front",true),"instance visibility override")
	p.seek(.75)
	check(p.slot_attachment("back")=="red" and p.slot_color("back")==Color(1,0,1,1) and p.slot_visible("front"),"manual overrides persist during sample")
	p.clear_attachment_override("back")
	p.clear_slot_color_override("back")
	p.clear_slot_visibility_override("front")
	check(p.slot_attachment("back")=="green" and absf(p.slot_color("back").g-.75)<.001 and p.slot_visible("front"),"clearing overrides resumes authored channels")
	var p2 := player(asset)
	check(p2.slot_attachment("back")=="green" and p2.slot_color("back")==Color.WHITE,"shared asset instance isolation")
	p2.play("advanced");p2.pause();p2.seek(.25)
	check(p2.slot_attachment("back")=="red" and p.slot_attachment("back")=="green","independent playback time")
	p.animation_event.connect(func(_id: String, name: String, _value: String, _time: float) -> void: events.append(name))
	p.play("advanced"); p.advance(.75); p.advance(.5)
	check(events==["half","end","begin"],"events crossing a loop")
	check(absf(p.position_seconds()-.25)<.00001,"loop position")
	var held := p.mesh_points("mesh")
	p.stop(false)
	check(p.mesh_points("mesh")==held,"stop without reset holds deform")
	p.play("rest",false);p.pause()
	check(p.slot_attachment("back")=="green" and p.slot_color("back")==Color.WHITE and p.slot_visible("front"),"unkeyed animation restores authored defaults")
	check(p.draw_order()==PackedStringArray(["back","front","cloth"]),"draw order resets")
	check(p.mesh_points("mesh")[0].distance_to(held[0])>0.01,"deform resets in unkeyed animation")
	var doc: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://tests/fixtures/advanced/rig.plyanim"))
	var bad := doc.duplicate(true);bad.version=1;invalid(bad,"v1 advanced data")
	bad=doc.duplicate(true);bad.animations[0].visibility_tracks.append(bad.animations[0].visibility_tracks[0]);invalid(bad,"duplicate visibility track")
	bad=doc.duplicate(true);bad.animations[0].attachment_tracks[0].keys[0].value="blue";invalid(bad,"attachment from wrong slot")
	bad=doc.duplicate(true);bad.animations[0].attachment_tracks[0].keys[0].erase("value");invalid(bad,"missing attachment value (not null)")
	bad=doc.duplicate(true);bad.animations[0].color_tracks[0].keys[0].value=[1,1,1];invalid(bad,"bad color length")
	bad=doc.duplicate(true);bad.animations[0].visibility_tracks[0].keys[0].value=1;invalid(bad,"nonboolean visibility")
	bad=doc.duplicate(true);bad.animations[0].color_tracks[0].keys[0].curve=[1,2,1,0];invalid(bad,"invalid bezier control")
	bad=doc.duplicate(true);bad.animations[0].draw_order_keys[0].value=["front","front","cloth"];invalid(bad,"duplicate slot order")
	bad=doc.duplicate(true);bad.animations[0].draw_order_keys[0].value=["front","cloth"];invalid(bad,"incomplete slot order")
	bad=doc.duplicate(true);bad.animations[0].draw_order_keys[1].time=.1;invalid(bad,"unsorted draw order")
	bad=doc.duplicate(true);bad.animations[0].deform_tracks[0].keys[0].value.pop_back();invalid(bad,"wrong deform count")
	bad=doc.duplicate(true);bad.animations[0].deform_tracks[0].attachment="red";invalid(bad,"quad deform")
	bad=doc.duplicate(true);bad.animations[0].deform_tracks[0].keys[0].value[0]=[0,0,0];invalid(bad,"bad deform vector")
	bad=doc.duplicate(true);bad.animations[0].deform_tracks.append(bad.animations[0].deform_tracks[0]);invalid(bad,"duplicate deform")
	bad=doc.duplicate(true);bad.animations[0].deform_tracks[0].keys[0].value[0]=[1e8,0];invalid(bad,"oversized deform")
	bad=doc.duplicate(true);bad.animations[0].visibility_tracks[0].keys=[];invalid(bad,"empty advanced track")
	bad=doc.duplicate(true);bad.animations[0].deform_tracks[0].keys=[];invalid(bad,"empty deform track")
	print("Ply v2 runtime: %d checks, %d failed." % [checks,failures.size()])
	quit(0 if failures.is_empty() else 1)
