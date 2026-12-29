extends Node2D
## Real imported Ply asset, with interactive runtime API examples.

@onready var player: PlyPlayer = $Courier
var status: Label
var event_label: Label
var rig_label: Label
var active := "idle"
var skin := "teal"
var paused := false
var event_count := 0

func _ready() -> void:
	_build_ui()
	if player.asset == null:
		status.text = "Import failed — enable the Ply plugin"
		push_error("Ply demo requires the imported asset.")
		return
	rig_label.text = "%d bones · %d slots · %d animations" % [player.asset.bone_ids.size(), player.asset.slots.size(), player.asset.animations.size()]
	player.animation_event.connect(_on_event)
	_play("idle")
	var args := OS.get_cmdline_user_args()
	# Automated rendering: capture an exact pose through the same imported resource.
	if "--pose" in args:
		var index := args.find("--pose")
		if index + 2 < args.size():
			_play(args[index + 1])
			player.pause()
			player.seek(float(args[index + 2]))
			status.text = "Frame preview · %s" % args[index + 1].capitalize()

func _draw() -> void:
	draw_rect(Rect2(0, 0, 960, 600), Color("#151b27"))
	draw_rect(Rect2(24, 102, 632, 448), Color("#202b39"))
	draw_rect(Rect2(24, 102, 632, 448), Color("#435367"), false, 1.0)
	for x in range(36, 656, 32):
		draw_line(Vector2(x, 102), Vector2(x, 550), Color(0.26, 0.33, 0.40, 0.35), 1.0)
	for y in range(118, 550, 32):
		draw_line(Vector2(24, y), Vector2(656, y), Color(0.26, 0.33, 0.40, 0.35), 1.0)
	draw_line(Vector2(24, 500), Vector2(656, 500), Color("#526779"), 1.0)
	draw_rect(Rect2(678, 102, 258, 448), Color("#202b39"))
	draw_rect(Rect2(678, 102, 258, 448), Color("#435367"), false, 1.0)
	draw_circle(Vector2(36, 42), 6, Color("#64d9c8"))
	draw_line(Vector2(24, 73), Vector2(936, 73), Color("#435367"))

func _label(text: String, pos: Vector2, size: int, color: Color = Color("#ebf1f3")) -> Label:
	var label := Label.new()
	label.text = text
	label.position = pos
	label.add_theme_font_size_override("font_size", size)
	label.add_theme_color_override("font_color", color)
	add_child(label)
	return label

func _button(text: String, pos: Vector2, action: Callable) -> Button:
	var button := Button.new()
	button.text = text
	button.position = pos
	button.size = Vector2(210, 38)
	button.custom_minimum_size = Vector2(210, 38)
	button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	for mode in ["normal", "hover", "pressed", "focus"]:
		var style := StyleBoxFlat.new()
		style.bg_color = Color("#304454") if mode == "normal" else Color("#446476")
		style.border_color = Color("#77939c")
		style.set_border_width_all(1)
		style.set_corner_radius_all(5)
		button.add_theme_stylebox_override(mode, style)
	button.add_theme_color_override("font_color", Color("#edf4f3"))
	button.pressed.connect(action)
	add_child(button)
	return button

func _build_ui() -> void:
	_label("PLY", Vector2(53, 15), 31)
	_label("GODOT 4 / NATIVE SKELETAL RUNTIME", Vector2(53, 51), 11, Color("#8fa5b6"))
	_label("Courier · original rig", Vector2(707, 31), 15, Color("#c7e4e3"))
	_label("STAGE / 2D", Vector2(39, 113), 13, Color("#8fa5b6"))
	_label("LIVE IK · WEIGHTED MESH · SKINS", Vector2(39, 523), 12, Color("#a4bbc4"))
	_label("ANIMATION", Vector2(702, 119), 13, Color("#8fa5b6"))
	_button("1  Idle", Vector2(702, 147), func(): _play("idle"))
	_button("2  Wave", Vector2(702, 194), func(): _play("wave"))
	_button("3  Walk", Vector2(702, 241), func(): _play("walk"))
	_label("PLAYBACK / APPEARANCE", Vector2(702, 299), 13, Color("#8fa5b6"))
	_button("Space  Pause / resume", Vector2(702, 326), _toggle_pause)
	_button("S  Swap skin", Vector2(702, 373), _swap_skin)
	status = _label("", Vector2(702, 434), 14, Color("#64d9c8"))
	event_label = _label("Events: 0", Vector2(702, 462), 12, Color("#a4bbc4"))
	rig_label = _label("", Vector2(702, 501), 11, Color("#8fa5b6"))
	_label("Imported .plyanim → cached Godot Resource · no third-party skeleton runtime", Vector2(24, 568), 12, Color("#8fa5b6"))

func _play(id: String) -> void:
	if player.play(id, true, 0.18):
		active = id
		paused = false
		status.text = "Playing · " + id.capitalize()

func _toggle_pause() -> void:
	paused = not paused
	if paused:
		player.pause()
		status.text = "Paused · " + active.capitalize()
	else:
		player.resume()
		status.text = "Playing · " + active.capitalize()

func _swap_skin() -> void:
	skin = "violet" if skin == "teal" else "teal"
	player.set_skin(skin)
	status.text = "Skin · " + skin.capitalize()

func _on_event(_animation_id: String, event_name: String, value: String, _time: float) -> void:
	event_count += 1
	event_label.text = "Events: %d · %s" % [event_count, event_name]
	if not value.is_empty():
		event_label.tooltip_text = value

func _unhandled_key_input(event: InputEvent) -> void:
	if not event is InputEventKey or not event.pressed or event.echo:
		return
	match event.keycode:
		KEY_1: _play("idle")
		KEY_2: _play("wave")
		KEY_3: _play("walk")
		KEY_SPACE: _toggle_pause()
		KEY_S: _swap_skin()
