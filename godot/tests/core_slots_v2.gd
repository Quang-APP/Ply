extends SceneTree
## Actual Rust-exported runtime v2 slot tracks versus Godot imported playback.
func _initialize() -> void:
	call_deferred("run")
func run() -> void:
	var asset := load("res://tests/fixtures/core_slots_v2/rig.plyanim") as PlyAsset
	if asset == null or asset.schema_version != 2:
		push_error("Rust v2 slot fixture not imported.")
		quit(1);return
	var samples: Array = JSON.parse_string(FileAccess.get_file_as_string("res://tests/fixtures/core_slots_v2/expected-slots.json"))
	var p := PlyPlayer.new();p.asset=asset;p.update_mode=PlyPlayer.UpdateMode.MANUAL;root.add_child(p)
	p.play(asset.animation_ids[0]);p.pause()
	var failed := 0
	var max_error := 0.0
	var slot_checks := 0
	for s in samples:
		p.seek(s.time)
		if p.draw_order() != PackedStringArray(s.order):
			failed += 1;push_error("Slot order differs at %s" % s.time)
		var actual_draw := []
		for id in p.draw_order():
			var attachment := p.slot_attachment(id)
			if p.slot_visible(id) and not attachment.is_empty():
				actual_draw.append([id,attachment])
		var want_draw := []
		for item in s.draw:
			want_draw.append([item.slot,item.attachment])
		if actual_draw != want_draw:
			failed += 1;push_error("Draw list differs at %.5f: %s != %s" % [s.time,actual_draw,want_draw])
		for slot in s.slots:
			slot_checks += 1
			var color := p.slot_color(slot.slot)
			var error := maxf(maxf(absf(color.r-slot.color[0]),absf(color.g-slot.color[1])),maxf(absf(color.b-slot.color[2]),absf(color.a-slot.color[3])))
			max_error=maxf(max_error,error)
			if error > 0.0001 or p.slot_visible(slot.slot)!=slot.visible:
				failed += 1;push_error("Slot channel differs at %.5f: %s" % [s.time,slot.slot])
	print("Rust v2 slots → Godot: %d samples, %d slots, max color error %.8f, %d failed." % [samples.size(),slot_checks,max_error,failed])
	quit(0 if failed==0 else 1)
