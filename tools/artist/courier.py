import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from paint import *  # noqa: E402

# The Night Courier: about 36 px tall, facing right, made for fast clips (milestone 13, the
# Katana ZERO tier). A cropped charcoal bomber with an orange reflective band on the sleeve, a long
# red scarf that streams behind, olive cargo trousers, pale running shoes, ash hair tied back, and
# a short shock baton whose tip glows cyan. Read at 1x: a dark mass with three bright accents
# (scarf, band, tip), so the pose reads at speed.
W, H = 34, 40
c = Canvas(W, H)
OX, OY = 6, 1

RAMPS = [
    ("jacket", "gen=#2e3240 steps=6 hue=30 sat=0.3 spread=0.5"),
    ("band", "gen=#d0742a steps=4 hue=18 sat=0.55 spread=0.4"),
    ("scarf", "gen=#a8322c steps=5 hue=26 sat=0.5 spread=0.5"),
    ("pants", "gen=#40452e steps=5 hue=22 sat=0.3 spread=0.42"),
    ("shoe", "gen=#b8b4ac steps=4 hue=14 spread=0.45"),
    ("skin", "gen=#c08a6a steps=5 hue=22 sat=0.42 spread=0.42"),
    ("hair", "gen=#7e7c8c steps=4 hue=20 spread=0.5"),
    ("shirt", "gen=#9a9aa4 steps=4 hue=16 spread=0.5"),
    ("baton", "gen=#4a4e5a steps=4 hue=40 sat=0.25 spread=0.45"),
]
# The baton's tip gives light: flat colours, never shaded (a glint colour too, so lint and the
# light preview leave it as drawn).
FLATS = {"glow": ["#2a8fb0", "#6fe8ff", "#e8fdff"]}  # the dark step is for effects only


def P(pts):
    return [(x + OX, y + OY) for x, y in pts]


def cloth(part, ramp, pts, base, hi, lo=0, freq=1.6, folds=0.4):
    pts = P(pts)
    cells = poly_cells(pts)
    xs = [p[0] for p in pts]
    ys = [p[1] for p in pts]
    x0, x1, y0, y1 = min(xs), max(xs), min(ys), max(ys)
    for (x, y) in cells:
        u = (x + 0.5 - x0) / max(1, x1 - x0)
        t = base + (1 if u < 0.3 else 0 if u < 0.7 else -1)
        depth = (y - y0) / max(1, y1 - y0)
        f = math.sin((x + 0.5 - x0 + depth * 2.0) * freq)
        if depth > folds:
            if f > 0.7:
                t += 1
            elif f < -0.55:
                t -= 1
        c.put(x, y, part, ramp, max(lo, min(hi, t)))
    return cells


def put(x, y, part, ramp, t):
    c.put(x + OX, y + OY, part, ramp, t)


# ---- scarf tail, behind everything: from the back of the neck, streaming down and back ----
tail = poly_cells(P([(11, 8), (13.5, 8.5), (11.5, 13), (8.5, 18.5), (6.5, 19), (8, 14)]))
for (x, y) in tail:
    xx, yy = x - OX, y - OY
    edge = (x + 1, y) not in tail
    t = 3 if (yy < 11 and not edge) else 2 if not edge else 1
    if (xx + yy) % 5 == 0 and yy > 10:
        t = 1  # a twist in the cloth
    c.put(x, y, "scarf", "scarf", t)
for (x, y) in [(6, 19), (7, 19)]:
    put(x, y, "scarf", "scarf", 0)

# ---- far leg: trousers, shoe ----
cloth("fleg", "pants", [(12.5, 20), (15.5, 20), (14.2, 31), (11.5, 31)], 1, 2, freq=0.9, folds=0.55)
for (y, x0, x1) in [(31, 11, 14), (32, 10, 15), (33, 10, 15)]:
    for x in range(x0, x1 + 1):
        put(x, y, "fleg", "shoe", 0 if y == 33 else 1)
# ---- near leg ----
cloth("leg", "pants", [(15.5, 20), (19.5, 20), (21, 31), (17.5, 31)], 2, 4, freq=0.9, folds=0.55)
for (x, y) in [(18, 25), (19, 25), (18, 26), (19, 26)]:
    put(x, y, "leg", "pants", 3 if y == 25 else 1)  # a cargo pocket
for (y, x0, x1) in [(31, 17, 21), (32, 17, 23), (33, 17, 23)]:
    for x in range(x0, x1 + 1):
        t = 0 if y == 33 else 3 if (y == 31 and x < 20) else 2
        put(x, y, "leg", "shoe", t)
put(23, 32, "leg", "shoe", 1)

# ---- far arm, behind the body ----
fa = capsule_cells((13 + OX, 11 + OY), (12 + OX, 18 + OY), 1.6)
shade(c, cyl_normal(fa, (13 + OX, 11 + OY), (12 + OX, 18 + OY), 1.6), "farm", "jacket", 6, lo=0, hi=2)
for (x, y) in ellipse_cells(12 + OX, 19.5 + OY, 1.2, 1.1):
    c.put(x, y, "farm", "skin", 1)

# ---- torso: the bomber, cropped at the hips, ribbed hem, zip ----
torso = cloth("body", "jacket", [(11, 9), (20, 9), (21, 12), (20, 19), (13, 19), (11.5, 13)], 2, 3, folds=1.0)
for x in range(13, 20):
    put(x, 19, "body", "jacket", 1 if x % 2 else 0)  # ribbed hem
for y in range(10, 19):
    put(18, y, "body", "jacket", 4 if y < 14 else 3)  # the open front's lit edge
    put(19, y, "body", "shirt", 2 if y < 13 else 1)  # the tee under it
    if y > 10:
        put(20, y, "body", "shirt", 1 if y < 14 else 0)
for x in range(13, 20):
    put(x, 20, "body", "pants", 0)  # belt line in shadow

# ---- scarf wrapped at the neck, over the collar ----
for (x, y, t) in [(13, 7, 3), (14, 7, 4), (15, 7, 4), (16, 7, 4), (17, 7, 3), (18, 7, 3),
                  (12, 8, 2), (13, 8, 3), (14, 8, 4), (15, 8, 3), (16, 8, 3), (17, 8, 3), (18, 8, 2), (19, 8, 2),
                  (13, 9, 1), (14, 9, 2), (15, 9, 2), (16, 9, 2), (17, 9, 1), (18, 9, 1)]:
    put(x, y, "body", "scarf", t)

# ---- head: ash hair tied back, a face in three-quarter view ----
hc = (16.2 + OX, 3.8 + OY)
head = ellipse_cells(hc[0], hc[1], 3.5, 3.6)
nm = sphere_normal(head, hc[0], hc[1], 3.5, 3.6, flat=0.2)
shade(c, nm, "head", "skin", 5, lo=1, hi=4, gamma=1.6)
for (x, y) in head:
    xx, yy = x - OX, y - OY
    if yy <= 1 or xx <= 13 or (xx <= 15 and yy <= 2):
        t = 2 if (yy <= 1 and 14 <= xx < 18) else 1 if yy <= 1 else 0 if xx <= 13 else 1
        c.put(x, y, "head", "hair", t)
# the tail of hair, tied at the back
for (x, y, t) in [(12, 2, 1), (12, 3, 1), (11, 3, 2), (11, 4, 1), (10, 4, 1), (10, 5, 0)]:
    put(x, y, "head", "hair", t)
paint_face(c, hc[0], hc[1], 3.5, mood="stern", jaw=False)

# ---- near arm: sleeve with the reflective band, a bare hand ----
ua = capsule_cells((16.8 + OX, 11 + OY), (17.4 + OX, 15.5 + OY), 1.8)
shade(c, cyl_normal(ua, (16.8 + OX, 11 + OY), (17.4 + OX, 15.5 + OY), 1.8), "arm", "jacket", 6, lo=2, hi=5)
for (x, y) in ua:
    if y - OY in (13, 14):
        c.put(x, y, "arm", "band", 3 if y - OY == 13 else 2)
fo = capsule_cells((17.6 + OX, 16 + OY), (20.6 + OX, 18.6 + OY), 1.5)
shade(c, cyl_normal(fo, (17.6 + OX, 16 + OY), (20.6 + OX, 18.6 + OY), 1.5), "fore", "jacket", 6, lo=2, hi=5)
for (x, y) in ellipse_cells(21.6 + OX, 19.2 + OY, 1.3, 1.2):
    c.put(x, y, "fore", "skin", 3 if x < 22 + OX else 2)
sa = set(ua) | set(fo)
for (x, y) in ua:
    if (x - 1, y) not in sa and c.get(x, y)[1] == "jacket":
        c.put(x, y, "arm", "jacket", 0)

# ---- shock baton, pointing down from the fist: grip, guard ring, rod, glowing tip ----
X = 22
for y in (18, 19, 20):
    put(X, y, "baton", "baton", 1)  # grip in the fist
for x in (X - 1, X, X + 1):
    put(x, 21, "baton", "band", 2 if x <= X else 1)  # guard ring, orange like the sleeve's band
for y in range(22, 27):
    put(X, y, "baton", "baton", 3 if y < 24 else 2)
put(X, 27, "baton", "glow", 1)
put(X, 28, "baton", "glow", 1)
put(X, 29, "baton", "glow", 2)

clean_lone(c)

ORDER = ["scarf", "fleg", "farm", "leg", "body", "head", "arm", "fore", "baton"]
HEAD = """# The Night Courier: an original character for Doug's artist examples (milestone 13, the fast
# action tier): about 36 px tall, a cropped charcoal bomber with an orange reflective band, a long
# red scarf, olive cargo trousers, pale running shoes, ash hair tied back, and a short shock baton
# whose tip glows cyan. Painted by tools/artist/courier.py; tones are placed by hand from simple
# lit forms (top-left key), the style draws the selective outline.
sprite courier %dx%d
ink #0e0c14
pass rim side=right steps=2
pass outline mode=selective soften=0.0 tones=1
glow %s
""" % (W, H, " ".join(FLATS["glow"]))
path = sys.argv[1] if len(sys.argv) > 1 else "courier.char"
cm = write_char(c, path, HEAD, RAMPS, ORDER, flats=FLATS)
rig = open(os.path.join(HERE, "courier_rig.txt"), encoding="utf-8").read() + open(os.path.join(HERE, "courier_clips.txt"), encoding="utf-8").read()


def chars(p):
    return "".join(ch for k, ch in cm.items() if k[0] == p)


rig = re.sub(r"chars=((?:@\w+)+)", lambda m: "chars=" + "".join(chars(p) for p in m.group(1).split("@")[1:]), rig)
open(path, "a", encoding="utf-8", newline="\n").write(rig)
