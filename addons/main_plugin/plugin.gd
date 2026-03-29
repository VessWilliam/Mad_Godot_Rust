@tool
extends EditorPlugin

func _enter_tree():
    print("Plugin Enabled")

func _exit_tree():
    print("Plugin Disabled")
