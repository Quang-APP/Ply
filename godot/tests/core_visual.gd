extends SceneTree
## Preview the actual editor export fixture in the GPU-backed Godot CanvasItem.
func _initialize() -> void:
	call_deferred("_show")

func _show() -> void:
	var scene := Node2D.new()
	root.add_child(scene)
	var title := Label.new()
	title.position = Vector2(30, 24)
	title.text = "PLY / EDITOR EXPORT → GODOT RUNTIME"
	title.add_theme_font_size_override("font_size", 26)
	title.add_theme_color_override("font_color", Color("#c7e4e3"))
	scene.add_child(title)
	var subtitle := Label.new()
	subtitle.position = Vector2(30, 63)
	subtitle.text = "Actual exported rig.plyanim · Imported Godot Resource · Wave at 0.60 s"
	subtitle.add_theme_font_size_override("font_size", 15)
	subtitle.add_theme_color_override("font_color", Color("#8fa5b6"))
	scene.add_child(subtitle)
	var stage := ColorRect.new()
	stage.position = Vector2(30, 100)
	stage.size = Vector2(900, 470)
	stage.color = Color("#202b39")
	stage.mouse_filter = Control.MOUSE_FILTER_IGNORE
	scene.add_child(stage)
	var player := PlyPlayer.new()
	player.asset = load("res://tests/fixtures/core_export/rig.plyanim") as PlyAsset
	player.position = Vector2(242, 76)
	player.scale = Vector2(0.62, 0.62)
	player.update_mode = PlyPlayer.UpdateMode.MANUAL
	scene.add_child(player)
	player.play("Wave", false)
	player.pause()
	player.seek(0.6)
	var caption := Label.new()
	caption.position = Vector2(50, 536)
	caption.text = "17 bones · 16 slots · weighted mesh · live IK"
	caption.add_theme_color_override("font_color", Color("#a4bbc4"))
	scene.add_child(caption)
