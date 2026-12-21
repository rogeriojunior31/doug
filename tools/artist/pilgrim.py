import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from paint import *  # noqa: E402

W, H = 50, 74
c = Canvas(W, H)
OX, OY = 2, 2

RAMPS = [
    ("robe", "gen=#5e5248 steps=7 hue=24 sat=0.4 spread=0.52"),
    ("hood", "gen=#4a4250 steps=6 hue=18 sat=0.4 spread=0.42"),
    ("rope", "gen=#a08658 steps=5 hue=18 spread=0.4"),
    ("skin", "gen=#a07866 steps=5 hue=20 spread=0.4"),
    ("wood", "gen=#5e4636 steps=5 hue=16 spread=0.36"),
    ("brass", "gen=#9c7434 steps=6 hue=20 spread=0.5"),
    ("iron", "gen=#50545e steps=5 hue=70 sat=0.3 spread=0.4"),
]


def cloth(part, ramp, pts, base, hi, folds=0.3, freq=1.2, phase=0.0, ragged=None, lo=0):
    pts = [(x + OX, y + OY) for x, y in pts]
    cells = poly_cells(pts)
    xs = [p[0] for p in pts]
    ys = [p[1] for p in pts]
    x0, x1, y0, y1 = min(xs), max(xs), min(ys), max(ys)
    out = []
    for (x, y) in cells:
        if ragged and y > y1 - 4:
            if y > y1 - ragged[(x - int(x0)) % len(ragged)]:
                continue
        u = (x + 0.5 - x0) / max(1, x1 - x0)
        t = base + (1 if u < 0.3 else 0 if u < 0.6 else -1 if u < 0.85 else -2)
        depth = (y - y0) / max(1, y1 - y0)
        f = math.sin((x + 0.5 - x0 + depth * 2.0) * freq + phase)
        if depth > folds:
            if f > 0.6:
                t += 1
            elif f < -0.45:
                t -= 1
        c.put(x, y, part, ramp, max(lo, min(hi, t)))
        out.append((x, y))
    return out


# ---- far arm (a sleeve behind the body) ----
cloth("farm", "robe", [(13, 20), (17, 19), (16, 34), (12, 35)], 1, 4, folds=1.0)
for (x, y) in ellipse_cells(14 + OX, 36 + OY, 1.8, 1.6):
    c.put(x, y, "farm", "skin", 1)

# ---- robe: long, heavy, flaring to the ankles. Folds are shaped clusters, not stripes: each fold
# is a lit ridge with its trough on the side away from the light (the right), starting narrow
# under the belt and widening toward the hem, leaning outward as the robe flares; the hem dips
# where a fold ends. ----
robe = cloth("body", "robe", [(16, 17), (28, 17), (31, 32), (34, 64), (11, 64), (13, 32)], 3, 6, folds=1.0, freq=1.05)
rs = set(robe)
FOLDS = [  # x at the belt, lean per row, first row, ridge tone, trough tone
    (15.0, -0.10, 36, 5, 2),
    (19.5, -0.03, 34, 5, 2),
    (24.0, 0.05, 35, 4, 1),
    (28.5, 0.12, 38, 3, 1),
]
for (x0, lean, y0, ridge, trough) in FOLDS:
    for y in range(y0, 64):
        d = (y - y0) / max(1, 63 - y0)
        xc = int(round(x0 + lean * (y - y0))) + OX
        yy = y + OY
        w = 1 if d < 0.35 else 2
        if (xc, yy) in rs:
            c.put(xc, yy, "body", "robe", ridge if d > 0.1 else ridge - 1)
        for k in range(1, w + 1):
            if (xc + k, yy) in rs:
                c.put(xc + k, yy, "body", "robe", trough if k == 1 else trough + 1)
    # The hem dips a pixel under each fold's trough.
    xe = int(round(x0 + lean * (63 - y0))) + OX
    for k in (1, 2):
        c.put(xe + k, 64 + OY, "body", "robe", trough)
# The robe's shadow under the mantle and at the back edge.
for (x, y) in robe:
    if (x - 1, y) not in rs:
        c.put(x, y, "body", "robe", 2)
# Feet: sandals peeking under the hem.
for (x, y, t) in [(27, 64, 2), (28, 64, 3), (29, 64, 3), (30, 64, 2), (31, 64, 1), (15, 64, 1), (16, 64, 2), (17, 64, 2), (18, 64, 1)]:
    c.put(x + OX, y + OY, "body", "skin", t)
for x in range(15, 19):
    c.put(x + OX, 65 + OY, "body", "wood", 0)
for x in range(27, 33):
    c.put(x + OX, 65 + OY, "body", "wood", 1)

# ---- rope belt with a knot and hanging cords ----
for x in range(13, 32):
    y = 32 + (1 if x > 24 else 0)
    c.put(x + OX, y + OY, "body", "rope", 3 if x < 20 else 2 if x < 26 else 1)
for (x, y, t) in [(22, 32, 4), (23, 32, 3), (22, 33, 3), (23, 33, 2)]:
    c.put(x + OX, y + OY, "body", "rope", t)
for y in range(34, 44):
    c.put(22 + OX, y + OY, "cord", "rope", 3 if y % 3 else 2)
    if y < 40:
        c.put(24 + OX, y + OY, "cord", "rope", 2 if y % 3 else 1)

# ---- hood and mantle (shoulder cape) ----
mantle = cloth("body", "hood", [(13, 15), (24, 12), (31, 16), (32, 24), (28, 27), (16, 27), (12, 23)], 2, 4, folds=0.5, freq=1.4)
for (x, y) in mantle:
    if (x, y + 1) not in mantle:
        c.put(x, y, "body", "hood", 1)
hood = poly_cells([(x + OX, y + OY) for x, y in [(17, 6), (21, 3.5), (26, 4), (29.5, 7), (30.5, 12), (29, 16), (19, 16), (16.5, 11)]])
nm = {}
for (x, y) in hood:
    s = max(-0.95, min(0.95, (x + 0.5 - 23 - OX) / 7.0))
    top = max(0.0, (9 - (y + 0.5 - OY)) / 5.0)
    nm[(x, y)] = norm((s, -0.2 - top, math.sqrt(max(0.05, 1 - s * s))))
shade(c, nm, "head", "hood", 6, lo=1, hi=5, gamma=2.2)
# The hood's opening (facing right): deep shadow, a chin in a sliver of light, an eye catching it.
face = poly_cells([(x + OX, y + OY) for x, y in [(25, 8), (29.5, 8), (30, 13), (28, 15.5), (25, 15), (24.5, 11)]])
for (x, y) in face:
    c.put(x, y, "head", "hood", 0)
# A face in profile in the hood's shadow, lit only where it reaches the opening: brow, a socket
# with the eye's glint, the nose catching the most light, lip and chin falling back into shade.
for (x, y, t) in [(28, 9, 1), (29, 9, 1),
                  (29, 10, 1),
                  (27, 11, 0), (28, 11, 1), (29, 11, 2), (30, 11, 3),
                  (27, 12, 0), (28, 12, 1), (29, 12, 2), (30, 12, 3),
                  (28, 13, 1), (29, 13, 2),
                  (28, 14, 2),
                  (27, 15, 1), (28, 15, 1)]:
    c.put(x + OX, y + OY, "head", "skin", t)
c.put(28 + OX, 10 + OY, "head", "brass", 5)  # the eye's glint

# ---- near arm: sleeve to a hand on the staff ----
sleeve = cloth("arm", "robe", [(25, 18), (30, 18), (32, 27), (33, 31), (29, 33), (27, 26)], 3, 6, folds=1.0)
for (x, y) in sleeve:
    if (x + 1, y) not in sleeve or (x, y + 1) not in sleeve:
        c.put(x, y, "arm", "robe", 1)
for (x, y) in ellipse_cells(33 + OX, 33.5 + OY, 2.0, 1.8):
    c.put(x, y, "arm", "skin", 3 if x < 33 + OX else 1)

# ---- staff: a long pilgrim's staff, an iron ferrule, a crossbar near the top ----
X = 34 + OX
for y in range(2, 72):
    c.put(X, y, "staff", "wood", 3 if y % 9 else 2)
    c.put(X + 1, y, "staff", "wood", 1)
for y in range(68, 72):
    c.put(X, y, "staff", "iron", 3)
    c.put(X + 1, y, "staff", "iron", 1)
for x in range(X - 2, X + 4):
    c.put(x, 8, "staff", "iron", 4 if x <= X else 2)
for y in range(0, 2):
    c.put(X, y, "staff", "iron", 4)
    c.put(X + 1, y, "staff", "iron", 2)
# Knuckles round the staff.
for (x, y, t) in [(X - 1, 34 + OY, 3), (X - 1, 35 + OY, 2), (X + 2, 34 + OY, 1)]:
    c.put(x, y, "staff", "skin", t)

# ---- lantern hanging from the belt on a short chain ----
for y in range(34, 39):
    c.put(28 + OX, y + OY, "lantern", "iron", 2)
lan = [(x, y) for x in range(26, 31) for y in range(39, 46)]
for (x, y) in lan:
    edge = x in (26, 30) or y in (39, 45)
    if edge:
        t = 4 if (x == 26 or y == 39) else 1
        c.put(x + OX, y + OY, "lantern", "brass", t)
    else:
        c.put(x + OX, y + OY, "lantern", "glow", 0)
for x in range(27, 30):
    c.put(x + OX, 38 + OY, "lantern", "brass", 3)
    c.put(x + OX, 46 + OY, "lantern", "brass", 2)
c.put(28 + OX, 42 + OY, "lantern", "glow", 1)

clean_lone(c)

ORDER = ["farm", "body", "cord", "head", "lantern", "arm", "staff"]
HEAD = """# The Pilgrim: an original character for Doug's artist examples (milestone 9). A heavy hooded
# robe with deep folds, a rope belt, a lantern hanging at the hip, a long staff. Every pixel's
# tone is placed (one region char per part, material and tone); the style only draws the
# selective outline. Ramps are generated in Oklab with hue shifts.
sprite pilgrim %dx%d
ink #120d16
pass rim side=right steps=2
pass outline mode=selective soften=0.0 tones=1
""" % (W, H)
path = sys.argv[1] if len(sys.argv) > 1 else "pilgrim.char"
cm = write_char(c, path, HEAD, RAMPS, ORDER, flats={"glow": ["#ffc864", "#fff0b4"]})
rig = open(os.path.join(HERE, "pilgrim_rig.txt"), encoding="utf-8").read() + open(os.path.join(HERE, "pilgrim_clips.txt"), encoding="utf-8").read()
def chars(p):
    return "".join(ch for k, ch in cm.items() if k[0] == p)
rig = re.sub(r"chars=((?:@\w+)+)", lambda m: "chars=" + "".join(chars(p) for p in m.group(1).split("@")[1:]), rig)
open(path, "a", encoding="utf-8", newline="\n").write(rig)
