extends SceneTree
## Asset-neutral v4 importer regression: inheritance, sparse curves, ordered soft IK,
## setup before first key and backward seeks, deforms, tint, order and mixing.

var checks := 0
var failures := 0

func _initialize() -> void:
	call_deferred("run")

func check(ok: bool, label: String) -> void:
	checks += 1
	if not ok:
		failures += 1
		push_error("v4 FAIL: " + label)

func check_vec(got: Vector2, expected: Vector2, label: String, tolerance := 0.001) -> void:
	check(got.distance_to(expected) <= tolerance, "%s got %s expected %s" % [label, got, expected])

func check_color(got: Color, expected: Color, label: String) -> void:
	check(got.is_equal_approx(expected), "%s got %s expected %s" % [label,got,expected])

func run() -> void:
	var path := "res://tests/fixtures/imported_v4/rig.plyanim"
	var asset := load(path) as PlyAsset
	if asset == null:
		push_error("Cannot load genuine imported v4 resource.")
		quit(1)
		return
	check(asset.schema_version == 4 and asset.imported_rig, "v4 metadata persisted by importer")
	var p := PlyPlayer.new()
	p.asset = asset
	p.update_mode = PlyPlayer.UpdateMode.MANUAL
	root.add_child(p)
	check(p.play("motion", false), "authored clip plays")
	p.seek(0.1)
	var trans := p.bone_transform("translation")
	check_vec(trans.origin, Vector2(1,16), "translation-only inherits pivot")
	check_vec(trans.x, Vector2.RIGHT, "translation-only leaves x axis")
	check_vec(trans.y, Vector2.DOWN, "translation-only leaves y axis")
	var norm := p.bone_transform("no_scale")
	check_vec(norm.origin, Vector2(1,16), "no-scale pivot")
	check_vec(norm.x, Vector2(0,-2), "no-scale authored local x length")
	check_vec(norm.y, Vector2(-1.5,0), "no-scale preserves handedness")
	var strip := p.bone_transform("strip")
	check_vec(strip.origin, Vector2(1,16), "stripped pivot")
	check_vec(strip.x, Vector2(2,0), "no-rotation x")
	check_vec(strip.y, Vector2(0,3), "no-reflection y")
	check_vec(p.bone_transform("lower").origin, Vector2(19.854187,-3.8485395), "soft IK authored offset pivot", 0.002)
	check(p.skipped_imported_ik == 0, "valid soft chain not skipped")
	check_color(p.slot_color("mesh_slot"), Color.WHITE, "setup color before first key")
	check(p.slot_visible("mesh_slot"), "setup visibility before first key")
	check(p.slot_attachment("mesh_slot") == "mesh", "setup attachment before first key")
	check(p.draw_order() == PackedStringArray(["mesh_slot","other"]), "setup draw order before first key")
	check_vec(p.mesh_points("mesh")[0], Vector2(1,16), "no deformation before first key")
	p.seek(0.55)
	# At normalized x=.5, the symmetric cubic x controls yield p=.5;
	# y(0.5)=1.2125. Verify overshoot is not clipped or frame-baked.
	check_vec(p.bone_transform("translation").origin, Vector2(1,-2.125), "authored scalar overshoot")
	check_color(p.slot_color("mesh_slot"), Color(0.685,0.1575,0.3575,0.7575), "color overshoot")
	check_vec(p.mesh_points("mesh")[0], Vector2(5.425,29.275), "weighted deform imported basis + overshoot", 0.002)
	var direct_points := p.mesh_points("mesh")
	var direct_bone := p.bone_transform("translation")
	var direct_color := p.slot_color("mesh_slot")
	p.seek(0.85)
	check(not p.slot_visible("mesh_slot"), "visibility key")
	check(p.slot_attachment("mesh_slot") == "alternate", "attachment key")
	check(p.draw_order() == PackedStringArray(["other","mesh_slot"]), "order key")
	check(p.bone_transform("upper").x.length() > 1.08, "stretch applied after soft reach")
	check(p.skipped_imported_ik == 0, "stretched chain not skipped")
	p.seek(0.1)
	check(p.slot_visible("mesh_slot") and p.slot_attachment("mesh_slot") == "mesh", "backward seek restores slot defaults")
	check_color(p.slot_color("mesh_slot"), Color.WHITE, "backward seek restores color")
	check(p.draw_order() == PackedStringArray(["mesh_slot","other"]), "backward seek restores order")
	check_vec(p.mesh_points("mesh")[0], Vector2(1,16), "backward seek clears deform")
	check(p.set_ik_constraint_mix("ik",0.0), "imported IK per-instance override")
	check_vec(p.bone_transform("lower").origin, Vector2(20,3), "overridden IK disabled")
	check(p.clear_constraint_override("ik"), "clear imported IK override")
	check_vec(p.bone_transform("lower").origin, Vector2(19.854187,-3.8485395), "authored IK restored",0.002)
	check(p.play_mix("mix",false), "imported clip plays in mixer")
	p.seek(.55)
	check_vec(p.bone_transform("translation").origin,direct_bone.origin,"mixer preserves imported curves")
	check_color(p.slot_color("mesh_slot"),direct_color,"mixer preserves imported color")
	var mixed_points := p.mesh_points("mesh")
	for i in mixed_points.size():
		check_vec(mixed_points[i],direct_points[i],"mixer preserves imported deform")
	p.seek(.85)
	p.seek(.1)
	check(p.slot_visible("mesh_slot") and p.slot_attachment("mesh_slot") == "mesh", "mixer seek before first discrete key")
	check_color(p.slot_color("mesh_slot"),Color.WHITE,"mixer restores color before first key")
	check_vec(p.mesh_points("mesh")[0],Vector2(1,16),"mixer restores deform before first key")
	var original: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(path))
	var base := path.get_base_dir()
	var modified := original.duplicate(true)
	modified.version = 3
	check(not PlyCompiler.new().compile(modified,base).ok,"v3 cannot silently ignore imported rig")
	modified = original.duplicate(true)
	modified.imported_rig.inherit.translation = "bogus"
	check(not PlyCompiler.new().compile(modified,base).ok,"unknown inheritance rejected")
	modified = original.duplicate(true)
	modified.imported_rig.ik[0].target = "lower"
	check(not PlyCompiler.new().compile(modified,base).ok,"descendant IK target rejected")
	modified = original.duplicate(true)
	modified.imported_rig.ik.append(modified.imported_rig.ik[0].duplicate())
	check(not PlyCompiler.new().compile(modified,base).ok,"duplicate imported IK ID rejected")
	modified = original.duplicate(true)
	modified.imported_rig.ik[0].softness = -1.0
	check(not PlyCompiler.new().compile(modified,base).ok,"negative softness rejected")
	modified = original.duplicate(true)
	modified.animations[0].tracks[0].keys[0].curve[0] = 1.1
	check(not PlyCompiler.new().compile(modified,base).ok,"out-of-range imported curve x rejected")
	modified = original.duplicate(true)
	modified.bones[4].rest.scale_x = 2.0
	var invalid_scale := PlyCompiler.new().compile(modified,base)
	check(invalid_scale.ok,"nonuniform rest rig still valid as an asset")
	if invalid_scale.ok:
		p.asset = invalid_scale.asset
		check(p.skipped_imported_ik == 1 and p.bone_transform("lower").is_finite(),"unsupported nonuniform chain skips cleanly")
	modified = original.duplicate(true)
	modified.imported_rig.inherit["upper"] = "no_scale"
	var invalid_inherit := PlyCompiler.new().compile(modified,base)
	check(invalid_inherit.ok,"non-normal inherited rig still valid as an asset: " + str(invalid_inherit.get("error", "")))
	if invalid_inherit.ok:
		p.asset = invalid_inherit.asset
		check(p.skipped_imported_ik == 1 and p.bone_transform("lower").is_finite(),"unsupported IK inheritance skips cleanly")
	p.queue_free()
	print("Imported v4 runtime: %d checks, %d failed." % [checks,failures])
	quit(0 if failures == 0 else 1)
