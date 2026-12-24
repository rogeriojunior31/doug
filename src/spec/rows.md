# rows: a drawing made of pixels

For a small character (under about 30 px), where each pixel is a decision.

    region C RAMP            char C is shaded from a ramp (`pass shade`)
    region C RAMP tone=N     always step N, 0 the darkest
    region C #rrggbb         one flat colour
    region C gen:#rrggbb     a ramp made round any colour (`:N` steps; else the file's usual count)
    rows ... end             the main drawing, one row a line: `3. 4h` is 3 empty and 4 `h`;
                             `..hhk` is five pixels as written
    view NAME ... end        another drawing
    group NAME SEL           cells the clips move: `group head chars=hs rows=0-6`
    glint X,Y                two bright pixels
    mark X0,Y0 X1,Y1 C       a seam: a stroke of C over ink, main drawing only
    flicker C #rrggbb        a flat region's colour on odd frames
    spark 0|1 X,Y            a spark pixel on even (0) or odd (1) frames; sparks-need C: only while C shows
    lamp X,Y r=R #rrggbb     a local light (`pass lamp` uses it)

Leave an empty pixel round the drawing for the outline. `doug sprite FILE --grid -o F.txt` writes
the rows one char a pixel, with rulers, to edit and paste back.

```char
sprite bat 18x13
ink #14121a
pass shade
pass despeckle
pass outline mode=selective soften=0.0
ramp fur gen=#6a4a7a steps=4 hue=24 sat=0.4 spread=0.34
region f fur
region w fur tone=1
region e #ffd27a
group wings chars=w
rows
.
6. 1f 4. 1f
2. 2w 2. 6f 2. 2w
1. 4w 1. 6f 1. 4w
1. 5w 1f 1e 2f 1e 1f 5w
1. 5w 6f 5w
1. 1w 1. 2w 1. 6f 1. 2w 1. 1w
7. 4f
8. 2f
end
clip fly loop
frame 120
frame 120
  move wings by=0,1
end
```
