# Checks a scene of `doug export --scene` against the JSON it was made from: for every clip and
# frame, the sprite's animation and frame, each hit and hurt polygon (the JSON's hull less the
# origin), whether it is on, and each point; in idle clips a foot point is on the ground
# (within 5 px of y 0; with a third argument `feet`, one must be there). Run by tools/godot/check.sh:
#   godot --headless --path PROJECT -s check.gd -- res://art/duelist.doug.tscn res://art/duelist.json [feet]
# Prints "godot: ok" or every difference, and quits with 1 on any.
extends SceneTree

var faults := 0


func fault(what: String) -> void:
	faults += 1
	if faults <= 20:
		printerr("godot: ", what)


func _initialize() -> void:
	var args := OS.get_cmdline_user_args()
	var scene: PackedScene = load(args[0])
	var sheet: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(args[1]))
	var ch: Node2D = scene.instantiate()
	root.add_child(ch)
	# The nodes of the contract (docs/godot.md) first: a missing one ends the check, not the run.
	for n in ["Sprite", "Hitbox", "Hurtbox", "Points", "AnimationPlayer"]:
		if not ch.has_node(n):
			fault("the scene has no node " + n)
	if faults > 0:
		printerr("godot: %d differences" % faults)
		quit(1)
		return
	var player: AnimationPlayer = ch.get_node("AnimationPlayer")
	var sprite: AnimatedSprite2D = ch.get_node("Sprite")
	# The origin: the ground slice's pivot in its box, else the drawing box's bottom middle.
	var origin := Vector2.ZERO
	for s in sheet.meta.slices:
		var k: Dictionary = s["keys"][0]
		var b: Dictionary = k.bounds
		if s.name == "drawing" and origin == Vector2.ZERO:
			origin = Vector2(b.x + b.w / 2.0, b.y + b.h)
		if s.name == "ground":
			origin = Vector2(b.x + k.pivot.x, b.y + k.pivot.y)
	if not sprite.offset.is_equal_approx(-origin):
		fault("Sprite offset %s, origin %s" % [sprite.offset, origin])
	var hit: Array = ch.get_node("Hitbox").get_children().map(func(n): return n.name)
	var hurt: Array = ch.get_node("Hurtbox").get_children().map(func(n): return n.name)
	var frames: Array = sheet.frames
	var clips := 0
	var feet := 0
	for tag in sheet.meta.frameTags:
		clips += 1
		var clip: String = tag.name
		if not player.has_animation(clip):
			fault("no animation " + clip)
			continue
		var anim := player.get_animation(clip)
		var looped: bool = not tag.has("repeat")
		if (anim.loop_mode == Animation.LOOP_LINEAR) != looped:
			fault("%s: loop %s" % [clip, anim.loop_mode])
		var at := 0.0
		var events := 0
		for i in range(int(tag.from), int(tag.to) + 1):
			var f: Dictionary = frames[i]
			var k := i - int(tag.from)
			var dur: float = f.duration
			player.play(clip)
			player.seek((at + dur / 2.0) / 1000.0, true)
			if sprite.animation != StringName(clip) or sprite.frame != k:
				fault("%s %d: sprite shows %s %d" % [clip, k, sprite.animation, sprite.frame])
			var evs: Array = f.get("events", [])
			events += evs.size()
			var hits := evs.any(func(e): return String(e).begins_with("hit"))
			# Hit polygons are the JSON's hulls; hurt ones its hurtHulls (the body without the weapon).
			for group in [["Hitbox", hit, true, "hulls"], ["Hurtbox", hurt, false, "hurtHulls"]]:
				for jn in group[1]:
					var node: CollisionPolygon2D = ch.get_node("%s/%s" % [group[0], jn])
					var want := PackedVector2Array()
					var hulls: Dictionary = f.get(group[3], {})
					for key in hulls:
						if String(key).replace(".", "_") == String(jn):
							for p in hulls[key]:
								want.append(Vector2(p[0], p[1]) - origin)
					if want.size() < 3:
						want = PackedVector2Array()
					var got := node.polygon
					var same := got.size() == want.size()
					for c in range(mini(got.size(), want.size())):
						same = same and got[c].distance_to(want[c]) < 0.06
					if not same:
						fault("%s %d: %s/%s polygon %s, the JSON %s" % [clip, k, group[0], jn, got, want])
					var off: bool = want.size() < 3 or (group[2] and not hits)
					if node.disabled != off:
						fault("%s %d: %s/%s disabled %s" % [clip, k, group[0], jn, node.disabled])
			var points: Dictionary = f.get("points", {})
			for key in points:
				var m: Marker2D = ch.get_node("Points/" + String(key).replace(".", "_"))
				var want := Vector2(points[key][0], points[key][1]) - origin
				if m.position.distance_to(want) > 0.06:
					fault("%s %d: point %s at %s, the JSON %s" % [clip, k, key, m.position, want])
				# The origin is the ground between the feet: standing, they are on it.
				if clip.begins_with("idle") and String(key).begins_with("foot") and absf(m.position.y) > 5.0:
					fault("%s %d: %s %.1f px off the ground" % [clip, k, key, m.position.y])
				if clip.begins_with("idle") and String(key).begins_with("foot"):
					feet += 1
			at += dur
		# Every event a call on the method track.
		var calls := 0
		for t in anim.get_track_count():
			if anim.track_get_type(t) == Animation.TYPE_METHOD:
				calls += anim.track_get_key_count(t)
		if calls != events:
			fault("%s: %d event calls, the JSON %d events" % [clip, calls, events])
		if absf(anim.length - maxf(at, 1.0) / 1000.0) > 0.0005:
			fault("%s: length %f, the JSON %f" % [clip, anim.length, at / 1000.0])
	if clips == 0:
		fault("no clips")
	if args.size() > 2 and args[2] == "feet" and feet == 0:
		fault("no foot point in an idle clip to stand on")
	if faults == 0:
		print("godot: ok (%d clips, %d frames)" % [clips, frames.size()])
	else:
		printerr("godot: %d differences" % faults)
	quit(1 if faults > 0 else 0)
