## A character Doug exported as a scene (`doug export FILE.char --scene`): the sprite, its hit and
## hurt polygons, its points and one animation a clip, stepped by the AnimationPlayer on the
## physics tick. The game instances the scene, calls `play` and listens to `doug_event`.
## Written by `doug godot-init`: run it again after updating Doug, do not edit this copy.
class_name DougCharacter
extends Node2D

## The newest format of Doug's scenes this script reads (`metadata/doug_format` on the root).
const FORMAT := 1

## A clip's frame had an event (`hit`, `step`, ...), as the clip plays.
signal doug_event(name: StringName, clip: StringName, frame: int)

## The scene's AnimationPlayer (found when asked, so `play` works before the node is in the tree).
var player: AnimationPlayer:
	get:
		return $AnimationPlayer


func _ready() -> void:
	var made: int = get_meta("doug_format", 0)
	if made > FORMAT:
		push_error("%s was exported by Doug %s in format %d; this script reads format %d: run doug godot-init in the project" % [scene_file_path, get_meta("doug_version", "?"), made, FORMAT])


## Plays `clip` from its start (a clip with `loop` loops; one without plays once).
func play(clip: StringName) -> void:
	player.play(clip)
	player.seek(0.0, true)


## How long the game holds still when the blow of `clip`'s `frame` lands, in milliseconds (0 when
## that frame has no hit-stop). The scene never freezes by itself: the game does, on contact.
func hitstop_ms(clip: StringName, frame: int) -> float:
	var all: Dictionary = get_meta("hitstop", {})
	var by_frame: Dictionary = all.get(String(clip), {})
	return float(by_frame.get(frame, 0.0))


## Called by the animations' method tracks.
func _doug_event(name: StringName, frame: int) -> void:
	doug_event.emit(name, player.current_animation, frame)
