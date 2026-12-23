# stance: posing a model

Inside the `model` block, below the solids:

    stance NAME [from=OTHER]            starts a pose, from a copy of another
    turn JOINT LEAN,TWIST,TILT          degrees: lean forward, twist about the vertical, tilt sideways;
                                        above 0: forward, toward its left, its left side up
    size JOINT K|X,Y,Z                  the joint and all it holds, K times as big; 0 hides it
    move JOINT X,Y,Z                    from its rest place (hips down to crouch); in a move,
                                        reach or fly `.5h` is half the hips' height, for a
                                        stance that fits any size of body
    reach JOINT X,Y,Z|FROM+X,Y,Z|FROM [on=JOINT] [bend=X,Y,Z]
        puts a hand or foot on a point; the two joints above it bend; bend: which way the elbow
        or knee points; on: the point is carried by that joint. FROM+X,Y,Z: the point from that
        joint's rest place (`chest+9,9,20`, `foot.L+0,0,10`), so it follows a `build`: write
        hands from the chest and feet from their own rest, and a stance fits every body
    face NAME                           wears that face (closed eyes, a shout)
    aim JOINT X,Y,Z                     points the joint's axis (the blade) in a direction
    fly JOINT X,Y,Z|FROM+X,Y,Z|FROM [on=JOINT] [turn=LEAN,TWIST,TILT]
        takes the joint off the body: its rest place goes on the point, turned so, and what
        hangs on it goes with it (a thrown sword, a cut arm, a helm knocked off). on: the point
        and the turn in that joint's frame as this stance puts it, so the first key leaves from
        the hand; without, in the model. Between two keys it flies straight from one to the
        other, turning: a spin is a key every 90 to 120 degrees, its rest a key on the ground.
        Give the thrown thing its own joint on the hand (`joint sword.L hand.L ...`)

- Feet first: `reach` both, apart and one ahead. A foot on the same point in two stances stays put.
- Then hips, then the lean and twist of the chest, then turn the head back so it faces the foe.
- Then the hands, then `aim` the weapon. Give an elbow that enters the body a `bend=` outward.
- `mirror` is for joints and solids: a stance names both sides. The other side's numbers are the same
  with X, twist and tilt negated.
- Weight: in a landing `size hips 1.1,.88,1.1`, in a leap `size hips .94,1.1,.94`: squash, stretch.
- A strike is three stances: wind-up (twist away, weapon back, weight back), hit (twist through,
  arm long, front foot out), and the guard it returns to. Push them further than feels right.

```text
stance guard
move hips 0,-1.5,0
turn chest 12,-10,0
turn head -8,10,0
reach foot.L 6,3,3
reach foot.R -6,3,-5
reach hand.R -8,21,9 bend=-1,-.4,-.3
aim hand.R -.1,.6,.8
stance wind from=guard
turn chest 4,-46,0
turn head -2,42,0
reach hand.R -8,33,-7 bend=-1,0,-.5
aim hand.R -.2,.7,-.7
stance hit from=guard
move hips 0,-3,4
turn chest 24,34,0
turn head -18,-28,0
reach foot.L 5,3,10
reach hand.R 0,18,17 bend=-1,0,0
aim hand.R .3,-.4,.85
```
