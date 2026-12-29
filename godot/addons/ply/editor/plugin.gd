@tool
extends EditorPlugin

var _importer: EditorImportPlugin

func _enter_tree() -> void:
	_importer = preload("res://addons/ply/editor/ply_importer.gd").new()
	add_import_plugin(_importer)

func _exit_tree() -> void:
	if _importer != null:
		remove_import_plugin(_importer)
		_importer = null
