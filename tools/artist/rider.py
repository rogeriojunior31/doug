import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from paint import *  # noqa: E402

# The Wayfarer on a stag: about 26 px tall with the antlers, facing right (milestone 14, the
# Kingdom tier). A hooded rider in a long indigo cloak that streams behind, seated on a red
# blanket on a russet stag with pale antlers, a pale belly and dark hooves. Small and read by its
# silhouette: antlers, the rider's hood and the cloak's tail are the shapes that carry it.
W, H = 38, 31
OX, OY = 3, 3
c = Canvas(W, H)

RAMPS = [
    ("fur", "gen=#8a5634 steps=5 hue=24 sat=0.5 spread=0.5"),
    ("belly", "gen=#c4a684 steps=3 hue=14 spread=0.3"),
    ("antler", "gen=#a89878 steps=3 hue=14 spread=0.4"),
    ("hoof", "gen=#3a2a2c steps=2 hue=10 spread=0.3"),
    ("cloak", "gen=#2e3a68 steps=5 hue=28 sat=0.45 spread=0.5"),
    ("blanket", "gen=#8c2e2e steps=3 hue=20 sat=0.5 spread=0.4"),
    ("skin", "gen=#c89070 steps=3 hue=20 sat=0.4 spread=0.35"),
    ("boot", "gen=#4a3022 steps=2 hue=12 sat=0.4 spread=0.3"),
]


def P(pts):
    return [(x + OX, y + OY) for x, y in pts]


def put(x, y, part, ramp, t):
    c.put(x + OX, y + OY, part, ramp, t)


def solid(part, ramp, cells, normals_of, steps, lo, hi):
    shade(c, normals_of(cells), part, ramp, steps, lo=lo, hi=hi)
    return cells


def line(part, ramp, a, b, t):
    (x0, y0), (x1, y1) = a, b
    n = int(max(abs(x1 - x0), abs(y1 - y0))) + 1
    for k in range(n):
        u = k / max(1, n - 1)
        put(int(round(x0 + (x1 - x0) * u)), int(round(y0 + (y1 - y0) * u)), part, ramp, t)


def leg(part, top, knee, foot, r, far):
    a, b, f = (top[0] + OX, top[1] + OY), (knee[0] + OX, knee[1] + OY), (foot[0] + OX, foot[1] + OY)
    for (p, q) in ((a, b), (b, f)):
        cells = capsule_cells(p, q, r)
        shade(c, cyl_normal(cells, p, q, r), part, "fur", 5, lo=0, hi=1 if far else 3)
    hx, hy = int(round(foot[0])), int(round(foot[1]))
    for dx in (0, 1):
        put(hx + dx - 1, hy, part, "hoof", 0 if far else 1)


# ---- far legs, behind the body ----
leg("ffar", (20.5, 17), (20.5, 21), (20.5, 25), 0.75, True)
leg("bfar", (10, 16.5), (8.5, 20.5), (9.5, 25), 0.8, True)

# ---- the cloak's tail, behind the rider, streaming back ----
cl = poly_cells(P([(13.5, 5.5), (12.5, 7.5), (10, 10), (7.5, 12.5), (6.5, 14), (9.5, 13), (12.5, 12)]))
for (x, y) in cl:
    xx, yy = x - OX, y - OY
    edge = (x - 1, y + 1) not in cl
    t = 1 if edge else 3 if yy < 9 else 2
    c.put(x, y, "cloak", "cloak", t)

# ---- body: a barrel, light on the back, a pale belly ----
hc = (15.5 + OX, 15.2 + OY)
body = ellipse_cells(hc[0], hc[1], 7.6, 3.5)
shade(c, sphere_normal(body, hc[0], hc[1], 7.6, 3.5, flat=0.35), "body", "fur", 5, lo=1, hi=4, gamma=1.4)
for (x, y) in body:
    if y - OY >= 18 and 11 <= x - OX <= 19:
        c.put(x, y, "body", "belly", 0)
# the rump, rounder and lit
for (x, y) in ellipse_cells(10 + OX, 14.5 + OY, 2.8, 2.8):
    if c.get(x, y) and c.get(x, y)[1] == "fur" and y - OY < 16:
        c.put(x, y, "body", "fur", 3 if y - OY < 14 else 2)
# the tail: a pale flag
for (x, y, t) in [(7, 12, 2), (7, 13, 1)]:
    put(x, y, "body", "belly", t)

# ---- neck and head ----
neck = poly_cells(P([(20.5, 12.5), (23, 8.5), (25.5, 7.2), (26.2, 9.4), (24, 13.5), (21.8, 16.5)]))
for (x, y) in neck:
    xx, yy = x - OX, y - OY
    t = 3 if xx + yy * 0.3 < 24.5 and yy < 11 else 2
    if (x + 1, y) not in neck or yy > 14:
        t = 1
    c.put(x, y, "head", "fur", t)
hd = ellipse_cells(26.5 + OX, 7.6 + OY, 2.3, 1.8)
shade(c, sphere_normal(hd, 26.5 + OX, 7.6 + OY, 2.3, 1.8), "head", "fur", 5, lo=1, hi=4)
mz = poly_cells(P([(27.5, 6.5), (30.5, 7.3), (30.6, 8.6), (27.5, 9.4)]))
for (x, y) in mz:
    c.put(x, y, "head", "fur", 2 if y - OY < 8 else 1)
put(30, 8, "head", "hoof", 0)  # the nose
put(27, 7, "head", "hoof", 0)  # the eye
for (x, y, t) in [(24, 5, 3), (25, 5, 3), (24, 6, 1)]:
    put(x, y, "head", "fur", t)  # the ear, laid back
# antlers: two beams with tines, pale, 1 px
line("head", "antler", (26, 6), (25, 2), 1)
line("head", "antler", (25, 3), (23, 2), 1)
line("head", "antler", (25, 2), (26, 0), 1)
line("head", "antler", (28, 6), (29, 3), 1)
line("head", "antler", (29, 3), (30, 1), 1)

# ---- near legs ----
leg("fnear", (22.3, 17), (22.6, 21), (22.4, 25), 0.85, False)
leg("bnear", (11.5, 16.5), (10, 20.5), (11, 25), 0.9, False)

# ---- the rider: red blanket, a leg down the flank, hooded, the cloak ----
for (x, y) in poly_cells(P([(12.5, 11.5), (18.5, 11.5), (18.5, 13.5), (12.5, 13.5)])):
    c.put(x, y, "blanket", "blanket", 2 if y - OY == 11 else 1)
for (x, y) in [(12, 13), (18, 13)]:
    put(x, y, "blanket", "blanket", 0)
tor = poly_cells(P([(13.5, 5.5), (17, 5.5), (17.8, 11.6), (13, 11.6)]))
for (x, y) in tor:
    xx = x - OX
    c.put(x, y, "rider", "cloak", 3 if xx < 15 else 2)
thigh = capsule_cells((15 + OX, 11.5 + OY), (17 + OX, 13.5 + OY), 1.0)
for (x, y) in thigh:
    c.put(x, y, "rider", "cloak", 2)
for (x, y, t) in [(17, 14, 1), (17, 15, 1), (18, 15, 0), (17, 16, 1), (18, 16, 1)]:
    put(x, y, "rider", "cloak", 0 if t == 0 else 1)  # the boot, dark against the flank
hood = ellipse_cells(15.4 + OX, 3.6 + OY, 2.3, 2.4)
shade(c, sphere_normal(hood, 15.4 + OX, 3.6 + OY, 2.3, 2.4), "rider", "cloak", 5, lo=1, hi=4)
for (x, y, t) in [(16, 3, 2), (17, 3, 2), (17, 4, 1), (16, 4, 2)]:
    put(x, y, "rider", "skin", t)  # the face in the hood
put(17, 3, "rider", "hoof", 0)  # the eye
arm = capsule_cells((16.2 + OX, 7 + OY), (19.6 + OX, 9.6 + OY), 0.85)
for (x, y) in arm:
    c.put(x, y, "rider", "cloak", 3 if y - OY < 9 else 2)
put(20, 10, "rider", "skin", 2)  # the hand on the neck

clean_lone(c)


def despeckle(cv):
    """A lone tone inside one material (its four neighbours the same ramp, none its tone) takes
    the tone most of them have: at this size such a pixel reads as noise, not form."""
    for _ in range(2):
        for (x, y), (part, ramp, t) in list(cv.cell.items()):
            ns = [cv.get(x + dx, y + dy) for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))]
            if all(n and n[1] == ramp for n in ns) and all(n[2] != t for n in ns):
                tones = [n[2] for n in ns]
                cv.put(x, y, part, ramp, max(set(tones), key=tones.count))


despeckle(c)

ORDER = ["ffar", "bfar", "cloak", "body", "head", "fnear", "bnear", "blanket", "rider"]
HEAD = """# The Wayfarer on a stag: an original character for Doug's artist examples (milestone 14, the
# small-silhouette tier): about 26 px tall with the antlers, a hooded rider in a long indigo cloak
# seated on a red blanket on a russet stag with pale antlers. Painted by tools/artist/rider.py;
# tones are placed by hand from simple lit forms (top-left key), the style draws the outline.
sprite rider %dx%d
ink #120e18
pass rim side=right steps=2 ramps=fur,blanket
pass outline mode=selective soften=0.0 tones=1
""" % (W, H)
path = sys.argv[1] if len(sys.argv) > 1 else "rider.char"
cm = write_char(c, path, HEAD, RAMPS, ORDER)
rig = open(os.path.join(HERE, "rider_rig.txt"), encoding="utf-8").read() + open(os.path.join(HERE, "rider_clips.txt"), encoding="utf-8").read()


def chars(p):
    return "".join(ch for k, ch in cm.items() if k[0] == p)


rig = re.sub(r"chars=((?:@\w+)+)", lambda m: "chars=" + "".join(chars(p) for p in m.group(1).split("@")[1:]), rig)
open(path, "a", encoding="utf-8", newline="\n").write(rig)
