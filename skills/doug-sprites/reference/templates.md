# Templates, variants and part libraries

Full reference: `docs/sprites.md`, "Templates". A template is a `.char` with template lines
(`slot`, `extends`, `parts`, `place`); `doug sprite` draws it directly, `doug new` writes it out as
a plain `.char` to edit by hand.

## A humanoid warrior in one command

```sh
doug new "$DOUG_REPO/examples/vults/humanoid.char" --set name=hero --set head=head-condor --set weapon=spear --set hold=side --set cloth=wine -o hero.char
```

Any colour, shaded like the ramp it replaces (`gen:#rrggbb`, a ramp generated round it):

```sh
doug new "$DOUG_REPO/examples/vults/humanoid.char" --set name=tidewarden --set cloth=gen:#2f6d8a --set metal=gen:#7a6a50 --set trim=gen:#d0a030 -o tidewarden.char
doug sprite tidewarden.char -o tidewarden.png --scale 8
```

Try slot values without writing a file: `doug sprite TEMPLATE.char --set head=head-king -o try.png --scale 6`.

| Slot | Default | Values |
|---|---|---|
| `name` | `knight` | the sprite's name |
| `size` | `30x36` | the canvas; parts do not scale with it |
| `body` | `body-knight` | the only body |
| `head` | `head-black-helm` | `head-turkey`, `head-king`, `head-condor`, `head-hooded` |
| `gear` | `none` | `hood-hunter`, `halo-king`, `ruff-condor` |
| `cape` | `cape-knight` | `cape-hunter`, `cape-king`, `none` |
| `weapon` | `greatsword` | `glaive`, `staff`, `spear`, `none` |
| `hold` | `hand` | `side` (a staff or spear at the side; held in front, a spear crosses a beaked head's face, as the condor's) |
| `metal`, `metal_dark`, `trim`, `cloth`, `lining` | `iron`, `ironD`, `gold`, `cloak`, `lining` | any ramp in `examples/vults/ramps.txt`, or any colour as `gen:#rrggbb` |

Its clips are `idle`, `attack` and `cheer`; `examples/vults/robed.char` (a cleric: pale robes, staff
at the side) extends it and adds `cast`. A wrong slot or part name is an error listing the valid
ones, which is the quickest way to see what a library holds.

Limits: one body, so every humanoid has the knight's 30x36 armoured build; heads from other
warriors sit on his wide collar and can show a seam. Look at the PNG and paint the join (step 3).

## A variant of your own character

A file that `extends` another takes all its lines; a later line defining the same named thing
(`sprite`, `ramp`, `region`, `group`, `clip`, `view`, `slot`...) replaces the earlier one in place:

```text
extends imp.char
sprite frostimp 21x22
ramp skin #1e2a5e #2e3f86 #4a62b4 #8cb4dc
region e #ff4040
```

Draw it as it is (`doug sprite frostimp.char -o frost.png`), or flatten it into a plain file to
change its drawing: `doug new frostimp.char -o frost_plain.char`. `clear clips` (or `marks`,
`glints`, `views`, `groups`...) drops the base's lines of that kind.

## Slots in your own template

`slot NAME DEFAULT` declares a value; `${NAME}` on any later line (not inside a drawing block, not
in comments) reads it; `--set NAME=VALUE` overrides it:

```text
slot skin skin
region h ${skin}
region a ${skin}
```

## Part libraries

A `.parts` file holds parts a template pastes with `place PART at=X,Y as=ROLE`. A part has an
`anchor` (the point that lands on `at=`), its own `region`, `glint` and `mark` lines, named
`point`s, `chars` lists and `value`s, its rows and per-view drawings:

```text
part horns-ram anchor=4,6
region n horn
point tip 0,0
chars all n
rows
"n 6. n"
end
end
```

A placed role exposes `${ROLE.chars}`, `${ROLE.NAME}` for its points (moved to where it landed),
lists and values, so a clip written as `turn weapon about=${weapon.grip} angle=${weapon.strike}`
works for any weapon. Give each library's parts chars from their own pool so parts from different
libraries never clash (`map=ab` renames on placing). `examples/vults/parts/` is the working
library and `examples/vults/humanoid.char` the template that uses it.
