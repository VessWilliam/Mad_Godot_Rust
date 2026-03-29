extends Node2D

func _ready() -> void:
	var result = MainLayer.new()
	result.say_hello()
