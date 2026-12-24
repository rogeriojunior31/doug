# Doug in Godot: the contract

What `doug export --scene` writes and a Godot 4 game may rely on. A change to the meaning of
anything below raises `FORMAT` (`src/adapt/godot.rs` and `godot/addons/doug/doug_character.gd`
together; a test fails when they differ) and is in `CHANGELOG.md`. Adding a node, track or
metadata key that nothing read before does not raise it. Checked in Godot headless by
`tools/godot/check.sh` on every push (`.github/workflows/ci.yml`, Godot 4.8).

Format 1: written by the Doug after 0.2.2 (unreleased) and later.

## Files

| File | What it is |
|---|---|
| `OUT.doug.tscn` | the character, ready to instance or inherit |
| `OUT.tres` | its `SpriteFrames` on `OUT.png` (with `--scene`: without `points`, `areas`, `hulls`) |
| `OUT.json` | the Aseprite sheet everything was made from; it keeps every point and polygon |
| `OUT_n.tres`, `OUT_p.tres`, `OUT_fx.tres`, `OUT_mask.tres` | the side sheets, frame for frame as `OUT.tres` |
| `addons/doug/doug_character.gd` | the runtime script, written by `doug godot-init DIR` |

## Units

- **Position**: pixels of the drawing, x right, y down; 0,0 is where the character stands
  (`origin`: a model's `foot=`, the ground between its feet; else the drawing box's bottom
  middle). Set `position.y` to the floor for every character alike.
- **Time**: animations in seconds, each frame keyed at the sum of the durations before it;
  `--ticks 60` puts every frame on whole ticks of a game at 60 a second.
- **Frames**: frame indices from 0 within a clip, as the `AnimatedSprite2D` counts them.
- **Hit-stop**: milliseconds.

## The scene

| Node (path) | Type | Read or set by the game |
|---|---|---|
| `.` (the sprite's name) | `Node2D`, `DougCharacter` | `play(clip)`, `hitstop_ms(clip, frame)`, signal `doug_event(name, clip, frame)`; metadata `hitstop` (`{clip: {frame: ms}}`), `doug_format` (int), `doug_version` (string) |
| `Sprite` | `AnimatedSprite2D` | not playing, `centered = false`, `offset = -origin`; its `animation` and `frame` are set by the player |
| `Hitbox` | `Area2D` | a `CollisionPolygon2D` a hit joint (`--areas`, `game hit=`): `polygon` each frame; `disabled` false only on frames with an event starting `hit`, and on a frame with fewer than 3 corners always true |
| `Hurtbox` | `Area2D` | a `CollisionPolygon2D` a hurt joint (`--hurt`, `game hurt=`): the body without what the hit joints carry; on whenever it has 3 corners or more |
| `Points` | `Node2D` | a `Marker2D` a point (`--points`, `game points=`), moved each frame |
| `AnimationPlayer` | `AnimationPlayer` | an animation a clip, `loop_mode` 1 for a clip with `loop`; `callback_mode_process` physics |

Node names: `.`, `:`, `@`, `/`, `"` and `%` of a joint or point become `_` (`hand.R` is
`Hitbox/hand_R`).

Tracks of each animation, all discrete (`update` 1): `Sprite:animation`, `Sprite:frame`,
`Hitbox/J:polygon`, `Hitbox/J:disabled`, `Hurtbox/J:polygon`, `Hurtbox/J:disabled`,
`Points/P:position`, and a method track on `.` calling `_doug_event(name, frame)` on each event.

## In a game

- Inherit the scene (`New Inherited Scene`) and put the game's script on the root, extending
  `DougCharacter`; a `_ready` of its own calls `super()` so a stale runtime script is reported.
- Turn a character left with `scale.x = -1` on the root, never `flip_h`: the sprite, polygons and
  points turn together.
- Collision layers are the game's: say `Hitbox` on one layer, `Hurtbox` on another; a Hitbox that
  meets the other's Hurtbox is a hit, one that meets the other's Hitbox in its active window a
  parry.
- The scene never freezes by itself: on contact the game holds both fighters for
  `hitstop_ms(clip, frame)`.
- After updating Doug, run `doug godot-init` in the project again. A scene newer than the script
  says so in Godot's output: `... in format N; this script reads format M: run doug godot-init`.
