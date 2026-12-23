# cast: many versions of one character

    slot NAME VALUE                          a value with a name; `${NAME}` puts it anywhere
    palette NAME RAMP=gen:#base ...          a colourway, below the ramps
    variant NAME SLOT=VALUE ... [palette=P]  a version the file names
    model ... scale=K                        the whole figure K times as big, drawn anew
    solid ... when=VALUE:A,B                 only while VALUE is A or B (a hat, horns, a weapon)

`doug make FILE --variant all` draws every one: a folder each, `cast.png` with all side by side, and
a line each with what was found. `--variant NAME` draws one. `--each SLOT=A,B,C` mixes values not
named in the file (`--each palette=red,blue --each size=0.8,1` makes four); `--pick N [--seed
S]` keeps N of the mixes, the same N for the same seed: a crowd from one file. `doug export FILE
--format aseprite --variant all -o NAME.json` writes a sheet each, `NAME.VARIANT.json`.

- Slots go at the top, above the lines that use them. Commas inside a value are fine in the file.
- Leave room on the canvas for the biggest one: `scale=` does not change the `sprite` size.
- A smaller figure is drawn anew, not shrunk, so its edges differ: make it and read its list. A
  size a few hundredths away often clears one.

```char
sprite imp 40x46
ink #14121a
pass outline mode=selective soften=0.0 tones=1
ramp hide gen=#8a3a4a steps=5 hue=26 sat=0.35 spread=0.42
ramp horn gen=#b0a084 steps=4 hue=20 sat=0.4 spread=0.36
palette marsh hide=gen:#4a7a44
slot horns short
slot size 1
variant marsh palette=marsh horns=none
variant elder horns=long size=1.15
glow #ffd27a

model foot=20,43 pitch=8 scale=${size}
  joint body 0,0,0
  joint arm.L body 6.5,13,0 mirror
  solid body hide ball 0,10,0 r=7,7,6
  solid body hide ball 0,20,1 r=6.4,5.6,5.6
  solid body hide limb 3,5,0 3.4,2,1 r=2.4,2 mirror
  solid arm.L hide limb 6.5,13,0 9.5,7,1 r=2.2,1.9 mirror
  solid body horn limb 3.4,24,0 6,28,0 r=1.7,.9 when=${horns}:short mirror
  solid body horn limb 3.4,24,0 7.5,27,0 8,32,1 r=1.9,.9 when=${horns}:long mirror
  solid body #ffd27a ball 2.5,20.5,6 r=1.2,1.4,1 mirror
  show main yaw=30
  show front
end
```
