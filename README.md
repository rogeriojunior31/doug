<p align="center">
  <img src="docs/media/banner.png" alt="Eight characters made with Doug: an armoured castellan with a halberd, a hunter in a green coat with a rapier, a hooded pilgrim with a staff and lantern, a bell-warden friar with a bronze bell on a chain, and an ember monk with a quarterstaff, and a small night courier with a shock baton, a hooded wayfarer on a stag, and a lantern warden" width="760">
</p>

<h1 align="center">Doug</h1>

<p align="center">
  <b>Pixel-art characters and animations from plain text.</b><br>
  Write a character as a small text file. Doug shades it, rigs it, animates it and checks it like an artist would.
</p>

<p align="center">
  Stable Rust · no dependencies · Windows, Linux, macOS · PNG, GIF, sprite sheets, Aseprite JSON
</p>

---

## What it makes

Every picture on this page comes out of Doug from text files in this repo. Nothing was
touched up afterwards.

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

Whole scenes, characters and scenery on one clock: the duelist meets the Fen Wight
([`examples/scene/`](examples/scene), `doug scene`).

<p align="center">
  <img src="docs/media/cloister.gif" width="864" alt="A swamp at dusk with ruins and a lit lantern: a red-haired duelist walks in, a hunched creature in a bone mask claws at her, and two lunges bring it down in sparks, chips of bark and dust">
</p>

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

## One drawing, many colourways

<p align="center">
  <img src="docs/media/teams.png" width="560" alt="The hunter in four team colourways: green, crimson, slate and ochre">
</p>

```text
palette crimson coat=gen:#5e2228 lining=gen:#2f4a44
```

`doug sprite hunter.char --palette crimson` draws it; `doug export --palette all` writes a sheet per
colourway. Each one is regenerated with the same steps and hue shift, so every tone keeps its place.

## Lit by the engine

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

## How a character reads

A drawing is a grid of region chars, one per pixel. Materials are ramps, and a rig of bones moves
it. Clips are key poses:

```text
bone arm    arm    pivot=29,16.5 parent=hips tip=30.5,24.5 angles=32 light=key
bone rapier rapier pivot=34,31 parent=fore tip=34,52 steady angles=32

clip thrust canvas=96x62 at=5,3 loop
follow tail to=hips f=1.2 z=0.3 slack=3 behind
frame 300
  reach fore to=33,30
  pose rapier angle=-40
frame anticipation 250 from=previous
  pose hips by=-3,0
  pose rapier angle=-110
frame contact 67 hitstop=90 shake=1 from=previous
  pose hips by=3,2
  reach fore to=43,24
  pose rapier angle=-90 smear=ŝ depth=0.12
frame recovery tween=4 ease=out
  pose rapier angle=-40
```

From that, Doug:

- tweens the in-betweens with easing;
- rotates limbs with pixel-art rotation (angle sheets, so a blade stays one clean line at every angle);
- lags the coat tails on springs;
- holds the hit and shakes the frame;
- draws the smear.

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

## In five minutes

```sh
./install.sh                                # Linux, macOS (Windows: .\install.ps1 -AddPath); add --skill
                                            # (-Skill) for the agent skill; builds with cargo
mkdir -p out/try && cd out/try

# A whole character, then everything at once: one picture of all views and frames, a GIF a clip,
# and a list of what to fix. The language is on cards: doug spec start
doug new golem -o rocky.char
doug make rocky.char                        # look at out/rocky/look.png, edit, make again
doug make rocky.char --variant all          # every version of it side by side: out/rocky/cast.png
doug new hound -o fox.char                  # walks in 4 directions from one clip; or duelist (a person), shrine (scenery), burst (an effect), alchemist (hooded, two daggers)
claude mcp add doug -- doug mcp             # or: an agent draws and sees the picture in the chat

# Or a small drawing made of pixels, one command at a time
cp ../../skills/doug-sprites/starter/goblin.char imp.char     # a small character to start from
cp ../../examples/vults/vults.style .                          # the style it names
doug sprite imp.char -o imp.png --scale 10                     # draw it
doug sprite imp.char --grid -o imp.grid.txt                    # its rows, one char per pixel, to edit
doug sprite imp.char --clip idle -o imp_idle --scale 6         # its idle clip: .png, .json, .gif, .txt
doug scene ../../examples/scene/cloister.scene -o duel.gif     # characters and scenery on one picture
doug watch imp.char --clip idle -o imp_idle.gif --scale 6     # re-render on every save (Ctrl-C to stop)
doug sprite ../../examples/artist/hunter.char --every-clip -o clips   # every clip, as text
doug lint imp.char --clips                                     # the artist's checks, every frame
doug check imp.char --motion                                   # pops, jumps, frozen idles
doug export imp.char --format aseprite -o imp_sheet.json       # a sheet for a game engine
cd ../../examples/artist
doug sprite hunter.char --palette crimson -o ../../out/try/red.png --scale 6     # a colourway
doug sprite castellan.char --light all -o ../../out/try/lit.png --scale 4        # as drawn, day, dusk, night, neon
doug sprite monk.char --clip idle --water -o ../../out/try/pond.gif --scale 5    # at a pond's edge
doug export courier.char --format aseprite --normals --split-fx -o ../../out/try/courier.json  # + normals and effects sheets
cd ../../out/try
doug new ../../examples/vults/humanoid.char --set name=hero --set head=head-condor --set weapon=spear -o hero.char
```

To draw with an AI agent, the [agent skill](skills/doug-sprites/SKILL.md) gives the same workflow
step by step: a starter, the make-and-look loop, clips, versions and export.

## What is in the repo

| Path | What |
|------|------|
| `examples/artist/` | The castellan, the hunter, the pilgrim, the bell-warden friar, the ember monk, the night courier, the wayfarer on a stag, the lantern warden and the verdigris alchemist (a posed model): original characters held to the quality bar of the best hand-made pixel art |
| `examples/vults/` | 30 hand-drawn warriors with all their clips, a humanoid template and a part library |
| `tools/artist/` | The scripts that paint the artist characters ([how to change one](tools/artist/README.md)) |
| `examples/rig/` | A small rigged figure to learn bones and IK on |
| `skills/doug-sprites/` | The agent skill and a starter character |
| `tests/sprites/` | Recorded drawings and clips: every frame is checked pixel for pixel |

## Documentation

- [Sprites](docs/sprites.md): every file, line, operation and command
- [References](docs/references.md): the games and craft Doug learns from, and what it takes from each
- [Roadmap](docs/roadmap.md): the next tasks as briefs, milestones, what is done
- [Engine plan](docs/engine-v2.md): the design and its checks
- [Architecture](docs/architecture.md): modules and how a frame is made
- [Development](docs/development.md): build, tests, and what the regression check guarantees
- [CHANGELOG](CHANGELOG.md)

The pictures on this page are rebuilt with `bash tools/doug/readme_media.sh`.

## License

MIT. See [LICENSE](LICENSE).
