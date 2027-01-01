@tool
class_name PlySway
extends RefCounted
## Hair, tails and clothes of one figure: every swaying bone keeps its tip as a small weight on a spring.
## It swings in the world, so it also answers when the whole figure runs, jumps or turns around.
## The same steps as src/sway.rs in the editor.

const STEP := 1.0 / 60.0

var _bones: Array[Dictionary] = []
var _has := PackedByteArray()
var _at := PackedVector2Array()
var _speed := PackedVector2Array()
var _set := PackedByteArray()
var _link: Array[Transform2D] = []
var _frame := Transform2D.IDENTITY
var _started := false
var _clock := 0.0

func _init(asset: PlyAsset) -> void:
	_bones = asset.sway
	_has.resize(asset.bone_ids.size())
	for b in _bones:
		_has[b.bone] = 1
	_at.resize(_bones.size())
	_speed.resize(_bones.size())
	_set.resize(_bones.size())
	_link.resize(_bones.size())

## Forgets the swinging; the next frame starts from the pose.
func reset() -> void:
	_set.fill(0)
	_speed.fill(Vector2.ZERO)
	_started = false

## A sudden push, in pixels a second.
func push(impulse: Vector2) -> void:
	for i in _speed.size():
		_speed[i] += impulse

static func gust(time: float) -> float:
	var a := TAU * 0.45 * time
	return 0.55 + 0.3 * sin(a) + 0.15 * sin(2.0 * a + 1.3)

## Lets `delta` seconds pass and moves the bones in `out` from where `base` has them to where they swing.
## Without time it only moves them. Answers whether anything is still moving.
func go(base: Array[Transform2D], out: Array[Transform2D], parents: PackedInt32Array, frame: Transform2D, delta: float, wind: float) -> bool:
	if not frame.is_finite() or absf(frame.determinant()) < 1e-9:
		return false
	if _started and frame != _frame:
		# Turned around in the mirror, or put somewhere else: the swinging goes along instead of whipping through.
		var far := 0.0
		for b in _bones:
			far = maxf(far, b.length)
		if (frame.determinant() < 0.0) != (_frame.determinant() < 0.0) or frame.origin.distance_to(_frame.origin) > 240.0 + 6.0 * far * frame.get_scale().abs().x:
			var m := frame * _frame.affine_inverse()
			for i in _at.size():
				_at[i] = m * _at[i]
				_speed[i] = m.basis_xform(_speed[i])
	_frame = frame
	_started = true
	for i in _bones.size():
		var bone: int = _bones[i].bone
		var parent := parents[bone]
		if parent >= 0 and _has[parent] == 1:
			_link[i] = base[parent].affine_inverse() * base[bone]
	var steps := clampi(ceili(delta / STEP - 0.001), 1, 8)
	var dt := minf(delta / steps, STEP)
	var back := frame.affine_inverse()
	var most := 0.0
	for k in steps:
		_clock += dt
		var air := gust(_clock)
		most = 0.0
		for i in _bones.size():
			var b: Dictionary = _bones[i]
			var bone: int = b.bone
			var parent := parents[bone]
			var m: Transform2D = out[parent] * _link[i] if parent >= 0 and _has[parent] == 1 else base[bone]
			var near := m.origin
			var tip := m * Vector2(b.length, 0.0)
			var joint := frame * near
			var goal := frame * tip
			var long := joint.distance_to(goal)
			if not is_finite(long) or long < 0.01:
				_set[i] = 0
				out[bone] = m
				continue
			if _set[i] == 0:
				_set[i] = 1
				_at[i] = goal
				_speed[i] = Vector2.ZERO
			if dt > 0.0:
				var pull: float = b.pull
				var force := (goal - _at[i]) * pull + Vector2(b.wind * air + pull * wind * 0.7, b.fall) * long
				_speed[i] = (_speed[i] + force * dt) / (1.0 + b.drag * dt)
				_at[i] += _speed[i] * dt
			var way := _at[i] - joint
			way = way.normalized() if way.length_squared() > 1e-12 else (goal - joint).normalized()
			_at[i] = joint + way * long
			_speed[i] -= way * _speed[i].dot(way)
			most = maxf(most, _speed[i].length() / long)
			var turn := (tip - near).angle_to(back * _at[i] - near)
			if not is_finite(turn):
				_set[i] = 0
				out[bone] = m
				continue
			out[bone] = Transform2D(turn, near) * Transform2D(0.0, -near) * m
	return most > 0.002 or dt <= 0.0
