extends SceneTree
## Real OpenGL viewport pixels against independent Rust raster sampling.
func _initialize() -> void:
	call_deferred("run")
func run() -> void:
	var a := load("res://tests/fixtures/clipping_v3/rig.plyanim") as PlyAsset
	if a==null:
		push_error("v3 clipping import failed");quit(1);return
	var viewport := SubViewport.new()
	viewport.size=Vector2i(64,64)
	viewport.transparent_bg=true
	viewport.render_target_update_mode=SubViewport.UPDATE_ALWAYS
	root.add_child(viewport)
	var p := PlyPlayer.new()
	p.asset=a
	p.update_mode=PlyPlayer.UpdateMode.MANUAL
	viewport.add_child(p)
	p.play(a.animation_ids[0],false)
	p.pause()
	var failed:=0
	var count:=0
	var max_delta:=0.0
	var times:=[0.0,0.5,1.0,1.5,2.0]
	for i in times.size():
		p.seek(times[i])
		await process_frame
		await RenderingServer.frame_post_draw
		var actual := viewport.get_texture().get_image()
		var expected := (load("res://tests/fixtures/clipping_v3/expected-%d.png" % i) as Texture2D).get_image()
		if actual==null or actual.is_empty() or expected==null or expected.is_empty():
			push_error("Pixel readback unavailable");quit(1);return
		for y in 64:
			for x in 64:
				var q:=actual.get_pixel(x,y)
				var e:=expected.get_pixel(x,y)
				var delta:=absf(q.a-e.a)
				if q.a>0.9 and e.a>0.9:
					delta=maxf(delta,maxf(absf(q.r-e.r),maxf(absf(q.g-e.g),absf(q.b-e.b))))
				max_delta=maxf(max_delta,delta)
				count+=1
				if delta>0.035:
					failed+=1
					if failed<20:push_error("Pixel mismatch %d %d,%d %s expected %s" % [i,x,y,q,e])
		var out:=OS.get_environment("PLY_PIXEL_OUT")
		if not out.is_empty():actual.save_png(out.path_join("clipping-actual-%d.png" % i))
	print("Actual v3 clipping pixels: %d checks, max delta %.6f, %d failed." % [count,max_delta,failed])
	quit(0 if failed==0 else 1)
