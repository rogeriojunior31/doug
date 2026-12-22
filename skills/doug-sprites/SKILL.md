---
name: doug-sprites
description: Make, animate, check and export pixel-art characters, creatures, animals, props, scenery and effects with Doug (.char text files; doug make, spec, new, export, mcp). Use when asked to draw a sprite or pixel art, give one clips (idle, walk, attack, hurt, death), make versions of one (colours, sizes, gear), make an explosion or a flame, or export a sheet for a game engine or Aseprite.
---

# Making pixel art with Doug

A character is a `.char` text file. You describe a body as **joints and simple solids**, pose it with
**stances**, and put stances in **clips**; Doug draws it at final size from any side, shades it with
your colours, and lists what an artist would fix. You **look at the picture** and change the file.
The picture is the only real check of how it looks: a report with nothing failing can still be ugly.

`doug help` must answer. If it does not, run `install.sh` or `install.ps1` from the Doug checkout or
download (or `cargo build --release` there, and call `target/release/doug`). With the `doug` MCP
server, use `doug_spec`, `doug_new`, `doug_make` and `doug_export` in place of the commands below:
`doug_make` returns the picture itself.

## 1. Read the cards

```sh
doug spec start
doug spec model
doug spec stance
```

Read `clip` before animating, `item` for effects, `colour` for ramps, `cast` for versions, and `fix`
when a message is unclear. The cards are the language; do not guess a line that is not on one.

**Done when** you can say which joints and solids your subject needs, and its size in pixels.

## 2. Start from the nearest whole file

| You want | Start |
|---|---|
| A creature or a big heavy body | `doug new golem -o NAME.char` |
| An animal on four legs | `doug new hound -o NAME.char` |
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

**Done when** you have looked at every frame of every clip, and the loop's last frame leads into
its first.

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
a version, `--normals` a normal map. More: [export.md](reference/export.md).

**Done when** the files exist and you have looked at the sheet.

## 7. A scene

To see it in its place, with others and scenery, write a `.scene` file (`doug spec scene`):

```sh
doug spec scene
```

`doug scene FILE.scene -o OUT.png` shows twelve moments, `-o OUT.gif` plays it. Give every file in it
one `pitch`.

**Done when** the figures stand apart from the ground at a glance, and a blow and its hurt land on
the same frame.

## More

- [reference/model.md](reference/model.md): bodies from solids, in order, and what goes wrong.
- [reference/motion.md](reference/motion.md): timing and clip recipes for drawings made by hand (groups, bones).
- [reference/quality.md](reference/quality.md): each check and the pixel-art rule behind it.
- [reference/rows.md](reference/rows.md), [reference/drawing.md](reference/drawing.md): pixels by hand.
- [reference/templates.md](reference/templates.md): templates and part libraries.
- `docs/sprites.md` in the Doug checkout: every line and option.

If you changed Doug itself, `bash tools/doug/regress.sh` in the checkout must end `all checks passed`.
