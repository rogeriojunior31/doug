import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from paint import *  # noqa: E402

# The Scholar Hunter: about 48 px tall, facing right. A long bottle-green coat split at the back
# into two tails with a crimson lining, a high collar, a satchel, short dark hair, a visible face,
# and a rapier with a swept brass hilt held low.
W, H = 46, 56
c = Canvas(W, H)
OX, OY = 4, 2

RAMPS = [
    ("coat", "gen=#2f5248 steps=7 hue=34 sat=0.42 spread=0.55"),
    ("lining", "gen=#7a2430 steps=5 hue=24 sat=0.45 spread=0.45"),
    ("skin", "gen=#b98466 steps=5 hue=22 sat=0.42 spread=0.42"),
    ("hair", "gen=#3a2c2a steps=4 hue=20 spread=0.3"),
    ("leather", "gen=#5a3e30 steps=5 hue=18 spread=0.4"),
    ("cloth", "gen=#3a3a48 steps=5 hue=24 spread=0.38"),
    ("brass", "gen=#a88438 steps=6 hue=18 sat=0.45 spread=0.5"),
    ("steel", "gen=#7a8090 steps=5 hue=60 sat=0.3 spread=0.5"),
    ("linen", "gen=#c8c0b0 steps=4 hue=16 spread=0.3"),
]


def P(pts):
    return [(x + OX, y + OY) for x, y in pts]


def fill(part, ramp, cells, tone):
    for (x, y) in cells:
        c.put(x, y, part, ramp, tone)


def cloth(part, ramp, pts, base, hi, lo=0, freq=1.3, folds=0.35):
    pts = P(pts)
    cells = poly_cells(pts)
    xs = [p[0] for p in pts]
    ys = [p[1] for p in pts]
    x0, x1, y0, y1 = min(xs), max(xs), min(ys), max(ys)
    for (x, y) in cells:
        u = (x + 0.5 - x0) / max(1, x1 - x0)
        t = base + (1 if u < 0.25 else 0 if u < 0.65 else -1)
        depth = (y - y0) / max(1, y1 - y0)
        f = math.sin((x + 0.5 - x0 + depth * 2.5) * freq)
        if depth > folds:
            if f > 0.65:
                t += 1
            elif f < -0.5:
                t -= 1
        c.put(x, y, part, ramp, max(lo, min(hi, t)))
    return cells


def outline_dark(cells, part, ramp, tone, sides=((0, 1),)):
    s = set(cells)
    for (x, y) in cells:
        if any((x + dx, y + dy) not in s for dx, dy in sides):
            c.put(x, y, part, ramp, tone)


# ---- far leg (behind): dark trousers, boot ----
cloth("fleg", "cloth", [(15, 30), (19, 30), (18.5, 41), (15.5, 41)], 1, 3, freq=2)
cloth("fleg", "leather", [(15, 41), (19, 41), (19, 47), (20.5, 48), (20.5, 50), (14.5, 50), (14.8, 45)], 1, 3)
# ---- near leg ----
cloth("leg", "cloth", [(20, 30), (25, 30), (25.5, 41), (21, 41)], 2, 4, freq=2)
cloth("leg", "leather", [(21, 41), (25.5, 41), (25.5, 47), (28, 48), (28.5, 50), (20.5, 50), (20.8, 45)], 2, 4)
for x in range(21, 29):
    c.put(x + OX, 50 + OY, "leg", "leather", 0)  # sole
for x in range(15, 21):
    c.put(x + OX, 50 + OY, "fleg", "leather", 0)
for x in range(21, 26):
    c.put(x + OX, 41 + OY, "leg", "leather", 4)  # boot cuff
for x in range(15, 19):
    c.put(x + OX, 41 + OY, "fleg", "leather", 2)

# ---- far arm (behind the coat) ----
fa = capsule_cells((17 + OX, 16 + OY), (15 + OX, 27 + OY), 2.0)
shade(c, cyl_normal(fa, (17 + OX, 16 + OY), (15 + OX, 27 + OY), 2.0), "farm", "coat", 7, lo=0, hi=3)
for (x, y) in ellipse_cells(15 + OX, 28.5 + OY, 1.6, 1.5):
    c.put(x, y, "farm", "leather", 1)

# ---- coat tails: back tail (lining shows) and front tail, split ----
back = cloth("tail", "coat", [(13, 27), (19, 28), (18, 37), (15, 43), (10, 44), (11, 35)], 2, 5)
lin = poly_cells(P([(11, 36), (14, 33), (15, 43), (10, 44)]))
for (x, y) in lin:
    c.put(x, y, "tail", "lining", 2 if x > 12 + OX else 1)
outline_dark(back, "tail", "coat", 1)
front = cloth("ftail", "coat", [(21, 28), (27, 28), (29, 36), (29, 43), (25, 42), (23, 35)], 3, 6)
outline_dark(front, "ftail", "coat", 1)
for y in range(30, 43):
    x = int(round(23 + (y - 30) * 0.15))
    c.put(x + OX, y + OY, "ftail", "lining", 3 if y < 38 else 2)  # the lining's edge where the coat opens

# ---- torso: the coat's body, buttoned, belt, satchel strap ----
torso = cloth("body", "coat", [(15, 14), (27, 14), (28, 20), (27, 29), (15, 29), (14, 20)], 3, 6, folds=1.0)
for y in range(16, 29, 3):
    c.put(25 + OX, y + OY, "body", "brass", 4)  # buttons
for x in range(15, 28):
    c.put(x + OX, 27 + OY, "body", "leather", 3 if x < 22 else 2)  # belt
c.put(24 + OX, 27 + OY, "body", "brass", 5)
for i in range(0, 13):
    x, y = 26 - i, 15 + i
    if 15 <= x <= 27:
        c.put(x + OX, y + OY, "body", "leather", 3 if i < 6 else 2)  # strap across the chest
# satchel at the back hip
sat = poly_cells(P([(11, 25), (16, 25), (16, 31), (11, 31)]))
for (x, y) in sat:
    t = 3 if y < 26 + OY else 2 if x < 14 + OX else 1
    c.put(x, y, "body", "leather", t)
for x in range(11, 17):
    c.put(x + OX, 28 + OY, "body", "leather", 0)
c.put(13 + OX, 29 + OY, "body", "brass", 4)

# ---- high collar and linen cravat ----
col = poly_cells(P([(18, 10.5), (21, 10.5), (24, 11.5), (25, 14.5), (17.5, 14.5), (17.5, 12)]))
for (x, y) in col:
    t = 5 if x < 19 + OX else 4 if x < 22 + OX else 3
    c.put(x, y, "body", "coat", t)
for (x, y, t) in [(23, 13, 3), (24, 13, 2), (23, 14, 2), (24, 14, 2), (23, 15, 2)]:
    c.put(x + OX, y + OY, "body", "linen", t)

# ---- head: short dark hair, a face in three-quarter view, an eye, a nose bump ----
head = ellipse_cells(21.8 + OX, 6.6 + OY, 3.9, 4.2)
nm = sphere_normal(head, 21.8 + OX, 6.6 + OY, 3.9, 4.2, flat=0.2)
shade(c, nm, "head", "skin", 5, lo=1, hi=4, gamma=1.6)
for (x, y) in head:
    yy, xx = y - OY, x - OX
    if yy <= 3 or xx <= 19 or (xx <= 21 and yy <= 6):
        t = 3 if (yy <= 2 and xx < 22) else 2 if yy <= 3 else 1
        c.put(x, y, "head", "hair", t)
for (x, y) in head:
    xx, yy = x - OX, y - OY
    if c.get(x, y)[1] == "skin":
        t = 4 if (xx <= 23 and yy <= 6) else 3 if xx <= 24 and yy <= 8 else 2
        if yy >= 9:
            t = 2 if xx < 24 else 1
        c.put(x, y, "head", "skin", t)
c.put(26 + OX, 6 + OY, "head", "skin", 3)  # nose bump
c.put(26 + OX, 7 + OY, "head", "skin", 2)
c.put(24 + OX, 5 + OY, "head", "hair", 0)  # the eye, 1x2, in the outline colour's ramp
c.put(24 + OX, 6 + OY, "head", "hair", 0)
c.put(23 + OX, 4 + OY, "head", "hair", 1)  # brow
c.put(24 + OX, 9 + OY, "head", "skin", 1)  # mouth shadow
c.put(20 + OX, 7 + OY, "head", "skin", 2)  # ear
c.put(20 + OX, 8 + OY, "head", "skin", 1)

# ---- near arm: sleeve to a gloved hand ----
ua = capsule_cells((25 + OX, 16 + OY), (26.5 + OX, 22.5 + OY), 2.2)
shade(c, cyl_normal(ua, (25 + OX, 16 + OY), (26.5 + OX, 22.5 + OY), 2.2), "arm", "coat", 7, lo=1, hi=4)
fo = capsule_cells((26.5 + OX, 23 + OY), (28.5 + OX, 28 + OY), 1.9)
shade(c, cyl_normal(fo, (26.5 + OX, 23 + OY), (28.5 + OX, 28 + OY), 1.9), "fore", "coat", 7, lo=1, hi=4)
for y in (26, 27):
    for x in (27, 28, 29, 30):
        if c.get(x + OX, y + OY) and c.get(x + OX, y + OY)[0] == "fore":
            c.put(x + OX, y + OY, "fore", "lining", 3 if x < 29 else 2)  # cuff
for (x, y) in ellipse_cells(29.5 + OX, 29.5 + OY, 1.8, 1.6):
    c.put(x, y, "fore", "leather", 3 if x < 29 + OX else 2)

sa = set(ua) | set(fo)
for (x, y) in ua:
    if (x - 1, y) not in sa:
        c.put(x, y, "arm", "coat", 0)  # the sleeve's back edge, darkest: it reads apart from the coat
for (x, y) in fo:
    if (x - 1, y) not in sa and c.get(x, y)[1] == "coat":
        c.put(x, y, "fore", "coat", 0)

# ---- rapier, pointing down from the hand: pommel, grip, swept guard, 1-px blade ----
X = 30 + OX
c.put(X, 27 + OY, "rapier", "brass", 4)  # pommel
for y in (28, 29, 30):
    c.put(X, y + OY, "rapier", "leather", 2)  # grip in the fist
for x in range(X - 2, X + 3):
    c.put(x, 31 + OY, "rapier", "brass", 5 if x <= X else 3)  # quillons
for y in range(32, 51):
    c.put(X, y + OY, "rapier", "steel", 4 if y < 44 else 3)

clean_lone(c)

ORDER = ["fleg", "farm", "tail", "leg", "body", "ftail", "head", "arm", "fore", "rapier"]
HEAD = """# The Scholar Hunter: an original character for Doug's artist examples (milestone 10), at the
# quality tier of 1990s gothic action games: about 48 px tall, a long bottle-green coat split
# into two tails with a crimson lining, a high collar and cravat, a satchel, short dark hair, a
# face with a 1x2 eye and a nose bump, and a rapier with a swept brass hilt. Tones are placed by
# hand from simple lit forms (top-left key); the style draws the selective outline.
sprite hunter %dx%d
ink #120d16
pass rim side=right steps=2
pass outline mode=selective soften=0.0 tones=1
""" % (W, H)
path = sys.argv[1] if len(sys.argv) > 1 else "hunter.char"
cm = write_char(c, path, HEAD, RAMPS, ORDER)
rig = open(os.path.join(HERE, "hunter_rig.txt"), encoding="utf-8").read() + open(os.path.join(HERE, "hunter_clips.txt"), encoding="utf-8").read()


def chars(p):
    return "".join(ch for k, ch in cm.items() if k[0] == p)


rig = re.sub(r"chars=((?:@\w+)+)", lambda m: "chars=" + "".join(chars(p) for p in m.group(1).split("@")[1:]), rig)
open(path, "a", encoding="utf-8", newline="\n").write(rig)
