# game: a character for a game, from timing to the engine

The order: a body (`model`), clips with weights and hits, every clip checked, then the sheet.

1. Each attack clip: `weight=light|medium|heavy` on its line, the hitting frame `frame impact
   event=hit` (the weight's hit-stop and shake), the wind-up `frame anticipation`, `ease=back` on
   the recovery. Idle and guard: `breathe=chest`.
2. `require clips idle,walk,light,hurt` and `require event hit in light,heavy` at the top: `doug
   check` fails while the game would miss one (a clip with `dirs=` in each of its ways).
3. `doug check FILE --motion`: each clip's frames, length, dead hold, and what moves wrong; a
   blow's `startup, active, recovery` frames at 60 a second (active: from the first frame with an
   event `hit...` to the end of the last; hit-stop left out), the numbers a fighting game tunes.
4. `doug contact FILE`: `out/NAME/contact.png`, every clip in a row, each frame's ms, events framed
   yellow, the hitting frame red with its hit-stop. Look at it: is the hit where the game needs it?
5. The sheet: `doug export FILE --format aseprite -o OUT.json` and what the game reads:

    --trim                 frames cut to their pixels and packed (the JSON keeps the cell)
    --godot                also OUT.tres, a Godot 4 SpriteFrames (implies --trim): an animation a
                           clip, loops, ms; events, hitstop, frame_data (Vector3i startup,
                           active, recovery), points, areas, hulls as metadata; its origin
                           is the model's foot= (stand it at position.y = the floor)
    --scene [--hurt JOINT,...]   a ready Godot scene OUT.doug.tscn (implies --godot --hitstop
                           data, --hull 8): Sprite, Hitbox (--areas), Hurtbox (--hurt: the body
                           without what the hit joints carry; -NAME leaves a joint out) polygons,
                           Points (--points), an AnimationPlayer a clip; the game instances it,
                           calls play(clip) and listens to doug_event(name, clip, frame). Once
                           per project: `doug godot-init DIR` writes its script
    --hitstop data         hit-stops as data on the frame, not as repeated frames
    --ticks 60             every frame's time on whole ticks of a game at 60 a second, the clip's
                           time and its hits where they were: a 22 ms frame is not shown one
                           tick and then two, and none falls between two ticks unseen
    --points NAME,...      each frame's place of a model `point` (a blade's tip)
    --areas JOINT,...      hit areas as capsules round those joints' solids; --hull N: polygons
    --normals              OUT_n.png from the solids, for 2D lights
    --packed [--colours N] [--skins P,...]   one RGBA texture: palette index, normal, shine
    --mask JOINT,...       OUT_mask.png: what those joints carry; --weapon: it on its own atlas
                           (OUT_weapon.png and .json) to draw over the body exported without it
    --split-fx             effects (trails, sparks) on OUT_fx.png, off the body
    --palette all | --variant all    a sheet each colourway or version

6. Many sheets: a jobs file, a line each as typed after `doug` (`export ...`, `sprite ...`), run by
   `doug build JOBS [--jobs N] [--force]`: one process, every core, skipping what has not changed.
   `--watch` builds again on every save of a file a job reads: with the jobs file in the Godot
   project and `-o` into it, a saved `.char` is in the game in under a second (the editor
   reimports when you go back to it). A missing `-o` folder is made.

    game hit=JOINT,... hurt=JOINT,... points=NAME,... hull=N ticks=HZ
                           what --scene reads when its line does not say it (a flag wins), so
                           a job is `export FILE.char --scene -o art/NAME.json`

- A side-view game: `dirs=right` on the clips and the left side in Godot by `scale.x = -1` on the
  scene's root (never `flip_h`): half the sheet, and the polygons and points turn with it.

    sheet KEY [JSON]       a field written into the sheet as given, for the game's own use
    require colours N      at most N colours together (an indexed palette); check names pairs to merge

- `-o` names the JSON: `fighter.json` gives fighter.png, fighter.tres, fighter_n.png.
- A clip the game loops says `loop`; every other plays once and holds its last frame.
- Change the file, never the sheet: the next export replaces it.
