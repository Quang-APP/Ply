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
@export_storage var rest: PackedFloat32Array
@export_storage var bone_lengths: PackedFloat32Array
@export_storage var slot_ids: PackedStringArray
@export_storage var slots: Array[Dictionary] = []
@export_storage var attachment_ids: PackedStringArray
@export_storage var attachments: Array[Dictionary] = []
@export_storage var skin_ids: PackedStringArray
@export_storage var skins: Array[Dictionary] = []
@export_storage var default_skin: int = -1
@export_storage var animation_ids: PackedStringArray
@export_storage var animations: Array[Dictionary] = []
@export_storage var constraints: Array[Dictionary] = []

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
