# Characters made as models

Full reference: `docs/sprites.md`, "Models". A `model` block describes a character as **joints**
and **simple solids** instead of rows of pixels. Doug poses it, draws it at final size from any
side and shades it with the file's ramps; the style passes, `doug lint`, clips and exports then
work as on a drawn character. Choose it for a character that turns, has several views or fights in
big poses. Choose rows ([drawing.md](drawing.md)) under about 30 pixels tall, where each pixel is a
decision.

## Start

Whole files to start from: `golem` (below), `duelist`, `hound`, `shrine`, `burst`, `alchemist`.

```sh
doug spec model
doug spec stance
doug new golem -o golem.char
doug make golem.char
```

`doug new alchemist` gives a person with two weapons instead. `make` writes `out/golem/look.png`
(every view and frame: open it after each change), a GIF a clip and `fix.png` (the pixels it found,
framed), and prints what to fix, worst first. It exits non-zero while something fails.

## The order of work

1. **Measure.** x is to the character's left, y up, z the way it faces; the unit is a pixel; 0,0,0
   is the ground between the feet. Decide the height, then the head, shoulders, hips and knees.
2. **Joints**, parents first: hips, chest, head, `arm.L` `elbow.L` `hand.L`, `thigh.L` `shin.L`
   `foot.L`. Write one side with `mirror`. Feet are `steady`; a hand that holds a weapon gets
   `axis=` along it.
3. **Big solids** (trunk, head, limbs), then look at front, side and three-quarter views. Fix the
   silhouette before any detail: `doug sprite FILE --silhouette -o s.png --scale 4` fills it black,
   and a cast's characters should each be told apart by that alone.
4. **Clothes and gear**: `cloth` for skirts, coats and capes, `cut` for hood openings and coat
   fronts, `blade` for weapons. A detail under 1.5 pixels disappears.
   Hair is a ball with `strands=9` cut back over the brow; a braid or cape hangs from a `loose=1`
   joint with `axis=` the way it falls, and swings by itself in clips.
   Draw eyes and mouth with `face` (front, quarter, side), not with small solids: lashes in the hair's
   darkest tone, eyes 2 px (white and iris), a mouth 2 px in a dark warm tone (the hair's, not the skin's: the chin is in shade). Then one with
   closed eyes for a blink in the idle and one with an open mouth for the strike. Look at each at
   `doug sprite FILE --view front -o f.png --scale 10`.
5. **Stances**, one at a time, looking at each. `reach` puts hands and feet on points; `aim` points
   the weapon; `turn` leans (first), twists (second) and tilts (third) the trunk, in degrees.
6. **Clips** of stances: an anticipation held, one or two fast in-betweens, the contact with
   `hitstop=`, a held follow-through, a slower recovery.

   Gear several bodies share goes in a parts file (`part sallet` ... `end part`, its solids round
   `@` at 0,0,0), read with `include helms.char` inside the model and worn with
   `use sallet on=head` (`scale=1.2`, `at=0,1,0` to fit another head). With `slot helm sallet` and
   `use ${helm} on=head`, `doug make FILE --each helm=sallet,kettle --each palette=a,b --pick 4
   --seed 1` makes 4 of the mixes, the same 4 for the same seed.
   A body of another build from the same file: `build shin.L long=1.2 mirror` (the bone that ends
   at the joint: here the thigh), `build arm.L wide=1.3 mirror` (shoulders), `build chest thick=1.25`;
   the solids follow and the feet stay down. Write the reaches from joints, hands from the chest
   (`reach hand.R chest+-13,-1,4`) and feet from their own rest (`reach foot.L foot.L+0,0,10`):
   the same point drawn, and on a taller build the guard keeps its shape, where a fixed point
   would drop the hands.

   An animal on four legs: `doug new beast` (a wolf on `doug:quadruped`, Doug's own skeleton,
   and `doug:quadruped-clips`: idle, walk, bite, pounce, hurt, die). Keep the `include` lines;
   change its solids and colours, and `build` it into another animal (`build shin.L long=.7
   mirror` and the same for `paw.L`, `wrist.L`, `hand.L`: short legs; `build head long=1.5`: a
   long neck). `doug spec quadruped` lists the joints and stances to write solids for.

7. **Versions** (`doug spec cast`): `slot`, `palette` and `variant` lines make a whole cast from one
   file: `doug make golem.char --variant all`, then look at `out/golem/cast.png`.

## Clips of a model

| Clip | Stances and timing |
|---|---|
| Idle, `loop` | rest, breathe: 140 ms, 260 `tween=1`, 160 back. Chest and head move against each other; one loose part (tail, cloth) as well |
| Walk, `loop` | contact A, passing A, contact B, passing B, 60 ms with `tween=2` each, the first too. Hips lowest in contact, highest in passing; four legs move corner to corner (`hound`) |
| Strike | wind-up away from the target held 100 to 160 ms, 2 frames of 35 `ease=in` with `trail=`, `frame impact` (the clip's weight gives its hit-stop and shake), follow-through held 80, recovery `tween=4` or more (`golem`, `alchemist`) |
| Hurt | the head and chest thrown back at once with `recolor`, held 80, recovery `tween=3` |
| Death | struck, the knees held 160, over backward `ease=in`, the ground held 300; feet `reach` ahead, hips down and `turn hips -86,0,0`; `lint allow motion` with the reason (`duelist`) |
| Leap | crouch with `size hips 1.1,.88,1.1`, stretch going up, tuck, squash on landing |
| Reactions and a run for a person (run, hurt, recoil, guardbreak, dazed, juggle, fall, getup, die) | `stance ready from=guard` and `include doug:biped` last in the model, `include doug:biped-clips yaw=70` after it, before the body's own clips: one written after replaces the library's (`doug spec biped`) |
| Throw, cut off, knocked off | the thing on a joint of its own (`joint sword.R hand.R ...`); `fly sword.R hand.R+0,3,8 on=hand.R turn=40,0,0` leaves from the hand, then a key every 90 to 120 degrees of spin, the last on the ground (`fly sword.R -12,1.6,58`) |
| Effect | joints of their own that `move` and `size`; the biggest change first, then slower (`burst`) |

`breathe=chest` on an idle's `clip` line (or any held pose's) keeps the chest rising and falling
1 px every 2.2 s on top of the poses (`breathe=chest,3000,2` for slower and deeper); a short loop
plays again till it holds a breath. `check --motion` says each clip's `dead` hold, in ms.

`weight=heavy` (or `light`, `medium`) on the `clip` line sets overlap, settle and the recovery's
ease for a blow of that weight in one word; lines of the clip still win. `overlap=20` on the
`clip` line (a percent, 0 to 60) moves the joints one after another down each
chain, the hips first and the hand and its blade last; key poses stay as written. Use it on
strikes, recoveries and walks when the body moves as one block. `ease=spline` on a long tween
(4 frames or more) bends the move into an arc through the keys around it. `settle=80` on a
contact frame adds a frame past the pose after the hit-stop and the pose again; `ease=back` on a
recovery lands in the guard past it and back. A hand with `loose=.4 spring=3,.4` (each hand its
own numbers, no `mirror`) makes its blade lag and overshoot, so two blades part. `steps` on the
`clip` line lifts a planted foot that moves between stances (a lunge's recovery) instead of
sliding it. `from=guard` on it makes a first `frame ... tween=N` move out of the guard instead of
holding its own pose N frames.

`dirs=4` or `8` on the `clip` line draws it from every side. Get the side view right first, then look
at `CLIP-ways.png`: a fault from one way alone is usually a solid to nudge, not a stance to change.

Look at a new stance alone, with a `show` line, before putting it in a clip.

## What goes wrong

- **A pale, noisy surface**: too many ramp steps on a small part. Use 4 steps and `spread=` near 0.35.
- **`pillow` on a dark material** seen from the lit side: raise its base colour or turn the body.
- **`boil` in an idle**: slow turns move a tone's edge pixel by pixel. Use fewer in-betweens
  (`tween=1` or 2) and a slightly bigger move.
- **`hidden`**: a solid under others that no picture shows: remove it, or move it out.
- **`narrow`**: an eye turned to a sliver: bring it toward the middle of the face, or use `face`.
- **A limb through the body**: give `reach` a `bend=` that points the elbow outward.
- **Two weapons merge into one shape**: aim them at different heights.
