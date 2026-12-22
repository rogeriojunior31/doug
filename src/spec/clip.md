# clip: animations

    clip NAME [loop] [canvas=WxH] [at=X,Y] [room=N|L,T,R,B] [floor] ... end
        canvas: the frame's size (the sprite's if left out); at: the sprite's corner on it;
        room: space round rows for a part that moves out of the drawing
    frame MS [tween=N] [ease=E] [hitstop=MS] [shake=PX] [from=previous]
        starts a frame; the lines under it are its pose. tween=N: reach this pose in N frames of
        MS each. ease: in-out (default), in (gathers speed: a strike), out (settles), linear, hold
    frame anticipation|contact|squash|stretch|recovery|hold     named times, in place of MS

For a model, a frame's pose is `stance NAME [yaw=DEG] [trail=JOINT,...]`; the yaw carries on from
the frame before; `trail` smears that hand's blade. Each frame starts from rest: write a held pose
again.

- Idle: two stances, 2 to 4 pictures, no picture held over 300 ms, `loop` (its last and first pictures, when
  equal, are one hold).
- Strike: wind-up held 90 to 160 ms, 1 or 2 fast frames of 35 ms with `trail`, contact with
  `hitstop=50` to `110`, a follow-through held 80 ms, a recovery with `tween=4` or more.
- Four sides: write the clip once a side, with its `yaw=`.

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
