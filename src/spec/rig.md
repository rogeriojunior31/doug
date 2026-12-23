# rig: bones over a drawing made of rows

(A model has joints already: see `stance`.)

    bone NAME SEL pivot=X,Y [parent=BONE] [tip=X,Y] [fill=F] [behind] [steady] [planted]
         [visible=F] [angles=N] [limit=A0,A1] [method=cleanedge|rotsprite]
        owns the cells SEL picks and turns about pivot, its children with it. tip: what `reach`
        puts on a point; steady: keeps its angle on screen (a foot); planted: its hem stays on the
        ground, its top goes with the parent (a robe's skirt under a torso that moves);
        visible=0.6: a weapon that must show; angles=16: drawn from a sheet of 16 clean angles (a held weapon)

In a frame: `pose BONE angle=A by=DX,DY`, `reach BONE to=X,Y bend=+`. Angles are degrees clockwise
from the parent. `pivot` is in pixel corners: `13.5,10` is the middle of column 13, top of row 10.
Bones go below the rows and above the clips, parents first. `doug sprite FILE --bones -o B.png`
draws them; `doug make` lists frames that hide a `visible=` item.

```text
bone chest chars=T pivot=12.5,19
bone arm chars=U pivot=14,10.5 parent=chest fill=T
bone fore chars=F pivot=14.5,15.5 parent=arm tip=21,17 fill=side
bone sword chars=s pivot=21,17 parent=fore visible=0.6 angles=16
```
