# frame: operations on one frame

Under a `frame` line, in the order they act. SEL picks cells: a group's name (a model makes one a
ramp), and any of `chars=abc not=abc rows=Y0-Y1 cols=X0-X1`.

    stance NAME [yaw=DEG] [trail=JOINT,...]    a model's pose
    view NAME                                  start from another drawing
    move SEL by=DX,DY [fill=F] [behind]        whole pixels
    cut SEL [fill=F]                           take away
    set SEL to=C                               turn into region char C (`.`: empty)
    turn SEL about=X,Y angle=A [smear=C]       clockwise degrees
    pose BONE [angle=A] [by=DX,DY]             see `rig`
    reach BONE to=X,Y|BONE2 [bend=+|-]         see `rig`
    shift DX,DY                                the whole body on the canvas
    recolor C COLOUR                           a flash, a glow
    lamp X,Y r=R COLOUR | lamp none            a local light
    dissolve K [edge=COLOUR]                   burn away, K from 0 to 1
    afterimage N COLOUR                        the N frames before, fading
    under|back|over|fx ITEM                    draw something, see `item`

F, what a moved cell leaves: `none` (default), `below`, `side`, or a region char.
A pixel to correct in one frame: `over dots #rrggbb X,Y X,Y`, or `set SEL to=C`.

    follow SEL to=GROUP|BONE|body [lag=N] [drag=D]     in a clip, outside frames: a cape or tail
                                                       that moves N frames late
    follow SEL to=PARENT f=HZ z=DAMPING [r=R] [slack=PX]   the same as a spring: f 1.2 to 3 for
                                                       cloth, z .25 to .4 one overshoot, slack the most it trails
    pose BONE use=NAME / reach BONE ... use=NAME       draw the bone from its drawing NAME
