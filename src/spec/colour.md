# colour: ramps, glows and colourways

    ink #rrggbb                      the outline: near black, a little coloured
    ramp NAME gen=#base [steps=N] [hue=DEG] [sat=S] [spread=L]    dark to light round a base
    ramp NAME from=#dark,#mid,#light [steps=N]                    through key tones
    ramp NAME #c0 #c1 #c2 ...                                     every tone by hand
    glow #c ...                      colours that give light (eyes, flames, vials)
    palette NAME RAMP=gen:#base RAMP=#c0,#c1,...                  a colourway, below the ramps
    lint allow hue RAMP because REASON

- 3 or 4 materials with clear roles: a main one, a second, leather or skin, and one bright accent.
- 5 steps for a big part, 4 for a small one. `spread` 0.32 to 0.46: more is metal, less is cloth.
- A glowing ramp follows the same rule: 4 steps or more, no big jump in light between two.
- `gen=` turns darks toward blue and lights toward yellow by `hue` degrees: 20 to 34.
- A base too dark (under about #383448) loses its lit side.

`doug make FILE --palette NAME` shows a colourway; `doug export ... --palette all` writes all.

```text
ramp hood gen=#22646c steps=5 hue=34 sat=0.25 spread=0.46
ramp steel gen=#8c98ac steps=5 hue=24 sat=0.3 spread=0.56
ramp vial from=#3f8f3a,#8fe04a,#dcff8c steps=4
glow #8fe04a #dcff8c
palette ember hood=gen:#8a3a24
```
