# clip: animations

    clip NAME [loop] [dirs=4|8|diagonal|WAY,...] [canvas=WxH] [at=X,Y] [room=N|L,T,R,B] [overlap=N] [weight=light|medium|heavy] [from=STANCE] [breathe=JOINT[,MS[,PX]]] [floor] [steps] ... end
        dirs: a model's clip from every side, a clip a way: NAME-down (facing the viewer),
        NAME-right, NAME-up, NAME-left, and with 8 NAME-down-right and so on. Write it once;
        its first yaw is the way itself. Place its items with `on=JOINT` or `on=ground`
        canvas: the frame's size (the sprite's if left out); at: the sprite's corner on it;
        room: space round rows for a part that moves out of the drawing
        overlap: a model's joints move one after another down each chain, N% of a move apart
        (hips, then chest, arm, hand, blade); keys stay exact. 15 to 25 for weight
        from=STANCE: a first key with tween=N comes out of this model stance (not a loop)
        steps: a planted foot that two stances put apart steps there, lifted, instead of sliding
        breathe: a held pose rises and sinks at JOINT (chest), one breath every MS (2200) by PX
        (1); a short loop plays again until it holds one breath. For idles and guards
        weight: overlap 10/18/25, settle 40/60/90 ms after each hit-stop, and ease=back on a
        last recovery key of tween=3 or more, where the clip does not say them itself
    frame MS [tween=N] [ease=E] [tension=T] [hitstop=MS] [shake=PX] [settle=MS] [event=NAME,...] [from=previous]
        starts a frame; the lines under it are its pose. tween=N: reach this pose in N frames of
        MS each. event: what happens in the game meanwhile (hit, step): `export` carries it. ease: in-out (default), in (gathers speed: a strike), out (settles), linear, hold, spline (flows through the keys around it: a long rise or recovery bends into an arc), back (past the pose and onto it). settle=MS: after the key (and its hit-stop), a frame past it and the key again
    frame anticipation|contact|squash|stretch|recovery|hold|impact     named times, in place of MS
        by the clip's weight (light/medium or none/heavy): anticipation and hold 100/167/250,
        recovery 67/100/150; contact, impact and squash 67, stretch 33 for all
        impact: the hit landing, 67 ms, with the weight's hit-stop (50/70/100) and shake
        (0/1/2 px), unless the line says its own
    tension: how tight ease=spline bends through the keys (0 a Catmull-Rom curve, 1 straight)
    seam A B [ms=80] [tween=3] [ease=in-out]           below both clips, a model's
        a clip `A>B`: the in-betweens (tween=N of them, ms in all) from A's last pose to B's
        first, neither pose itself. For a game that cuts from A to B: it plays `A>B`, then B,
        and the body does not jump (walk>light, dash>light, idle>block, block>idle)

For a model, a frame's pose is `stance NAME [yaw=DEG] [trail=JOINT,...]`; the yaw carries on from
the frame before; `trail` smears that hand's blade. Each frame starts from rest: write a held pose
again.

- Idle: two stances, 2 to 4 pictures, no picture held over 300 ms, `loop` (its last and first pictures, when
  equal, are one hold).
- Strike: wind-up held 90 to 160 ms, 1 or 2 fast frames of 35 ms with `trail`, contact with
  `hitstop=50` to `110`, a follow-through held 80 ms, a recovery with `tween=4` or more.
  `overlap=20` on the clip line makes the blade drag behind the body instead of moving with it;
  `settle=60` to `90` on the contact and `ease=back` on the recovery give the weight back.
- Every side: `dirs=4`. `make` writes `NAME-ways.png`, all its frames from each way. For a game seen
  from above, `model pitch=30` to `40` and a higher `foot=`.

```text
clip slash
frame 60 tween=2 ease=out
  stance wind yaw=70
frame 110
  stance wind
frame 35 tween=2 ease=in
  stance hit trail=hand.R
frame 45 hitstop=60
  stance hit
frame 80
  stance hit
frame 50 tween=5
  stance guard
end
```
