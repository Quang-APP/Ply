extends SceneTree
var checks:=0
var failures:=0
func _initialize()->void:call_deferred("run")
func check(ok:bool,msg:String)->void:
	checks+=1
	if not ok:failures+=1;push_error(msg)
func run()->void:
	var a:=load("res://tests/fixtures/mix_v3/rig.plyanim") as PlyAsset
	var p:=PlyPlayer.new();p.asset=a;p.update_mode=PlyPlayer.UpdateMode.MANUAL;root.add_child(p)
	var q:=PlyPlayer.new();q.asset=a;q.update_mode=PlyPlayer.UpdateMode.MANUAL;root.add_child(q)
	check(p.slot_attachment("shirt")=="green" and p.slot_attachment("hat")=="hat1","default set")
	check(p.set_skin_components(PackedStringArray(["shirt-g","shirt-r"])),"compose arbitrary ordered list")
	check(p.slot_attachment("shirt")=="red" and p.slot_attachment("hat")=="hat1","last override wins, default hat retained")
	check(q.slot_attachment("shirt")=="green" and q.slot_attachment("hat")=="hat1","independent shared resource")
	check(not p.set_skin_components(PackedStringArray(["shirt-r","missing"])),"unknown component rejected")
	check(not p.set_skin_components(PackedStringArray(["shirt-r","shirt-r"])),"duplicate rejected")
	check(p.slot_attachment("shirt")=="red","invalid input preserves old selection")
	check(p.set_skin_components(PackedStringArray(["shirt-r","shirt-g"])),"reverse component order")
	check(p.slot_attachment("shirt")=="green","reverse last wins")
	check(p.set_attachment("shirt","base"),"manual slot override")
	check(p.set_skin_components(PackedStringArray(["shirt-r"])) and p.slot_attachment("shirt")=="base","manual remains above component list")
	check(p.clear_attachment_override("shirt") and p.slot_attachment("shirt")=="red","manual clear restores composed skin")
	check(p.set_skin("shirt-r") and p.slot_attachment("hat")=="hat0","legacy individual selection clears stack")
	check(p.set_skin_components(PackedStringArray(["hat-skin","shirt-r"])),"mixed categories")
	check(p.slot_attachment("hat")=="hat1" and p.slot_attachment("shirt")=="red","composed categories")
	check(p.select_skin_set("style") and p.slot_attachment("shirt")=="green","presets clear runtime stack")
	check(p.set_skin_components(PackedStringArray(["shirt-r"])) and p.set_skin_components(PackedStringArray()),"empty restores authored default set")
	check(p.slot_attachment("shirt")=="green" and p.slot_attachment("hat")=="hat1","default set restored")
	# Deterministically sample randomized independent component combinations.
	var rng:=RandomNumberGenerator.new();rng.seed=47
	for i in 40:
		var order:=PackedStringArray(["shirt-r","shirt-g"] if rng.randi_range(0,1)==0 else ["shirt-g","shirt-r"])
		if rng.randi_range(0,1)==0:order.append("hat-skin")
		check(p.set_skin_components(order),"random composition accepted")
		check(p.slot_attachment("shirt")==("red" if order[1]=="shirt-r" else "green"),"random ordered shirt selection")
		check(p.slot_attachment("hat")=="hat1" and q.slot_attachment("shirt")=="green","other component and instance unchanged")
	check(not p.is_processing() and not q.is_processing(),"manual idle no processing")
	check(a.skin_sets[0].slots[0]==a.attachment_ids.find("green"),"shared preset immutable")
	print("V3 arbitrary runtime skin composition: %d checks, %d failed." % [checks,failures])
	quit(0 if failures==0 else 1)
