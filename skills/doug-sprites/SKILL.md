---
name: doug-sprites
description: Make, animate, check and export pixel art with Doug - characters, creatures, animals, props, scenery, effects and whole scenes (.char and .scene text files; doug make, scene, spec, new, export, mcp). Use when the user asks for a sprite, pixel art, a game character or enemy, an animation (idle, walk, attack, hurt, death), versions of one (colours, sizes, gear), an explosion or a flame, a scene or GIF with several characters, or a sheet for a game engine or Aseprite, even when they do not name Doug.
---

# Making pixel art with Doug

A character is a `.char` text file. You describe a body as **joints and simple solids**, pose it with
**stances**, and put stances in **clips**; Doug draws it at final size from any side, shades it with
your colours, and lists what an artist would fix. You **look at the picture** and change the file.
The picture is the only real check of how it looks: a report with nothing failing can still be ugly.

## With the user

The user wants a picture, not a file format.

- "Draw me a fox" is enough to begin. Choose the size, colours and clips yourself (a character for a
  game: about 48 pixels tall, an idle and a walk) and say what you chose in one line. Ask first only
  when the request could mean two very different things.
- Talk about the drawing ("the tail now swings behind the body"), not about joints and stances.
- They can watch and point: offer the live page once when you start (`doug_live`, or `doug live` left
  running in the background). They paint over what is wrong, on one frame or several, and write why; `doug_make` and `doug make`
  end with the notes that wait. Do each, look at that frame, then answer it in their language
  (`doug_notes` with `done`, or `doug notes FILE.char --done N "what you changed"`).
- After the first version that reads well, show it: the full path of the GIF, and an offer of two or
  three changes. Then change what they ask and show it again.

## Which way in

- The `doug_make` tool is there (the `doug` MCP server): use `doug_spec`, `doug_new`, `doug_make`,
  `doug_look`, `doug_contact`, `doug_scene`, `doug_read`, `doug_live`, `doug_notes`, `doug_export` and `doug_build` in place of the commands below. `doug_make` with
  `edits` changes the file and returns the picture in one call.
- `doug help` answers in a terminal: use the commands below, and open the pictures they write.
- Neither: run `install.sh` or `install.ps1` from the Doug checkout or download (or `cargo build
  --release` there, and call `target/release/doug`), then `doug setup` for the MCP server.

## Find what you need

Read only what the task needs: the row, then its cards and its file. A line on no card does not
exist; do not guess one.

| The task | Cards (`doug spec`) | Read | Run |
|---|---|---|---|
| A new character, creature or animal | `start`, `model`, `stance` | [model.md](reference/model.md) | steps 2 and 3 below |
| Animate it | `clip`, `frame` | [model.md](reference/model.md), "Clips of a model" | step 4 |
| A fighter or enemy for a game, its sheet, Godot | `game`, `clip` | [game.md](reference/game.md), [export.md](reference/export.md) | `doug contact`, `doug export --godot` |
| A whole cast for a game | `game`, `cast` | [game.md](reference/game.md), "A whole cast" | `scripts/review-cast.sh`, `scripts/export-cast.sh` |
| Versions: colours, gear, sizes, a crowd | `cast`, `colour` | [templates.md](reference/templates.md) | `doug make --variant all`, `--each`, `--pick` |
| Gear shared by many bodies; taller or stockier ones | `model` (`part`, `use`, `build`) | [model.md](reference/model.md) | |
| An effect: fire, blast, magic | `item`, `clip` | | `doug new burst` |
| Under 30 px, pixels by hand, bones over a drawing | `rows`, `rig` | [rows.md](reference/rows.md), [drawing.md](reference/drawing.md), [motion.md](reference/motion.md) | |
| Several characters and scenery on one picture | `scene` | step 7 below | `doug scene` |
| A fault you do not understand | `fix` | [quality.md](reference/quality.md) | `doug look` |

## 1. Read the cards

```sh
doug spec start
doug spec model
doug spec stance
```

Read `clip` before animating, `item` for effects, `colour` for ramps, `cast` for versions, `scene` for
several characters on one picture, `game` for a game's character and its sheet, and `fix` when a
message is unclear. The cards are the language; do not guess a line that is not on one.

**Done when** you can say which joints and solids your subject needs, and its size in pixels.

## 2. Start from the nearest whole file

| You want | Start |
|---|---|
| A creature or a big heavy body | `doug new golem -o NAME.char` |
| An animal on four legs for a game (wolf, boar, stag: idle, walk, bite, pounce, hurt, die) | `doug new beast -o NAME.char` |
| An animal on four legs, every line its own | `doug new hound -o NAME.char` |
| A person whose face and hair show, or a hero for a game seen from above (`--variant above`) | `doug new duelist -o NAME.char` |
| A hooded or masked person, with weapons | `doug new alchemist -o NAME.char` |
| A prop or a piece of scenery | `doug new shrine -o NAME.char` |
| An effect: fire, blast, smoke, magic | `doug new burst -o NAME.char` |
| Under 30 pixels tall, a template, or a sheet to import | pixels by hand: [rows.md](reference/rows.md) |

```sh
doug new hound -o fox.char
doug make fox.char
```

The starter shows how the parts fit. Your subject is your own: change its size, proportions, solids,
colours and stances until nothing of the starter's look is left. When none is near (a crab, a
bird, a machine), write the file from nothing, with the lines of the closest one as a guide.

## 3. The loop

```sh
doug make fox.char --clips idle
```

1. Open `out/fox/look.png` (every view, every frame). Say what you see: does the shape read as the
   subject? where are the eyes? does a limb cross the body? is anything cut off, lost or floating?
2. Read the list. Each fault gives its place, the **solids it is on**, and how to fix it;
   `out/fox/fix.png` marks the pixels. `fail` must go; a `warn` is worth a look, not always a change.
3. Change the file, a few lines at a time, and make again.

```sh
doug notes fox.char
```

prints what the user marked on the live page, when they use it.

Work in this order, looking at each: trunk, head and limbs in the front, side and three-quarter
views; then clothes and gear; then stances; then clips. More on each: [model.md](reference/model.md).

**Done when** `doug make` says `nothing fails`, and you have opened the last `look.png` and would
show it to someone.

## 4. Clips

An idle breathes (two stances, no picture over 300 ms). A walk is four stances: contact, passing,
contact, passing, each `tween=2`, the first one too so the loop closes. A strike is a wind-up held,
one or two fast frames, a contact with `hitstop=`, a recovery. `size` squashes and stretches. The
timing of each kind: [model.md](reference/model.md), "Clips of a model".

For a game that shows every side, `dirs=4` or `dirs=8` on the `clip` line makes a clip a way from the
one you wrote (`doug spec clip`); look at `out/NAME/CLIP-ways.png`.

To check every clip's timing at once, `doug contact fox.char` writes `out/fox/contact.png`: each
frame with its ms, events framed yellow, the hitting frame framed red with its hit-stop.

Then go through each clip up close, 4 frames at a time, until it names no next frames:

```sh
doug look fox.char --clip idle --frames 0-3
```

Open the picture it names. Beside each frame, what moved is green (new), red (gone) or yellow (another
tone), and what stood still is dark. Ask of each: does the whole body move together, or does half of
it stay behind? does each part follow the one it hangs from? does anything jump, or vanish? The small
pictures of `look.png` hide these, and the checks do not see them all.

**Done when** you have looked at every frame of every clip this way, and the loop's last frame leads
into its first.

## 5. Versions

`slot`, `palette` and `variant` lines make a cast from one file (`doug spec cast`):

```sh
doug make fox.char --variant all
```

**Done when** you have looked at `out/fox/cast.png` and no version fails.

## 6. Export

```sh
doug export fox.char --format aseprite -o fox.json
```

Writes `fox.png` beside its JSON (a row a clip, frame tags, durations). `--variant all` writes a sheet
a version, `--normals` a normal map, `--godot` a Godot 4 `SpriteFrames` (`fox.tres`). More: [export.md](reference/export.md).
For a game, the whole way from clips to the engine, and a whole cast at once: [game.md](reference/game.md).

**Done when** the files exist and you have looked at the sheet.

## 7. A scene

To see it in its place, with others and scenery, write a `.scene` file (`doug spec scene`):

```sh
doug new shrine -o shrine.char
cat > night.scene <<'END'
scene night 160x90
back #2c3a34
use fox fox.char
use shrine shrine.char
put shrine 110,50 clip=burn shadow=12
actor fox 40,76 shadow=12
  play walk-right times=3 to=100,76
dusk #7080a8
lamp 110,50 r=70 #ffe2ac
END
doug scene night.scene -o night.png
doug scene night.scene -o night.gif
```

The PNG is twelve moments to look over, the GIF plays it. Give every file in it one `pitch`.

**Done when** the figures stand apart from the ground at a glance, and a blow and its hurt land on
the same frame.

## More

- `doug setup` prints how to connect Claude, Cursor, VS Code, Codex, Antigravity or another app to the MCP server.
- [reference/game.md](reference/game.md): a character for a game, from timing to Godot; `scripts/` checks and exports a cast.
- [reference/model.md](reference/model.md): bodies from solids, in order, and what goes wrong.
- [reference/motion.md](reference/motion.md): timing and clip recipes for drawings made by hand (groups, bones).
- [reference/quality.md](reference/quality.md): each check and the pixel-art rule behind it.
- [reference/rows.md](reference/rows.md), [reference/drawing.md](reference/drawing.md): pixels by hand.
- [reference/templates.md](reference/templates.md): templates and part libraries.
- `docs/sprites.md` in the Doug checkout: every line and option.

If you changed Doug itself, `bash tools/doug/regress.sh` in the checkout must end `all checks passed`.
