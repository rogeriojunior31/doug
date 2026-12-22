# Characters made as models

Full reference: `docs/sprites.md`, "Models". A `model` block describes a character as **joints**
and **simple solids** instead of rows of pixels. Doug poses it, draws it at final size from any
side and shades it with the file's ramps; the style passes, `doug lint`, clips and exports then
work as on a drawn character. Choose it for a character that turns, has several views or fights in
big poses. Choose rows ([drawing.md](drawing.md)) under about 30 pixels tall, where each pixel is a
decision.

## Start

```sh
cp "$DOUG_REPO/skills/doug-sprites/starter/golem.char" golem.char
doug sprite golem.char -o golem.png --scale 8
doug sprite golem.char --view front -o golem_front.png --scale 8
doug sprite golem.char --clip slam -o golem_slam --scale 4
doug lint golem.char --clips
```

## The order of work

1. **Measure.** x is to the character's left, y up, z the way it faces; the unit is a pixel; 0,0,0
   is the ground between the feet. Decide the height, then the head, shoulders, hips and knees.
2. **Joints**, parents first: hips, chest, head, `arm.L` `elbow.L` `hand.L`, `thigh.L` `shin.L`
   `foot.L`. Write one side with `mirror`. Feet are `steady`; a hand that holds a weapon gets
   `axis=` along it.
3. **Big solids** (trunk, head, limbs), then look at front, side and three-quarter views. Fix the
   silhouette before any detail.
4. **Clothes and gear**: `cloth` for skirts, coats and capes, `cut` for hood openings and coat
   fronts, `blade` for weapons. A detail under 1.5 pixels disappears.
5. **Stances**, one at a time, looking at each. `reach` puts hands and feet on points; `aim` points
   the weapon; `turn` leans (first), twists (second) and tilts (third) the trunk, in degrees.
6. **Clips** of stances: an anticipation held, one or two fast in-betweens, the contact with
   `hitstop=`, a held follow-through, a slower recovery.

## What goes wrong

- **A pale, noisy surface**: too many ramp steps on a small part. Use 4 steps and `spread=` near 0.35.
- **`pillow` on a dark material** seen from the lit side: raise its base colour or turn the body.
- **`boil` in an idle**: slow turns move a tone's edge pixel by pixel. Use fewer in-betweens
  (`tween=1` or 2) and a slightly bigger move.
- **A limb through the body**: give `reach` a `bend=` that points the elbow outward.
- **Two weapons merge into one shape**: aim them at different heights.
