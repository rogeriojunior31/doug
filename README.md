<p align="center">
  <img src="docs/media/banner.png" alt="Eight characters made with Doug: an armoured castellan with a halberd, a hunter in a green coat with a rapier, a hooded pilgrim with a staff and lantern, a bell-warden friar with a bronze bell on a chain, and an ember monk with a quarterstaff, and a small night courier with a shock baton, a hooded wayfarer on a stag, and a lantern warden" width="760">
</p>

<h1 align="center">Doug</h1>

<p align="center">
  <b>Ask for a pixel-art character. Get it drawn, animated and ready for a game.</b><br>
  Doug turns small text files into sprites, clips and scenes, and checks them like an artist would.<br>
  An AI agent writes the files for you, or you do.
</p>

<p align="center">
  Windows, Linux, macOS · one program, no dependencies · PNG, GIF, sprite sheets, Aseprite JSON
</p>

<p align="center">
  <img src="docs/media/cloister.gif" width="864" alt="A swamp at dusk with ruins and a lit lantern: a red-haired duelist walks in, a hunched creature in a bone mask claws at her, and two lunges bring it down in sparks, chips of bark and dust">
</p>

Every picture on this page comes out of Doug from text files in this repo. Nothing was touched up
afterwards. This one is [`examples/scene/`](examples/scene): two characters, a set of ruins and what
the blows leave.

## Start

**1. Install.** One line, in a terminal:

```sh
# Windows (PowerShell)
powershell -ExecutionPolicy Bypass -c "irm https://github.com/rogeriojunior31/doug/releases/latest/download/doug-installer.ps1 | iex"
# Linux, macOS
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/rogeriojunior31/doug/releases/latest/download/doug-installer.sh | sh
```

Or with Scoop, winget or cargo, and how to update: [getting started](docs/getting-started.md#1-install).
`doug update` installs a newer release; a command says once a day when one is out.

**2. Connect the app you talk to.**

```text
doug setup claude             Claude Code: the agent skill and the MCP server, done for you
doug setup agy                Antigravity: the agent skill and the MCP server, done for you
doug setup                    what to paste for Claude Desktop, Cursor, VS Code, Codex and others
```

**3. Ask, in your own words**, in a new session:

> Draw me a fat orange cat with a crown, standing and walking.

> Make a skeleton knight for a game seen from above: idle, walk, attack and death, 4 directions.

> Put them in a scene at night, by a lantern.

<p align="center">
  <img src="docs/media/cat_idle.gif" width="200" alt="A fat orange cat with a gold crown breathing and blinking">
  <img src="docs/media/cat_walk.gif" width="200" alt="The same cat walking">
</p>

That cat is the answer to the first line, by an agent that had only the MCP server: five drawings,
about a minute ([`examples/asked/cat.char`](examples/asked/cat.char)).

The agent draws, looks at the picture, fixes what is wrong and tells you where the GIF is. Then ask
for changes as you would to an artist. The [getting started guide](docs/getting-started.md) has each
app step by step, where the files are, and what to do when something fails.

### Watch it being drawn, and point at what is wrong

Say "open the live page", or run `doug live` in the folder. It follows the agent from the first sketch
to the last clip: play and step through frames, put any earlier version beside the present one, and
paint over what is wrong to leave a note, on one frame or several. The agent gets the clip, the frames,
the area and the materials in it, and its answer shows on the page. It runs on your computer only.

The agent looks closely too: `doug look` shows it a few frames large, with what moved between them, so
it can find a body that comes apart before you do.

<p align="center">
  <img src="docs/media/live.png" width="860" alt="The live page: a friar's attack stopped on frame 10 with a note on his belt, the frames below with their times, and three versions of the file">
</p>

### Or in a terminal

```sh
doug new hound -o fox.char            # a whole animal to change; also golem, duelist, alchemist, shrine, burst
doug make fox.char                    # out/fox/look.png: every view and frame; a GIF a clip; what to fix
doug live                             # a page that shows every change, with notes and versions
doug spec start                       # the language, on short cards
doug export fox.char --format aseprite -o fox.json   # a sheet for a game engine
```

## What a character is

A text file: colours, a body of simple solids on joints, poses, and clips made of poses. This is a
whole one, and what it draws:

<p align="center">
  <img src="docs/media/slime.gif" width="240" alt="A small green slime with two dark eyes rising and settling">
</p>

```text
sprite slime 24x20
ink #14121a
pass outline mode=selective soften=0.0 tones=1
ramp jelly gen=#3f9a6a steps=5 hue=30 sat=0.4 spread=0.44

model foot=12,16 pitch=10
  joint body 0,0,0
  joint face body 0,6,4
  solid body jelly ball 0,4.4,0 r=8.2,6.4,7
  cut box 0,-2,0 size=30,4,30
  solid face #14121a limb 2.6,4.8,6.6 2.6,6.4,6.4 r=1 mirror
  stance rest
  stance tall from=rest
  move face 0,1,0
  move body 0,1,0
  show main stance=rest yaw=12
end

clip idle loop
frame 200
  stance rest yaw=12
frame 200
  stance tall
end
```

Doug draws it at its final size from any side, shades it with ramps whose hue shifts from shadow to
light, outlines it, and makes the in-betweens. `dirs=4` on a clip draws it from four sides. Small
drawings can also be [pixels by hand](skills/doug-sprites/reference/rows.md), moved by a rig of bones.

| You want | Look at |
|---|---|
| Colours, sizes and gear of one character | `variant` lines: `doug spec cast` |
| Several characters in a place, with light and blows | `doug spec scene` |
| Fire, smoke, sparks, slashes | `doug spec item`, `doug new burst` |
| A sheet, normal maps, effects apart | [Adapters](docs/sprites.md#adapters) |

## Gallery

<table>
  <tr>
    <th>Castellan</th>
    <th>Hunter</th>
    <th>Pilgrim</th>
    <th>Friar</th>
  </tr>
  <tr>
    <td><img src="docs/media/castellan_attack.gif" width="210" alt="The castellan winds up and strikes with his halberd"></td>
    <td><img src="docs/media/hunter_thrust.gif" width="210" alt="The hunter lunges with his rapier"></td>
    <td><img src="docs/media/pilgrim_attack.gif" width="210" alt="The pilgrim swings his staff"></td>
    <td><img src="docs/media/friar_attack.gif" width="210" alt="The bell-warden friar swings his great bronze bell on a chain"></td>
  </tr>
  <tr>
    <td align="center"><sub>attack: anticipation, hit-stop, cloak on a bone</sub></td>
    <td align="center"><sub>thrust: key poses, coat tails on springs</sub></td>
    <td align="center"><sub>attack: smear, two-beat recovery</sub></td>
    <td align="center"><sub>attack: 20-frame bell arc, hit-stop, sparks and ring</sub></td>
  </tr>
  <tr>
    <td><img src="docs/media/castellan_walk.gif" width="210" alt="The castellan walks"></td>
    <td><img src="docs/media/hunter_dash.gif" width="210" alt="The hunter dashes, leaving afterimages"></td>
    <td><img src="docs/media/pilgrim_idle.gif" width="210" alt="The pilgrim breathes, his lantern swaying"></td>
    <td><img src="docs/media/friar_idle.gif" width="210" alt="The bell-warden friar kneels in vigil beside his bronze bell"></td>
  </tr>
  <tr>
    <td align="center"><sub>walk</sub></td>
    <td align="center"><sub>dash: afterimages</sub></td>
    <td align="center"><sub>idle</sub></td>
    <td align="center"><sub>kneeling idle</sub></td>
  </tr>
</table>

Fast action at 36 pixels: the night courier dashes, slashes in one frame, and rolls.

<p align="center">
  <img src="docs/media/courier_dash.gif" width="200" alt="The courier dashes forward leaving cyan afterimages">
  <img src="docs/media/courier_slash.gif" width="200" alt="The courier slashes with a shock baton: one frame of contact, a cyan arc and a burst">
  <img src="docs/media/courier_roll.gif" width="200" alt="The courier tucks and rolls forward">
</p>

A party member at 40 pixels: the ember monk turns around, attacks with a clear contact frame (the
cue a player times a press on), and is relit by the engine at day, dusk, night and neon.

<p align="center">
  <img src="docs/media/monk_turn.gif" width="200" alt="The monk turns: front, side, back">
  <img src="docs/media/monk_attack.gif" width="200" alt="The monk swings his quarterstaff; the contact frame flashes with a burst and a ring">
  <img src="docs/media/monk_hurt.gif" width="200" alt="The monk is struck and knocked back a step">
</p>
<p align="center">
  <img src="docs/media/monk_light.png" width="560" alt="The monk as drawn, then relit at day, dusk, night and neon">
</p>

A tactics unit at 32 pixels: the lantern warden, drawn in the two diagonal facings a battle map
uses and mirrored to the other two, in four teams that are palette rows of one drawing; it walks,
casts (the lantern's light flares) and takes a hit:

<p align="center">
  <img src="docs/media/warden_board.png" width="300" alt="The lantern warden in four facings and four team colours">
  <img src="docs/media/warden_walk.gif" width="170" alt="The warden walking">
  <img src="docs/media/warden_cast.gif" width="170" alt="The warden raising the lantern, its light flaring">
  <img src="docs/media/warden_hit.gif" width="170" alt="The warden knocked back by a hit">
</p>

A rider at 26 pixels: the wayfarer gallops a stag over still water, its reflection rippling, by
day and by night.

<p align="center">
  <img src="docs/media/rider_gallop_day.gif" width="260" alt="A hooded rider gallops a stag over water by day, the reflection rippling">
  <img src="docs/media/rider_gallop_night.gif" width="260" alt="The same gallop by night">
</p>

The same engine drives a real game's roster. Here is one of the 30 warriors in `examples/vults/`:

<p align="center">
  <img src="docs/media/knight_motion_idle.gif" width="200" alt="A knight standing guard">
  <img src="docs/media/knight_motion_run.gif" width="200" alt="The knight running">
  <img src="docs/media/knight_motion_slash.gif" width="200" alt="The knight slashing with his sword">
</p>

### One drawing, many colourways

<p align="center">
  <img src="docs/media/teams.png" width="560" alt="The hunter in four team colourways: green, crimson, slate and ochre">
</p>

```text
palette crimson coat=gen:#5e2228 lining=gen:#2f4a44
```

`doug sprite hunter.char --palette crimson` draws it; `doug export --palette all` writes a sheet per
colourway. Each one is regenerated with the same steps and hue shift, so every tone keeps its place.

### Lit by the engine

<p align="center">
  <img src="docs/media/light.png" width="620" alt="The castellan as drawn, then relit at day, dusk and night, and its normal map">
</p>

`doug sprite castellan.char --light all` previews the light: day, dusk, night and neon, a rim on the
edge away from the light (`--rim #rrggbb` for any colour), and every `glow` colour pooling its light
on what lies near it, a lantern further than an eye:

<p align="center">
  <img src="docs/media/neon.png" width="620" alt="The knight, the warden and the courier as drawn, then at day, dusk, night and neon: the eye, lantern and baton light what is near them">
</p>

`--normals` gives the normal map that
engines with 2D lights read, frame for frame in `doug export --normals`, and `doug export
--split-fx` puts smears, sparks and dust in a sheet of their own, so the engine can light or tint
them apart.

`--gradient` recolours a whole drawing through one ramp by its values (ember, jade, a curse, frost),
so the form the artist shaded stays and only the mood changes; `--mirror` turns it to face left:

<p align="center">
  <img src="docs/media/gradient.png" width="700" alt="The castellan as drawn, mirrored, and through ember, jade, cursed and frost gradient maps">
</p>

`--upscale 2` doubles a sprite or a whole sheet with MMPX, a pixel-art-aware scaler: diagonals and
curves come out smooth instead of in 2x2 stairs, and no colour is added (nearest on the left, MMPX
on the right):

<p align="center">
  <img src="docs/media/mmpx.png" width="620" alt="The castellan's helm and plume at 2x: nearest pixel on the left, MMPX on the right">
</p>

`--water` stands a drawing or a clip at a pond's edge, its reflection rippling frame to frame:

<p align="center">
  <img src="docs/media/water.png" width="420" alt="The castellan at a pond's edge, its reflection rippling, by day and by night">
</p>

## Made the way artists make it

Doug follows the craft of hand-made pixel art, not a filter over a render.

<table>
  <tr>
    <td width="33%"><img src="docs/media/rim_before_after.png" alt="Before and after a rim light on the three characters"></td>
    <td width="33%"><img src="docs/media/aa_before_after.png" alt="Before and after selective anti-aliasing on hood, helm and collar"></td>
    <td width="33%"><img src="docs/media/folds_before_after.png" alt="The pilgrim's robe before and after folds as shaped clusters"></td>
  </tr>
  <tr>
    <td align="center"><sub><b>Rim light</b>: the edge away from the key lights up, setting the figure off a dark ground</sub></td>
    <td align="center"><sub><b>Selective anti-aliasing</b>: one in-between tone at a curve's stair, taken from the palette</sub></td>
    <td align="center"><sub><b>Folds as clusters</b>: a lit ridge and its trough, widening to the hem</sub></td>
  </tr>
</table>

- **Shading**:
  - hue-shifted ramps generated in Oklab;
  - selective outlines that take a light material's darkest step;
  - clusters, not noise;
  - lit sides mirrored to face the key light as a limb turns.
- **Motion**:
  - key-pose kinds with sensible timings (anticipation, contact, stretch, recovery);
  - hit-stop and screen shake;
  - two-bone IK;
  - springs for cloth, hair and plumes;
  - afterimages and smears.
- **Checks that catch what an artist would**:
  - `doug lint` flags orphan pixels, speckle, jaggies, banding, pillow shading and too many colours, in every frame of every clip;
  - it also checks readability: a head too small for a face, a silhouette that is a blob, and edges lost on the background (`--ground #rrggbb`);
  - `doug check` flags a weapon hidden behind the body or off its angle sheet, a trunk that pops between frames, a head that jumps, and an idle that freezes;
  - a clip that breaks a check on purpose (a roll turns the whole body) says so in the file, with the reason: `lint allow motion roll because ...`.
- **Output for engines**:
  - Aseprite sheets and app sheets;
  - a normal map per frame;
  - the effects layer apart;
  - colourways of one drawing (`palette`).

## What is in the repo

| Path | What |
|------|------|
| `examples/scene/` | The duel in the drowned cloister: the Fen Wight, the ruins, the ground and the effects |
| `examples/asked/` | What an agent made from one line of a user |
| `examples/artist/` | Nine original characters held to the quality bar of the best hand-made pixel art |
| `examples/vults/` | 30 hand-drawn warriors with all their clips, a humanoid template and a part library |
| `examples/rig/` | A small rigged figure to learn bones and IK on |
| `skills/doug-sprites/` | The agent skill and the starters (`doug setup claude` installs it) |
| `tools/artist/` | The scripts that paint the artist characters ([how to change one](tools/artist/README.md)) |
| `tests/sprites/` | Recorded drawings and clips: every frame is checked pixel for pixel |

## Documentation

- [Getting started](docs/getting-started.md): install, connect an app, ask, find the files, fix problems
- [Sprites](docs/sprites.md): every file, line, operation and command
- [References](docs/references.md): the games and craft Doug learns from, and what it takes from each
- [Architecture](docs/architecture.md), [development](docs/development.md) and [roadmap](docs/roadmap.md): for those who work on Doug
- [CHANGELOG](CHANGELOG.md)

The pictures on this page are rebuilt with `bash tools/doug/readme_media.sh`.

## License

MIT. See [LICENSE](LICENSE).
