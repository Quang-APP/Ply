extends SceneTree
## Real GPU/compatibility renderer validation, not headless dummy rendering.
## Run under a desktop or Xvfb: godot --path . --script res://tests/advanced_pixels.gd
var checks := 0
var failures := 0
func _initialize() -> void:
	call_deferred("run")
func check(ok: bool,label: String) -> void:
	checks += 1
	if not ok:
		failures += 1
		push_error("FAILED PIXEL: "+label)
func match_color(actual: Color,expected: Color,tol: float=.025) -> bool:
	return maxf(maxf(absf(actual.r-expected.r),absf(actual.g-expected.g)),maxf(absf(actual.b-expected.b),absf(actual.a-expected.a)))<=tol
func inside(p: Vector2,a: Vector2,b: Vector2,c: Vector2) -> bool:
	var d1 := (b-a).cross(p-a)
	var d2 := (c-b).cross(p-b)
	var d3 := (a-c).cross(p-c)
	return (d1>=0 and d2>=0 and d3>=0) or (d1<=0 and d2<=0 and d3<=0)
func edge_distance(p: Vector2,a: Vector2,b: Vector2) -> float:
	return p.distance_to(Geometry2D.get_closest_point_to_segment(p,a,b))
func run() -> void:
	var asset := load("res://tests/fixtures/advanced/rig.plyanim") as PlyAsset
	if asset == null:
		quit(1);return
	var viewport := SubViewport.new();viewport.size=Vector2i(240,160);viewport.transparent_bg=true;viewport.render_target_update_mode=SubViewport.UPDATE_ALWAYS;root.add_child(viewport)
	var p := PlyPlayer.new();p.asset=asset;p.update_mode=PlyPlayer.UpdateMode.MANUAL;viewport.add_child(p);p.play("advanced");p.pause()
	var golden: Array=JSON.parse_string(FileAccess.get_file_as_string("res://tests/fixtures/advanced/expected.json"))
	var out := OS.get_environment("PLY_PIXEL_OUT")
	for t in [.25,.5,.75,.9]:
		p.seek(t)
		await process_frame
		await RenderingServer.frame_post_draw
		var img := viewport.get_texture().get_image()
		if img == null or img.is_empty():
			push_error("Pixel QA requires real rendering driver.");quit(1);return
		var overlap := img.get_pixel(48,48)
		var side := img.get_pixel(24,24)
		var expected: Color = Color.BLUE if t==.25 or t==.9 else Color(0,.5 if t==.5 else .75,0,1)
		check(match_color(overlap,expected),"overlap t=%.2f actual=%s expected=%s" % [t,overlap,expected])
		if t==.9:
			check(side.a<.02,"null attachment hides back quad")
		elif t==.5 or t==.75:
			check(match_color(side,expected),"attachment swap + color multiplier")
		if t==.5:
			var row: Dictionary={}
			for item in golden:
				if item.time==.5:row=item
			var points= row.mesh
			var a:=Vector2(points[0][0],points[0][1]);var b:=Vector2(points[1][0],points[1][1]);var c:=Vector2(points[2][0],points[2][1]);var sampled:=0
			for y in range(maxi(0,int(minf(a.y,minf(b.y,c.y)))-2),mini(160,int(maxf(a.y,maxf(b.y,c.y)))+3)):
				for x in range(maxi(84,int(minf(a.x,minf(b.x,c.x)))-2),mini(240,int(maxf(a.x,maxf(b.x,c.x)))+3)):
					var q:=Vector2(x+.5,y+.5)
					if minf(edge_distance(q,a,b),minf(edge_distance(q,b,c),edge_distance(q,c,a))) < 1.5:continue
					var pixel:=img.get_pixel(x,y)
					if inside(q,a,b,c):
						check(match_color(pixel,Color(1,240.0/255,0,1)),"weighted deformed mesh interior (%d,%d)" % [x,y]);sampled+=1
					else:
						check(pixel.a<.03,"weighted deformed mesh exterior (%d,%d)" % [x,y])
			check(sampled>=5,"at least five mesh interior pixels sampled")
		if not out.is_empty():img.save_png(out.path_join("advanced-%.2f.png" % t))
	# Also compare the real editor's exported v2 slot states with independently
	# alpha-composited pixels from its three uniform original RGBA textures.
	viewport.remove_child(p)
	p.queue_free()
	viewport.size=Vector2i(64,64)
	var native := load("res://tests/fixtures/core_slots_v2/rig.plyanim") as PlyAsset
	var np := PlyPlayer.new();np.asset=native;np.update_mode=PlyPlayer.UpdateMode.MANUAL;viewport.add_child(np);np.play(native.animation_ids[0]);np.pause()
	var samples: Array = JSON.parse_string(FileAccess.get_file_as_string("res://tests/fixtures/core_slots_v2/expected-slots.json"))
	var native_doc: Dictionary=JSON.parse_string(FileAccess.get_file_as_string("res://tests/fixtures/core_slots_v2/rig.plyanim"))
	var by_id: Dictionary = {}
	for a in native_doc.attachments:by_id[a.id]=a
	var source_colors := {"attachment:3":Color.RED,"attachment:5":Color.GREEN,"attachment:6":Color.BLUE}
	for sample in samples:
		np.seek(sample.time)
		await process_frame
		await RenderingServer.frame_post_draw
		var img := viewport.get_texture().get_image()
		for xy in [Vector2i(12,12),Vector2i(20,20),Vector2i(36,36),Vector2i(55,55)]:
			var target:=Color(0,0,0,0)
			for item in sample.draw:
				var a: Dictionary=by_id[item.attachment]
				var rect:=Rect2(a.transform.x,a.transform.y,a.width,a.height)
				if not rect.has_point(Vector2(xy)+Vector2(.5,.5)):continue
				var src: Color=source_colors[item.attachment]
				src.r*=item.color[0];src.g*=item.color[1];src.b*=item.color[2];src.a*=item.color[3]
				target=Color(src.r*src.a+target.r*(1-src.a),src.g*src.a+target.g*(1-src.a),src.b*src.a+target.b*(1-src.a),src.a+target.a*(1-src.a))
			var actual:=img.get_pixelv(xy)
			check(match_color(actual,target,.035),"Rust export pixel t=%.5f %s actual=%s expected=%s" % [sample.time,xy,actual,target])
		if not out.is_empty() and (sample.time==1.5 or sample.time==2.25):img.save_png(out.path_join("rust-slots-%.2f.png" % sample.time))
	# Real Rust mixed-weight grid: compare the rasterized silhouette against its
	# exported evaluator's triangles at every reference time. Pixels within 1px
	# of an edge are omitted to avoid backend edge-fill convention differences.
	viewport.remove_child(np);np.queue_free();viewport.size=Vector2i(96,96)
	var deform_asset:=load("res://tests/fixtures/core_deform_v2/rig.plyanim") as PlyAsset
	var dp:=PlyPlayer.new();dp.asset=deform_asset;dp.update_mode=PlyPlayer.UpdateMode.MANUAL;viewport.add_child(dp);dp.play(deform_asset.animation_ids[0]);dp.pause()
	var deform_gold: Array=JSON.parse_string(FileAccess.get_file_as_string("res://tests/fixtures/core_deform_v2/expected-deform.json"))
	var triangles: PackedInt32Array=deform_asset.attachments[0].mesh.triangles
	var mesh_color:=Color(140.0/255,200.0/255,1,1)
	for row in deform_gold:
		dp.seek(row.time);await process_frame;await RenderingServer.frame_post_draw
		var img:=viewport.get_texture().get_image()
		var verts:=PackedVector2Array()
		for pos in row.draw[0].positions:verts.append(Vector2(pos[0],pos[1]))
		var lo:=verts[0];var hi:=verts[0]
		for point in verts:lo=lo.min(point);hi=hi.max(point)
		var interior:=0
		for y in range(maxi(0,int(floor(lo.y))-2),mini(96,int(ceil(hi.y))+3)):
			for x in range(maxi(0,int(floor(lo.x))-2),mini(96,int(ceil(hi.x))+3)):
				var q:=Vector2(x+.5,y+.5);var covered:=false;var edge:=false
				for k in range(0,triangles.size(),3):
					var a:=verts[triangles[k]];var b:=verts[triangles[k+1]];var c:=verts[triangles[k+2]]
					if minf(edge_distance(q,a,b),minf(edge_distance(q,b,c),edge_distance(q,c,a)))<1.0:edge=true;break
					covered=covered or inside(q,a,b,c)
				if edge:continue
				var actual:=img.get_pixel(x,y)
				if covered:interior+=1;check(match_color(actual,mesh_color),"Rust deform covered t=%.4f (%d,%d)" % [row.time,x,y])
				else:check(actual.a<.03,"Rust deform exterior t=%.4f (%d,%d)" % [row.time,x,y])
		check(interior>=5,"Rust deform visible interior >=5 pixels")
		if not out.is_empty() and row.time==1.0:img.save_png(out.path_join("rust-deform-1.00.png"))
	print("Ply v2 actual CanvasItem pixel QA: %d checks, %d failed." % [checks,failures])
	quit(0 if failures==0 else 1)
