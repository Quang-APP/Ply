extends SceneTree
var checks:=0
var failed:=0
func _initialize() -> void:
	call_deferred("run")
func check(ok:bool,label:String) -> void:
	checks+=1
	if not ok:
		failed+=1
		push_error(label)
func run() -> void:
	var prefix:="res://tests/fixtures/ik_v3/"
	var a:=load(prefix+"rig.plyanim") as PlyAsset
	if a==null:quit(1);return
	var ids:Dictionary=JSON.parse_string(FileAccess.get_file_as_string(prefix+"control-ids.json"))
	var p:=PlyPlayer.new()
	p.asset=a
	p.update_mode=PlyPlayer.UpdateMode.MANUAL
	root.add_child(p)
	p.play(a.animation_ids[0],false)
	p.pause()
	p.seek(0.0)
	var old:=p.bone_transform(ids.target).origin
	for v in [Vector2(145,80),Vector2(205,65),Vector2(170,110),Vector2(200,40)]:
		check(p.set_bone_position(ids.target,v),"target override")
		check(p.bone_transform(ids.target).origin.distance_to(v)<0.001,"runtime target moved")
		var tip:=p.bone_transform(ids.lower)*Vector2(50,0)
		check(tip.distance_to(v)<0.02,"two-bone target solved %s -> %s" % [tip,v])
		check(p.skipped_live_constraints==0,"valid chain not skipped")
	p.seek(1.0)
	check(p.bone_transform(ids.target).origin.distance_to(Vector2(200,40))<0.001,"manual override persists while animation advances")
	check(p.clear_bone_override(ids.target),"clear override")
	check(p.bone_transform(ids.target).origin.distance_to(Vector2(205,65))<0.001,"animation target restored")
	for v in [Vector2(130,180),Vector2(160,180),Vector2(80,110)]:
		check(p.set_bone_position(ids.single_target,v),"single target moved")
		var tip:=p.bone_transform(ids.single)*Vector2(40,0)
		check(tip.distance_to(v)<0.02,"single stretched target solved")
	check(not p.set_bone_component(ids.single_target,"x",INF),"nonfinite control rejected")
	check(not p.set_bone_position("missing",Vector2.ZERO),"unknown bone rejected")
	check(p.set_bone_position(ids.target,Vector2(300,65)),"far override accepted")
	var tip:=p.bone_transform(ids.lower)*Vector2(50,0)
	check(tip.distance_to(Vector2(55,65))<=165.1,"two-bone stretch bounded")
	# Malformed references/version rejected by the actual compiler, no files changed.
	var doc:Dictionary=JSON.parse_string(FileAccess.get_file_as_string(prefix+"rig.plyanim"))
	doc.version=2
	check(not PlyCompiler.new().compile(doc,prefix).ok,"v2 cannot hide live IK payload")
	doc.version=3
	doc.live_ik[0].target=ids.lower
	check(not PlyCompiler.new().compile(doc,prefix).ok,"feedback target rejected")
	print("Live one/two-bone IK + runtime target overrides: %d checks, %d failed." % [checks,failed])
	quit(0 if failed==0 else 1)
