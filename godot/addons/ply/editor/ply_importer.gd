@tool
extends EditorImportPlugin

func _get_importer_name() -> String:
	return "ply.runtime_v1"

func _get_format_version() -> int:
	return 4

func _get_visible_name() -> String:
	return "Ply animation"

func _get_recognized_extensions() -> PackedStringArray:
	return PackedStringArray(["plyanim"])

func _get_save_extension() -> String:
	return "res"

func _get_resource_type() -> String:
	return "Resource"

func _get_preset_count() -> int:
	return 1

func _get_preset_name(_preset_index: int) -> String:
	return "Default"

func _get_import_options(_path: String, _preset_index: int) -> Array[Dictionary]:
	return []

func _get_option_visibility(_path: String, _option_name: StringName, _options: Dictionary) -> bool:
	return true

func _get_import_order() -> int:
	# Textures must be imported before resolving the rig's dependencies.
	return 100

func _get_priority() -> float:
	return 1.0

func _can_import_threaded() -> bool:
	return false

func _import(source_file: String, save_path: String, _options: Dictionary, _platform_variants: Array[String], _gen_files: Array[String]) -> Error:
	var compiled := PlyCompiler.load_path(source_file)
	if not compiled.ok:
		push_error("Ply import: %s: %s" % [source_file, compiled.error])
		return ERR_INVALID_DATA
	return ResourceSaver.save(compiled.asset, save_path + ".res")
