# item: effects and things drawn in a frame

`fx ITEM` over everything, no outline (smears, sparks, dust); `over ITEM` over the body, outlined;
`back ITEM` behind it, outlined; `under ITEM` beneath, no outline. Points are the sprite's pixels.

    dots COLOUR X,Y X,Y ...
    line X0,Y0 X1,Y1 COLOUR [beside=COLOUR] [offset=N] [every=N]
    strip X0,Y0 X1,Y1 width=W lanes=C,C,...
    arc X,Y r=R from=A0 to=A1 COLOUR [width=N] [inner=COLOUR]     a slash; 0 right, 90 down
    ring X,Y r=R|RX,RY COLOUR [dotted]
    burst X,Y r=R COLOUR [tip=COLOUR] [core=COLOUR]               a hit
    puff X,Y r=R COLOUR [inner=COLOUR]                            dust
    disc X,Y r=R colours=C,C,...  [stops=S,...] [pad=P]: rings; the stops pick each ring's colour
    pillar X0,Y0 X1,Y1 COLOUR [edge=COLOUR]                       a column of light
    pic NAME X,Y        piece NAME X,Y [angle=A]        held BONE X,Y [angle=A]

On a model, `on=JOINT` puts an item at that joint and turns with it: `fx burst #ffd27a r=5 on=hand.R`;
`rest=X,Y,Z` at a point the joint carries, given as at rest (a blade's tip); `on=ground rest=X,0,Z` on
the floor. A point `X,Y` is then pixels from there.

COLOUR is `#rrggbb` or `RAMP:STEP`. Dust goes on the ground beside the body, not over it.

A big effect (fire, smoke, magic) reads better as a model: balls on joints of their own that stances
`move` and `size`: `doug new burst`. A line of its own above the clip, `lint allow effect CLIP because ...`,
says there is no body to judge.

```text
frame 45 hitstop=80 shake=1
  stance hit
  fx burst 48,30 r=5 #ffd27a core=#fff6d8
  fx puff 46,49 r=2 #8a8490
```
