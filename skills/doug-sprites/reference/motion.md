# Motion: rig, clips, recipes

Full reference: `docs/sprites.md`, "Clips" (frame lines, selections, turning, keyframes, followers,
smears, items). Every recipe here is a clip of `../examples/imp.char`, a 21x22 imp (the starter
redrawn with horns and a pitchfork in its right hand): read its rows beside a recipe, render it
with `doug sprite`, then adjust rows, columns, pivots and offsets to your drawing.

## Anatomy

```text
group head rows=0-9 cols=0-14      # selections by rows, columns, chars (chars=, not=)
group eyes chars=e
group weapon chars=af cols=12-20   # the arm and the pitchfork, not the other arm

clip NAME canvas=WxH at=X,Y [room=L,T,R,B] [floor] [loop]
follow SEL to=GROUP|body lag=N [drag=D] [fill=F]   # before the first frame
frame MS [tween=N] [ease=linear|in|out|in-out|hold] [event=NAME]   # event: what the game does then (hit, step)
  operation lines (move, cut, set, turn, shift, recolor, lamp, dissolve)
  item lines (under, back, over, fx + dots, line, pic, puff, ring, ...)
end
```

- A frame starts from the drawing at rest; it does not inherit the previous frame's operations.
  To hold a pose, repeat its lines (as the attack below does).
- `canvas` and `at` place the drawing in a bigger frame; leave space where the body goes (a hop
  needs `at=` rows above it). Operations and items use the drawing's coordinates.
- `floor`: a body shifted down keeps its feet on the ground, the legs pressed shorter (a crouch).
- `room=L,T,R,B`: cells round the drawing for parts turned or moved out past it.
- `tween=N`: this frame is a key reached over N frames from the frame before; `move`, `turn`,
  `pose`, `reach` and `shift` amounts ease, everything else holds.
- Timing: 80 to 150 ms for motion frames, 300 to 900 ms for held poses (about 300 ms at most in a
  looping idle, so it never reads as frozen), 40 to 60 ms for a fast swing.

**See what a group selects** with a probe clip: an unknown char renders magenta. A group or char
that a clip, `follow` or `bone` names but the file never defines selects nothing, so the part
never moves: `doug make` warns `nothing` and names the nearest group.

```text
clip probe
frame 100
  set weapon to=@
end
```

`doug sprite FILE.char --clip probe -o probe.png --scale 8`, look, then delete the clip.

## Idle: breathing, a lagging head, a blink

```char
group chest rows=10-16 cols=0-11
clip idle canvas=25x26 at=2,3 floor loop
follow weapon to=chest lag=0
frame 300
frame 150
  move chest by=0,-1 fill=below
frame 300
  move head by=0,-1
  move chest by=0,-1 fill=below
frame 150
  move head by=0,-1 fill=h
frame 300
frame 100
  set eyes to=h
end
```

Hold the rest and peak poses for about 300 ms (never longer than 333 ms in a looping idle) with
shorter 150 ms beats between them so the 1-pixel breath eases into and out of its extremes, the
head a beat behind the chest. Move `head` before `chest` when both rise so the neck lifts out of
the way instead of being overwritten by the tunic (which would stretch the chest and make its
shading boil); on the falling beat where only the head is still up, `fill=h` fills the neck with
skin. `fill=below` closes the hole the lifted chest leaves with the cell under it. The eye blink
paints the eyes with the skin char.

## Attack: anticipation, swing with a smear, impact, return

```char
ramp smear #8e98aa #bcc6d2 #dfe6ee #f6f8fb
region _ smear

clip attack canvas=36x30 at=4,6 room=2,6,14,2 floor loop
follow head to=body lag=1 fill=below
frame 300
frame 70 tween=2 ease=out
  turn weapon about=13.5,13 angle=-30
  shift -1,1
frame 240
  turn weapon about=13.5,13 angle=-30
  shift -1,1
frame 50 tween=2 ease=in
  turn weapon about=13.5,13 angle=80 smear=_ depth=0.4
  shift 1,0
frame 300
  turn weapon about=13.5,13 angle=80
  shift 1,0
  fx puff 27,20 r=2 #55545f inner=#7c7b86
frame 100 tween=3 ease=in-out
end
```

`angle` is degrees clockwise; the pivot is the shoulder. Wind-up against the blow, a held beat,
the swing fast (short frames, `ease=in`), the hit held, then an eased return (the last key has no
operations: back to rest). Add `behind` to a `turn` so the part passes behind the body.

## Hurt: a flash and a knock back

```char
clip hurt canvas=25x26 at=2,3 floor
frame 60
  recolor h #ffffff
  recolor a #ffffff
  shift -1,0
frame 80
  shift -2,1
  set eyes to=m
frame 300 tween=3 ease=out
end
```

## Death: a burn away, one frame per step

`dissolve` is not tweened, so write each step:

```char
clip die canvas=25x26 at=2,3 floor
frame 120
  set eyes to=m
frame 90
  set eyes to=m
  shift 0,1
  dissolve 0.2 edge=#e0604c
frame 90
  set eyes to=m
  shift 0,2
  dissolve 0.45 edge=#e0604c
frame 90
  shift 0,3
  dissolve 0.9 edge=#e0604c
frame 400
  dissolve 1.2
end
```

## Hop: crouch, rise, hang, land

```char
clip hop canvas=25x32 at=2,9 floor loop
frame 300
frame 90 tween=2 ease=out
  shift 0,2
frame 80 tween=3 ease=out
  shift 0,-4
frame 160
  shift 0,-5
frame 80 tween=3 ease=in
  shift 0,0
frame 90
  shift 0,2
frame 160 tween=2 ease=out
end
```

A follower (`follow head to=body lag=1`) on a motion this big tears the head off for a frame
(the body moves 7 pixels while the head is a frame behind): keep followers for small motion.

## Step in place

```char
group legl rows=17-20 cols=0-8
group legr rows=17-20 cols=9-12
clip walk canvas=25x26 at=2,3 loop
follow head to=body lag=1 fill=below
frame 140
  move legl by=0,-1
  shift 0,-1
frame 140
frame 140
  move legr by=0,-1
  shift 0,-1
frame 140
end
```

## Bones: a jab with IK, the fork in the hand

A **bone** owns cells (a selection, as for `group`) and turns about its pivot; a child moves with
its parent, so a weapon that is a child of the hand never leaves it. Per frame, `pose BONE angle=A
[by=DX,DY]` turns a bone relative to its parent, and `reach BONE to=X,Y` turns the bone and its
parent (two-bone IK: upper arm and forearm) so the bone's `tip` lands on the point (out of reach:
the arm points straight at it; `bend=+` or `-` picks the elbow's side). Every frame is solved from
the drawing, and keys ease angles and reach targets.

```char
bone upper chars=a cols=12-13 pivot=12.5,11.5 fill=side
bone fore chars=a rows=13 cols=14-17 pivot=14,13.5 parent=upper tip=17.5,13.5 fill=side
bone fork chars=f pivot=17.5,13.5 parent=fore steady visible=0.6
clip jab canvas=40x28 at=4,4 room=2,4,16,2 floor loop
frame 300
frame 90 tween=2 ease=out
  reach fore to=15,13
  pose fork angle=60
  shift -1,0
frame 220
  reach fore to=15,13
  pose fork angle=60
  shift -1,0
frame 50 tween=2 ease=in
  reach fore to=22,13
  pose fork angle=90 smear=_ depth=0.3
  shift 1,0
frame 280
  reach fore to=22,13
  pose fork angle=90
  shift 1,0
frame 110 tween=3 ease=in-out
end
```

How to rig a part:

1. Give each limb its own chars, or select it by `chars=` with `rows=`/`cols=` (`chars=a cols=12-13`
   is the imp's upper arm, the arm on the other side keeps its own cells).
2. Pivot at the joint, in pixel corners; a child's pivot at its parent's end (the forearm's pivot
   is the elbow, the fork's the hand). Set `tip=` where `reach` should put the end (the hand).
3. Render `doug sprite imp.char --bones -o rig.png --scale 8`: green pivots, orange tips, blue
   lines. Then `--clip jab --bones` to see each posed frame.
4. A held weapon: child of the hand, `steady` so `pose fork angle=` is its angle on screen (0 as
   drawn, 90 a quarter clockwise) whatever the arm does, and `visible=0.6` so `doug check` fails a
   frame where it hides in the body. Move the hand out of the silhouette; do not turn the weapon
   about a point in the chest.
5. Feet: `reach shin to=X,GROUND bend=+` keeps a foot planted while the hips move; a `steady`
   foot bone stays flat.

`fill=side` closes the hole a limb leaves from its neighbours (`fill=CHAR` for the body under it).
Reference: `docs/sprites.md`, "Bones"; a full rig with walk and slash: `examples/rig/rigman.char`.

## Effects

Items draw round the body: `fx` (over everything, fixed on the canvas), `over`/`back` (outlined,
moving with the shift), `under`. Useful ones: `fx puff X,Y r=R COLOUR inner=COLOUR` (dust),
`fx ring X,Y r=R COLOUR [dotted]` (a spell), `fx burst X,Y r=R COLOUR` (a hit spark), `fx dots
COLOUR X,Y X,Y` (sparks), `over pic NAME X,Y` (a small literal picture defined in a `pic` block).
`lamp X,Y r=R COLOUR` lights the frame's edges near a point (a cast spell, fire).
