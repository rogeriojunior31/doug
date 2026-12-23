# start: the loop, and the shape of a file

1. `doug new golem -o my.char`: a whole model to change. golem: a creature; duelist: a person
   with a face, hair and a cape, idle, walk, lunge, hurt and die from 4 sides; hound: an animal on four
   legs, walking; beast: an animal on Doug's own four-legged skeleton and clips (idle, walk, bite,
   pounce, hurt, die), made another by `build` and its solids (`doug spec quadruped`); alchemist: a hooded person with two weapons; shrine: a prop or scenery; burst: an effect. Or write the file from nothing.
2. `doug make my.char`: writes `out/my/look.png` (every view and every clip's frames), a GIF a
   clip, `fix.png` (the pixels to fix, marked) and prints what to fix, worst first, and how.
3. Look at `look.png`. Change the file. Make again, until nothing fails and it looks right.
4. `doug export my.char --format aseprite -o my.json`: the sheet for a game (the `game` card).

On the way: `doug make FILE --clips A,B` draws only those clips, `--set SLOT=VALUE` a slot's value;
`doug look FILE --clip NAME --frames 4-7` four frames large with what moved, `--view NAME` a
drawing, `--area X0,Y0,X1,Y1` one part; `doug contact FILE` every clip's timing on one sheet.

A file is lines, top to bottom: size, colours, outline, the body (a `model`, or `rows` of pixels),
then clips. `# ` starts a comment. A whole one:

```char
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

Topics: `model` (shapes and joints), `stance` (poses), `clip`, `frame` (one frame's operations),
`item` (effects), `colour`, `rows` (pixels by hand), `rig` (bones over rows), `style` (outline and
passes), `cast` (many versions of one), `fix`
(what each fault means). `doug spec all` prints them all.
