extends SceneTree
## Actual combined Rust-exported fixture exercises that mixer output drives live
## constraints and the effective (including transition) draw order masks slots.
var checks:=0
var failures:=0
func _initialize() -> void:
	call_deferred("run")
func check(value:bool,label:String)->void:
	checks+=1
	if not value:
		failures+=1
		if failures<20:push_error("Combined v3: "+label)
func run()->void:
	var dir:="res://tests/fixtures/cross_v3/"
	var a:=load(dir+"rig.plyanim") as PlyAsset
	if a==null:quit(1);return
	var viewport:=SubViewport.new()
	viewport.size=Vector2i(64,64)
	viewport.transparent_bg=true
	viewport.render_target_update_mode=SubViewport.UPDATE_ALWAYS
	root.add_child(viewport)
	var p:=PlyPlayer.new();p.asset=a;p.update_mode=PlyPlayer.UpdateMode.MANUAL;viewport.add_child(p)
	check(p.play_mix("mix",false),"combined mix selected")
	p.pause()
	var times:=[0.25,0.9]
	for i in times.size():
		p.seek(times[i])
		check(p.bone_transform("driver").origin.distance_to(Vector2(0.5,0))<0.001,"layer output")
		check(p.bone_transform("carrier").origin.distance_to(Vector2(30,20))<0.01,"mixed driver solved path once")
		check(p.skipped_live_constraints==0,"valid constraints")
		check(p.slot_attachment(a.slot_ids[0])==a.attachment_ids[1],"skin set selected alternate")
		var order:=p.draw_order()
		check(order[0]==a.slot_ids[i],"effective layered order")
		if DisplayServer.get_name()!="headless":
			await process_frame
			await RenderingServer.frame_post_draw
			var actual:=viewport.get_texture().get_image()
			var expected:Image=(load(dir+"expected-%d.png"%i) as Texture2D).get_image()
			for y in 64:
				for x in 64:
					var pixel:=actual.get_pixel(x,y)
					var golden:=expected.get_pixel(x,y)
					check(absf(pixel.a-golden.a)<0.01 and (pixel.a<0.01 or maxf(absf(pixel.r-golden.r),maxf(absf(pixel.g-golden.g),absf(pixel.b-golden.b)))<0.01),"actual mixed clipping pixel")
	# Manual target overrides happen after layer mixing, before live path.
	check(p.set_bone_component("driver","x",0.75),"runtime control accepted")
	check(p.bone_transform("carrier").origin.distance_to(Vector2(40,20))<0.01,"mixed runtime override reroutes follower")
	check(p.clear_bone_override("driver"),"clear driver override")
	check(p.bone_transform("carrier").origin.distance_to(Vector2(30,20))<0.01,"mixed pose restored")
	# Crossfade from the reversed-order composition to Base; the effective
	# order retains the outgoing snapshot until midpoint. Clipping uses same order.
	check(p.play(a.animation_ids[0],false,0.5),"transition to base")
	check(p.draw_order()[0]==a.slot_ids[1],"transition retains old order before midpoint")
	check(p.bone_transform("carrier").origin.distance_to(Vector2(30,20))<0.01,"transition initial path continuous")
	p.advance(0.3)
	check(p.draw_order()[0]==a.slot_ids[0],"transition switches order after midpoint")
	p.advance(0.25)
	check(p.bone_transform("carrier").origin.distance_to(Vector2(20,20))<0.01,"destination path sample")
	print("Unified v3 mixer/skin/path/clip integration: %d checks, %d failed." % [checks,failures])
	quit(0 if failures==0 else 1)
