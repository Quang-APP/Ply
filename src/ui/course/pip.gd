extends CharacterBody2D

const WALK := 0.0  # as fast as his feet go back in Walk
const RUN := 0.0  # and in Run
const JUMP := 620.0

var hitting := false
var clip := ""

@onready var figure: Node2D = find_child("Ply").get_parent()
@onready var ply: PlyPlayer = find_child("Ply")
@onready var size := absf(figure.scale.x)  # a smaller Pip takes smaller steps


func _ready() -> void:
	ply.animation_finished.connect(func(_clip): hitting = false)
	ply.animation_event.connect(_on_event)
	show_clip("Idle")


func _physics_process(delta: float) -> void:
	var side := Input.get_axis("ui_left", "ui_right")
	var fast := Input.is_key_pressed(KEY_SHIFT)
	velocity.x = 0.0 if hitting and is_on_floor() else side * (RUN if fast else WALK) * size
	velocity += get_gravity() * delta
	if is_on_floor() and Input.is_action_just_pressed("ui_accept"):
		velocity.y = -JUMP
		show_clip("Jump")
		ply.seek(0.2)  # the crouch would come too late once he is in the air
	move_and_slide()

	if side != 0.0:
		figure.scale.x = absf(figure.scale.x) * signf(side)
	if Input.is_key_pressed(KEY_X) and not hitting:
		hitting = true
		show_clip("Attack")
	if hitting:
		return
	if clip == "Jump":
		if not is_on_floor():
			if ply.position_seconds() > 0.5:
				ply.pause()  # knees up until he lands
			return
		if not ply.is_playing() and ply.position_seconds() < 0.7:
			ply.seek(0.7)
			ply.resume()
		if side == 0.0 and ply.is_playing():
			return  # lets him stand up again
	show_clip("Idle" if side == 0.0 else "Run" if fast else "Walk")


func show_clip(wanted: String) -> void:
	if wanted != clip or not ply.is_playing():
		clip = wanted
		ply.play(clip, null, 0.1)


func _on_event(_id: String, event: String, _value: String, _time: float) -> void:
	if event == "hit":
		print("Pip hits!")  # hurt the enemy here
