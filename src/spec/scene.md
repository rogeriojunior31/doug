# scene: characters and scenery on one picture

A `.scene` file puts `.char` files on one picture and plays their clips on one clock.

    scene NAME WxH [ms=MS]                 first line; ends when every actor is done, or at MS
    back #rrggbb                           the colour where no ground is
    use NAME FILE.char [variant=V] [palette=P] [SLOT=VALUE ...]     from the scene's folder
    ground NAME [X0,Y0 X1,Y1] [views=A,B]  the drawing as tiles; views mixed, `main` the main one
    put NAME X,Y [view=V|clip=C] [shadow=R] [mirror] [flat]         a thing; its foot at X,Y
    actor NAME X,Y [shadow=R] [mirror]     a character; its foot at X,Y; then what it does, in order:
      play CLIP [times=N|for=MS|until=MS] [to=X,Y]
    effect NAME CLIP X,Y at=MS [up=N] [mirror]                      a clip once, N pixels above X,Y
    shake at=MS [by=PIXELS] [for=MS]       the whole picture jumps, dying away (2 pixels, 200 ms)
    dusk #rrggbb                           the light where no lamp reaches
    lamp X,Y r=R [#rrggbb]                 a pool of light on the ground (needs `dusk`)

- What stands lower on the picture is in front. `flat` lies on the ground, under everything.
- `until=` is the scene's clock: end an idle when a blow lands, so the other one is hurt then.
- A blow reads by what it leaves, all at one time: the other's hurt, an `effect` where it lands (a
  spark on `glow` colours), a small `shake`. `doug new burst` is an effect to start from.
- `to=` moves the foot there over that `play`. The last `play` with no length goes on: a loop round
  and round, another clip held on its last picture.
- A ground tile, a moon, a tree far off: small drawings by hand (`doug spec rows`). A tile fills its
  whole canvas, so its own checks (`gaps`, `silhouette`, `tones`) mean nothing: judge it in the scene.
  What is far or in the sky is `put ... flat`.
- Colours of a `glow` line keep their light in the dark. Give everything one `pitch`.

`doug scene FILE.scene -o OUT.gif` draws it. `-o OUT.png` is twelve moments on one picture, to look
over; `--at MS` is one moment. `--scale N` enlarges.

```scene
scene duel 200x110
back #2c3a34
use duelist duelist.char variant=above
use golem golem.char
use shrine shrine.char
use burst burst.char
put shrine 100,50 clip=burn shadow=12
actor duelist 30,90 shadow=11
  play walk-right times=2 to=80,90
  play lunge-right to=92,90
  play idle-right for=1200
actor golem 150,91 shadow=16 mirror
  play idle
effect burst burst 118,92 at=1910 up=18
shake at=1910
dusk #7080a8
lamp 100,50 r=80 #ffe2ac
```
