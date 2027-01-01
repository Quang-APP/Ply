@tool
class_name PlyAsset
extends Resource
## Validated and compiled immutable-by-convention asset, shared by every player.
## Imported resources retain references to Godot textures, not external file reads.

@export_storage var schema_version: int = 1
@export_storage var canvas_size: Vector2i
@export_storage var bone_ids: PackedStringArray
@export_storage var bone_names: PackedStringArray
@export_storage var bone_parents: PackedInt32Array
@export_storage var bone_order: PackedInt32Array
@export_storage var imported_rig: bool = false
@export_storage var imported_inherit: PackedByteArray
@export_storage var imported_ik: Array[Dictionary] = []
@export_storage var rest: PackedFloat32Array
@export_storage var bone_lengths: PackedFloat32Array
@export_storage var slot_ids: PackedStringArray
@export_storage var slots: Array[Dictionary] = []
@export_storage var attachment_ids: PackedStringArray
@export_storage var attachments: Array[Dictionary] = []
@export_storage var skin_ids: PackedStringArray
@export_storage var skins: Array[Dictionary] = []
@export_storage var default_skin: int = -1
@export_storage var skin_set_ids: PackedStringArray
@export_storage var skin_sets: Array[Dictionary] = []
@export_storage var default_skin_set: int = -1
@export_storage var mix_ids: PackedStringArray
@export_storage var mixes: Array[Dictionary] = []
@export_storage var animation_ids: PackedStringArray
@export_storage var animations: Array[Dictionary] = []
@export_storage var constraints: Array[Dictionary] = []
@export_storage var live_ik: Array[Dictionary] = []
@export_storage var transform_constraints: Array[Dictionary] = []
@export_storage var path_constraints: Array[Dictionary] = []
@export_storage var clipping: Array[Dictionary] = []
## Every bone that sways, parents first, with the numbers of its spring.
@export_storage var sway: Array[Dictionary] = []

func animation_index(id_or_name: String) -> int:
	var index := animation_ids.find(id_or_name)
	if index >= 0:
		return index
	for i in animations.size():
		if animations[i].name == id_or_name:
			return i
	return -1

func skin_index(id_or_name: String) -> int:
	var index := skin_ids.find(id_or_name)
	if index >= 0:
		return index
	for i in skins.size():
		if skins[i].name == id_or_name:
			return i
	return -1


func mix_index(id_or_name: String) -> int:
	var index := mix_ids.find(id_or_name)
	if index >= 0:
		return index
	for i in mixes.size():
		if mixes[i].name == id_or_name:
			return i
	return -1

func skin_set_index(id_or_name: String) -> int:
	var index := skin_set_ids.find(id_or_name)
	if index >= 0:
		return index
	for i in skin_sets.size():
		if skin_sets[i].name == id_or_name:
			return i
	return -1
