# style: what finishes the pixels

`pass NAME key=value ...` lines run in order; `style FILE` reads them from a shared file.

    pass shade [weights=0.45,0.55] [cuts=0.3,0.75] [light=top-left|top-right]
        shades `region C RAMP` cells of rows (a model is shaded already: leave it out)
    pass rim side=right [steps=2] [depth=1] [ramps=a,b]     a back light on one side
    pass outline [mode=selective|full] [soften=0.2] [tones=0|1]
        selective: light parts take their ramp's darkest step on the lit side; tones=1: also for
        fixed tones, so use it with a model
    pass aa [mix=0.5]                softens the stairs of the outline, after `outline`
    pass despeckle [times=2]         lone tones join their neighbours
    pass lamp [near=.55] [mix=.42] [mix-odd=.5] [far=.3]    edges facing the `lamp` light up, warmed
    pass lift-dark [below=.13]       a shaded edge darker than this climbs a step
    pass glints [color=#f6f8fb]      draws the `glint` points; pass sparks [color=#ffd25a] the sparks
    pass clean [perfect=1] [orphans=1] [notches=0]   tidies cells a free turn put on the grid

For a model:

```text
pass rim side=right steps=1 ramps=coat,hood
pass outline mode=selective soften=0.0 tones=1
```
