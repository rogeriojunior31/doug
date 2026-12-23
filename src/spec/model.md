# model: a character from joints and simple solids

X is to the character's left, Y up, Z the way it faces; pixels; 0,0,0 is the ground between the
feet. Everything is written as it stands at rest, arms down; stances pose it.

    model [foot=X,Y] [pitch=DEG] [light=X,Y,Z] [scale=K] ... end    foot: where 0,0,0 is on the drawing
    joint NAME [PARENT] X,Y,Z [axis=X,Y,Z] [loose=K] [spring=F,Z] [steady] [mirror]
        parents first; axis: what `aim` points (a held blade); steady: a foot that stays flat;
        loose: hangs along axis and swings by itself in clips (braid, tail, cape: loose=1);
        spring: a loose joint's swings a second and damping (default 2.4,.35); a hand holding a
        blade loose=.4 spring=3,.4 lags and overshoots, each hand its own so blades part;
        mirror: NAME.L also makes NAME.R
    solid JOINT RAMP|#rrggbb SHAPE ... [folds=N] [strands=N] [smear=RAMP] [when=VALUE:A,B] [mirror]
        strands: locks of hair round a ball's crown or along a limb; also a pleated cape
    point NAME JOINT X,Y,Z
        a point the joint carries, as at rest (a blade's tip); export --points NAME,... gives
        each frame its place in the cell (a game's hitbox)
    face NAME JOINT X,Y,Z front=ROWS [quarter=ROWS] [side=ROWS] CHAR=RAMP:STEP|#rrggbb ...
        drawn over the solids: rows split by `/`, `.` empty; turned ones face the screen's right;
        X,Y,Z a little inside the front of the face; the first is worn until a stance says `face NAME`
    cut SHAPE ...                       taken out of the solid above
    show VIEW [stance=NAME] [yaw=DEG]   a drawing; `main` is the main one; 0 front, 90 right, 180 back
    part NAME ... end part              solids, cuts and points kept to put on a joint later;
                                        `@` is the joint, X,Y,Z are from it
    use NAME on=JOINT [at=X,Y,Z] [scale=K] [mirror]    a part's solids round that joint
    include FILE                        a file's lines here (a file of parts: helms, shields);
                                        `include doug:quadruped` Doug's four-legged skeleton and
                                        stances (`doug spec quadruped`; clips: doug:quadruped-clips);
                                        `include doug:biped` after `stance ready from=guard`: a
                                        person's hit, fall and get-up stances (doug:biped-clips:
                                        run, hurt, recoil, guardbreak, dazed, juggle, fall,
                                        getup, die). `KEY=VALUE` after
                                        the name fills the file's `${KEY}` (`yaw=70`)
    build JOINT [long=K] [wide=K] [thick=K] [mirror]   reshape when the block ends (0.25 to 4):
        long: the bone that ends at JOINT K times as long (the thigh is `build shin.L long=`);
        wide: its offset across (shoulders: `build arm.L wide=1.3 mirror`); thick: the solids
        JOINT carries. Solids, points and reaches follow; the feet stay on the ground

    ball X,Y,Z r=R|RX,RY,RZ
    limb X,Y,Z X,Y,Z ... r=R|R0,R1|one a point [flat=K across=X,Y,Z]
    box X,Y,Z size=X,Y,Z [round=R]
    drum X,Y,Z r=R [tall=H] [deep=K]
    cloth y=HEM,TOP r=HEM,TOP [deep=K] [open=W] [folds=N] [at=X,Z]    a skirt, coat or cape
    blade X,Y,Z X,Y,Z [width=W] [curve=C] [edge=X,Y,Z]                guard to point

- A detail under 1.5 px breaks up: draw eyes and mouth with `face`. A head: 7 px wide or more, 11 for a face with a mouth. `doug new duelist` has four faces.
- Big solids first (trunk, head, limbs), look, then clothes and gear.
- A taller or stockier version of a body: `build` lines, not new numbers on every solid. Write the
  stances' reaches from joints (`reach hand.R chest+9,9,20`): a fixed point stays where it was, so
  a taller body's hands drop to it.
- A hood: a ball with a `cut` ball in front, and a dark ball inside for the shade.

```char
sprite guard 68x54
ink #14121a
pass outline mode=selective soften=0.0 tones=1
ramp coat gen=#7c3a48 steps=5 hue=24 sat=0.35 spread=0.38
ramp skin gen=#b87c5c steps=4 hue=22 sat=0.4 spread=0.34
ramp boot gen=#5a4030 steps=4 hue=20 sat=0.4 spread=0.34
ramp steel gen=#8c98ac steps=5 hue=24 sat=0.3 spread=0.5

model foot=28,50 pitch=8
  joint hips 0,18,0
  joint chest hips 0,19,0
  joint head chest 0,31,0
  joint arm.L chest 6,28,0 mirror
  joint elbow.L arm.L 7.5,22,-0.5 mirror
  joint hand.L elbow.L 8,16,0.5 axis=0,0,1 mirror
  joint thigh.L hips 2.8,18,0 mirror
  joint shin.L thigh.L 3,10.5,1 mirror
  joint foot.L shin.L 3,3,0 steady mirror
  solid thigh.L boot limb 2.8,17,0 3,10.5,1 r=2.6,2.3 mirror
  solid shin.L boot limb 3,10.5,1 3,3,0 r=2.4,2 mirror
  solid foot.L boot limb 3,1.8,-.5 3.4,1.6,3.5 r=2,1.6 mirror
  solid chest coat limb 0,18,0 0,27,0 r=4.8,5.4 flat=1.15
  solid hips coat cloth y=8,20 r=9,5 deep=.9 folds=5
  solid arm.L coat limb 6,28,0 7.5,22,-.5 r=2.8,2.2 mirror
  solid elbow.L coat limb 7.5,22,-.5 8,17,.5 r=2.1,1.8 mirror
  solid hand.L skin ball 8,16,.5 r=1.9 mirror
  solid hand.R steel blade -8,16,3 -8,16,17 width=2.6 edge=0,-1,0 smear=steel
  solid head skin ball 0,36,0 r=4.8,5.4,5
  solid head coat ball 0,39,-1 r=5.4,3.6,5.4
  solid head #14121a ball 1.9,36,3.9 r=.9,1.1,.9 mirror
  show main yaw=40
  show front
  show side yaw=90
end
```
