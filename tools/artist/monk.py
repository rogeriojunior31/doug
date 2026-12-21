import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from paint import *  # noqa: E402

# The Ember Monk: about 40 px tall, chunky and warm, made for a turn-based RPG party (milestone 13,
# the Sea of Stars tier). A shaved head with a small topknot, a saffron wrap robe crossed at the
# chest and belted with a teal sash, indigo leg wraps, sandals, linen forearm wraps, and a long
# quarterstaff with brass caps. Three drawings: the side (main, facing right), the front and the
# back, for a turnaround.
W, H = 40, 48
OX, OY = 7, 3

RAMPS = [
    ("robe", "gen=#c4682c steps=6 hue=34 sat=0.55 spread=0.55"),
    ("sash", "gen=#2c6a6c steps=5 hue=24 sat=0.45 spread=0.45"),
    ("skin", "gen=#c08458 steps=5 hue=24 sat=0.45 spread=0.45"),
    ("wrap", "gen=#3c3656 steps=5 hue=28 sat=0.3 spread=0.42"),
    ("linen", "gen=#d0c4a8 steps=4 hue=18 spread=0.35"),
    ("wood", "gen=#7a5434 steps=5 hue=20 sat=0.45 spread=0.45"),
    ("brass", "gen=#b08a3a steps=5 hue=20 sat=0.5 spread=0.5"),
    ("hair", "gen=#2e2430 steps=3 hue=16 spread=0.3"),
]


class Painter:
    def __init__(self):
        self.c = Canvas(W, H)

    def put(self, x, y, part, ramp, t):
        self.c.put(x + OX, y + OY, part, ramp, t)

    def poly(self, pts):
        return poly_cells([(x + OX, y + OY) for x, y in pts])

    def cloth(self, part, ramp, pts, base, hi, lo=0, freq=1.4, folds=0.45, light=0.3):
        cells = self.poly(pts)
        xs = [p[0] + OX for p in pts]
        ys = [p[1] + OY for p in pts]
        x0, x1, y0, y1 = min(xs), max(xs), min(ys), max(ys)
        for (x, y) in cells:
            u = (x + 0.5 - x0) / max(1, x1 - x0)
            t = base + (1 if u < light else 0 if u < 0.72 else -1)
            depth = (y - y0) / max(1, y1 - y0)
            f = math.sin((x + 0.5 - x0 + depth * 2.0) * freq)
            if depth > folds:
                if f > 0.72:
                    t += 1
                elif f < -0.6:
                    t -= 1
            self.c.put(x, y, part, ramp, max(lo, min(hi, t)))
        return cells

    def limb(self, part, ramp, a, b, r, lo, hi):
        a, b = (a[0] + OX, a[1] + OY), (b[0] + OX, b[1] + OY)
        cells = capsule_cells(a, b, r)
        shade(self.c, cyl_normal(cells, a, b, r), part, ramp, 6, lo=lo, hi=hi)
        return cells

    def apart(self, cells, part, ramp, tone, inward):
        """The edge of a limb lying over the body, darkened on the side toward it (`inward` -1 or
        1): the sleeve reads apart from the robe beneath it."""
        own = set(cells)
        for (x, y) in cells:
            n = self.c.get(x + inward, y)
            if (x + inward, y) not in own and n and n[0] in ("body", "skirt") and self.c.get(x, y)[1] == ramp:
                self.c.put(x, y, part, ramp, tone)
                if n[1] == "robe":
                    self.c.put(x + inward, y, n[0], "robe", 1)  # the shadow the arm casts on the robe

    def head(self, cx, cy, rx, ry, face=True, back=False, front=False):
        hc = (cx + OX, cy + OY)
        cells = ellipse_cells(hc[0], hc[1], rx, ry)
        shade(self.c, sphere_normal(cells, hc[0], hc[1], rx, ry, flat=0.15), "head", "skin", 5, lo=1, hi=4, gamma=1.5)
        if face:
            paint_face(self.c, hc[0], hc[1], rx, mood="calm", ear=True, jaw=True)
        return cells

    def staff(self, x, y0, y1, part="staff"):
        # A clean lacquered haft, lit and shadow columns (grain would not survive the diagonals).
        for y in range(y0, y1):
            self.put(x, y, part, "wood", 3)
            self.put(x + 1, y, part, "wood", 1)
        for y in (y0, y0 + 1, y1 - 2, y1 - 1):
            self.put(x, y, part, "brass", 4)
            self.put(x + 1, y, part, "brass", 2)


# ---------------------------------------------------------------- side (main), facing right
def side():
    p = Painter()
    # sash tails at the back, hanging from the knot
    for (x, y, t) in [(11, 22, 2), (10, 23, 2), (10, 24, 1), (9, 25, 2), (9, 26, 1), (9, 27, 1), (8, 28, 0),
                      (12, 23, 1), (11, 24, 1), (11, 25, 1), (10, 26, 0)]:
        p.put(x, y, "tails", "sash", t)
    # far leg: wraps and sandal, a step behind
    p.cloth("fleg", "wrap", [(14, 30), (17.5, 30), (17, 37), (14, 37)], 1, 2)
    for x in range(13, 18):
        p.put(x, 37, "fleg", "skin", 1)
        p.put(x, 38, "fleg", "wood", 0)
    # near leg
    p.cloth("leg", "wrap", [(18, 30), (22, 30), (22.5, 37), (18.5, 37)], 2, 4)
    for y in (32, 34):
        for x in range(18, 23):
            if p.c.get(x + OX, y + OY):
                p.put(x, y, "leg", "wrap", 1)  # the wraps' bands
    for x in range(18, 24):
        p.put(x, 37, "leg", "skin", 3 if x < 22 else 2)
        p.put(x, 38, "leg", "wood", 1)
    p.put(20, 37, "leg", "wood", 2)  # sandal strap
    # far arm, behind
    p.limb("farm", "robe", (14, 12.5), (13, 19), 1.9, 0, 2)
    for (x, y) in ellipse_cells(13 + OX, 20.5 + OY, 1.4, 1.3):
        p.c.put(x, y, "farm", "skin", 1)
    # robe skirt to the knees, split at the front
    p.cloth("skirt", "robe", [(12.5, 22), (23, 22), (25, 31), (11, 31)], 3, 5, folds=0.2)
    for y in range(23, 31):
        p.put(22 + (y - 22) // 4, y, "skirt", "robe", 1)  # the split's shadow
    for x in range(11, 26):
        if p.c.get(x + OX, 30 + OY):
            p.put(x, 30, "skirt", "robe", 2 if x < 19 else 1)  # hem
    # torso, the wrap crossed at the chest
    p.cloth("body", "robe", [(13, 10), (22, 10), (23.5, 15), (23, 21), (13, 21), (12, 15)], 3, 5, folds=1.0)
    for i in range(0, 9):
        x, y = 21 - i // 2, 10 + i
        p.put(x, y, "body", "robe", 1)  # the lapel's edge
        p.put(x + 1, y, "body", "robe", 5 if i < 5 else 4)
    for (x, y) in [(20, 10), (21, 10), (22, 11), (21, 11)]:
        p.put(x, y, "body", "skin", 2)  # the chest where the robe opens
    # the sash, wide, knotted at the back
    for y in (20, 21, 22):
        for x in range(12, 24):
            if p.c.get(x + OX, y + OY) or y == 22:
                t = 3 if y == 20 else 2 if y == 21 else 1
                if x > 20:
                    t -= 1
                p.put(x, y, "body", "sash", max(0, t))
    for (x, y, t) in [(11, 20, 3), (11, 21, 2), (12, 22, 2)]:
        p.put(x, y, "body", "sash", t)
    # head: shaved, a small topknot at the back of the crown
    p.head(18.4, 5.2, 4.6, 4.9)
    for (x, y, t) in [(15, 0, 1), (16, 0, 2), (15, 1, 2), (16, 1, 2), (14, 1, 0), (14, 2, 1), (15, 2, 1)]:
        p.put(x, y, "head", "hair", t)
    for (x, y) in [(17, 1), (18, 1), (19, 1)]:
        p.put(x, y, "head", "skin", 4)  # the scalp's shine
    # near arm: sleeve, linen-wrapped forearm, hand on the staff
    ua = p.limb("arm", "robe", (20, 12.5), (21.5, 17), 2.1, 2, 5)
    fo = p.limb("fore", "linen", (21.8, 17.5), (25, 20), 1.6, 1, 3)
    for (x, y) in ellipse_cells(26 + OX, 20.4 + OY, 1.4, 1.4):
        p.c.put(x, y, "fore", "skin", 3 if x < 26 + OX else 2)
    for (x, y) in ua:
        if (x - 1, y) not in set(ua) and p.c.get(x, y)[1] == "robe":
            p.c.put(x, y, "arm", "robe", 1)
    # the quarterstaff, upright at the near hand
    p.staff(27, -1, 41)
    clean_lone(p.c)
    return p.c


# ---------------------------------------------------------------- front
def front():
    p = Painter()
    cx = 18.5
    for (x0, s) in ((14, -1), (19.5, 1)):
        p.cloth("leg" if s > 0 else "fleg", "wrap", [(x0, 30), (x0 + 4, 30), (x0 + 4, 37), (x0, 37)], 2 if s > 0 else 1, 3)
        for x in range(int(x0) - (1 if s < 0 else 0), int(x0) + 5):
            p.put(x, 37, "leg" if s > 0 else "fleg", "skin", 3 if s < 0 else 2)
            p.put(x, 38, "leg" if s > 0 else "fleg", "wood", 1)
    p.cloth("skirt", "robe", [(12, 22), (25, 22), (26.5, 31), (10.5, 31)], 3, 5, folds=0.2, light=0.35)
    for y in range(23, 31):
        p.put(18 + (y - 22) // 5, y, "skirt", "robe", 1)
    p.cloth("body", "robe", [(13, 10), (24, 10), (25, 15), (24, 21), (13, 21), (12, 15)], 3, 5, folds=1.0, light=0.35)
    for i in range(0, 9):  # the wrap crossing left over right
        p.put(21 - i // 2, 10 + i, "body", "robe", 1)
        p.put(22 - i // 2, 10 + i, "body", "robe", 5 if i < 5 else 4)
    for (x, y) in [(17, 10), (18, 10), (19, 10), (20, 10), (18, 11), (19, 11)]:
        p.put(x, y, "body", "skin", 3 if x < 19 else 2)
    for y in (20, 21, 22):
        for x in range(11, 27):
            if p.c.get(x + OX, y + OY):
                t = 3 if y == 20 else 2 if y == 21 else 1
                p.put(x, y, "body", "sash", t - (1 if x > 23 else 0))
    for (x, y, t) in [(17, 21, 4), (18, 21, 3), (17, 22, 3), (16, 23, 2), (19, 23, 2), (16, 24, 1), (19, 24, 1)]:
        p.put(x, y, "body", "sash", t)  # the knot, tied at the front
    # arms at the sides; the right hand (viewer's left) holds the staff
    a = p.limb("farm", "robe", (12, 12), (10.5, 18), 1.9, 2, 5)
    p.apart(a, "farm", "robe", 1, 1)
    p.limb("farm", "linen", (10.5, 18.5), (10, 21), 1.5, 1, 3)
    for (x, y) in ellipse_cells(10 + OX, 22 + OY, 1.4, 1.3):
        p.c.put(x, y, "farm", "skin", 3)
    a = p.limb("arm", "robe", (25, 12), (26.5, 18), 1.9, 1, 4)
    p.apart(a, "arm", "robe", 0, -1)
    p.limb("fore", "linen", (26.5, 18.5), (27, 21), 1.5, 0, 2)
    for (x, y) in ellipse_cells(27.4 + OX, 22 + OY, 1.4, 1.3):
        p.c.put(x, y, "fore", "skin", 2)
    hc = (cx + OX, 5.2 + OY)
    cells = ellipse_cells(hc[0], hc[1], 4.8, 4.9)
    shade(p.c, sphere_normal(cells, hc[0], hc[1], 4.8, 4.9, flat=0.15), "head", "skin", 5, lo=1, hi=4, gamma=1.5)
    for (x, y) in [(17, 1), (18, 1), (16, 2), (17, 2)]:
        p.put(x, y, "head", "skin", 4)
    for (x, y, t) in [(18, -1, 2), (19, -1, 1), (18, 0, 1)]:
        p.put(x, y, "head", "hair", t)  # the topknot seen over the crown
    # a face seen from the front: two eyes, brows, a nose's shade, a mouth
    for ex in (16, 21):
        p.put(ex, 5, "head", "hair", 0)
        p.put(ex, 6, "head", "hair", 0)
        p.put(ex - 1, 4, "head", "skin", 1)
        p.put(ex, 4, "head", "skin", 1)
    p.put(18, 7, "head", "skin", 2)
    p.put(19, 7, "head", "skin", 1)
    p.put(18, 8, "head", "skin", 1)
    p.put(19, 8, "head", "skin", 1)
    for (x, y) in [(13, 5), (13, 6), (24, 5), (24, 6)]:
        p.put(x, y, "head", "skin", 2)  # ears
    p.staff(28, -1, 41)
    clean_lone(p.c)
    return p.c


# ---------------------------------------------------------------- back
def back():
    p = Painter()
    cx = 18.5
    for (x0, s) in ((14, -1), (19.5, 1)):
        p.cloth("leg" if s > 0 else "fleg", "wrap", [(x0, 30), (x0 + 4, 30), (x0 + 4, 37), (x0, 37)], 2 if s < 0 else 1, 3)
        for x in range(int(x0), int(x0) + 5):
            p.put(x, 37, "leg" if s > 0 else "fleg", "skin", 1)
            p.put(x, 38, "leg" if s > 0 else "fleg", "wood", 0)
    p.cloth("skirt", "robe", [(12, 22), (25, 22), (26.5, 31), (10.5, 31)], 2, 4, folds=0.2, light=0.35)
    p.cloth("body", "robe", [(13, 10), (24, 10), (25, 15), (24, 21), (13, 21), (12, 15)], 2, 4, folds=1.0, light=0.35)
    for y in range(11, 20):
        p.put(18 if y % 2 else 19, y, "body", "robe", 1)  # the back seam
    for y in (20, 21, 22):
        for x in range(11, 27):
            if p.c.get(x + OX, y + OY):
                p.put(x, y, "body", "sash", (3 if y == 20 else 2 if y == 21 else 1) - (1 if x > 23 else 0))
    for (x, y, t) in [(17, 21, 3), (18, 21, 4), (19, 21, 3), (17, 22, 2), (18, 22, 3), (19, 22, 2),
                      (16, 23, 2), (20, 23, 2), (16, 24, 1), (20, 24, 1), (15, 25, 1), (21, 25, 1), (15, 26, 0), (21, 26, 0)]:
        p.put(x, y, "tails", "sash", t)  # the knot and its tails
    a = p.limb("arm", "robe", (12, 12), (10.5, 18), 1.9, 1, 4)
    p.apart(a, "arm", "robe", 0, 1)
    p.limb("fore", "linen", (10.5, 18.5), (10, 21), 1.5, 1, 3)
    for (x, y) in ellipse_cells(10 + OX, 22 + OY, 1.4, 1.3):
        p.c.put(x, y, "fore", "skin", 3)
    a = p.limb("farm", "robe", (25, 12), (26.5, 18), 1.9, 1, 3)
    p.apart(a, "farm", "robe", 0, -1)
    p.limb("farm", "linen", (26.5, 18.5), (27, 21), 1.5, 0, 2)
    for (x, y) in ellipse_cells(27.4 + OX, 22 + OY, 1.4, 1.3):
        p.c.put(x, y, "farm", "skin", 2)
    hc = (cx + OX, 5.2 + OY)
    cells = ellipse_cells(hc[0], hc[1], 4.8, 4.9)
    shade(p.c, sphere_normal(cells, hc[0], hc[1], 4.8, 4.9, flat=0.15), "head", "skin", 5, lo=0, hi=3, gamma=1.5)
    for (x, y, t) in [(18, -1, 2), (19, -1, 1), (17, 0, 1), (18, 0, 2), (19, 0, 1), (18, 1, 1)]:
        p.put(x, y, "head", "hair", t)
    for (x, y) in [(13, 5), (13, 6), (24, 5), (24, 6)]:
        p.put(x, y, "head", "skin", 2)
    for x in range(16, 22):
        p.put(x, 9, "head", "skin", 1)  # the nape in shadow
    p.staff(9, -1, 41)
    clean_lone(p.c)
    return p.c


ORDER = ["tails", "fleg", "farm", "leg", "skirt", "body", "head", "arm", "fore", "staff"]
HEAD = """# The Ember Monk: an original character for Doug's artist examples (milestone 13, the warm RPG
# tier): about 40 px tall and chunky, a shaved head with a topknot, a saffron wrap robe crossed at
# the chest, a teal sash knotted at the back, indigo leg wraps, sandals, linen forearm wraps, and a
# long quarterstaff with brass caps. Drawn from the side (main), the front and the back. Painted by
# tools/artist/monk.py; tones are placed by hand from simple lit forms (top-left key).
sprite monk %dx%d
ink #1a1020
pass rim side=right steps=2
pass outline mode=selective soften=0.0 tones=1
""" % (W, H)
path = sys.argv[1] if len(sys.argv) > 1 else "monk.char"
cm = write_char(side(), path, HEAD, RAMPS, ORDER, views={"front": front(), "back": back()})
rig = open(os.path.join(HERE, "monk_rig.txt"), encoding="utf-8").read() + open(os.path.join(HERE, "monk_clips.txt"), encoding="utf-8").read()


def chars(p):
    return "".join(ch for k, ch in cm.items() if k[0] == p)


rig = re.sub(r"chars=((?:@\w+)+)", lambda m: "chars=" + "".join(chars(p) for p in m.group(1).split("@")[1:]), rig)
open(path, "a", encoding="utf-8", newline="\n").write(rig)
