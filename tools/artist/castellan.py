import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from paint import *  # noqa: E402

W, H = 54, 74
c = Canvas(W, H)
OX, OY = 2, 2  # everything drawn shifted by this (room for the plume and the halberd's top)

RAMPS = [
    ("plate", "gen=#5a5f6e steps=8 hue=70 sat=0.35 spread=0.8"),
    ("crimson", "gen=#6a2230 steps=7 hue=26 sat=0.4 spread=0.5"),
    ("gold", "gen=#a88438 steps=6 hue=18 sat=0.45 spread=0.5"),
    ("wood", "gen=#5e4232 steps=5 hue=16 spread=0.36"),
    ("leather", "gen=#4a3632 steps=5 hue=16 spread=0.36"),
    ("cloak", "gen=#2e2a3a steps=5 hue=14 spread=0.3"),
]


def P(pts):
    return [(x + OX, y + OY) for x, y in pts]


def metal(part, cells, normals, lo=0, hi=7):
    shade(c, normals, part, "plate", 8, lo=lo, hi=hi, metal=True)


def cyl(part, a, b, r, lo=0, hi=7, bulge=0.0):
    a = (a[0] + OX, a[1] + OY)
    b = (b[0] + OX, b[1] + OY)
    cells = capsule_cells(a, b, r)
    metal(part, cells, cyl_normal(cells, a, b, r, bulge), lo, hi)
    return cells


def ball(part, cx, cy, rx, ry, lo=0, hi=7, flat=0.0, light_off=(0, 0)):
    cx, cy = cx + OX, cy + OY
    cells = ellipse_cells(cx, cy, rx, ry)
    metal(part, cells, sphere_normal(cells, cx + light_off[0], cy + light_off[1], rx, ry, flat), lo, hi)
    return cells


def cloth(part, ramp, pts, steps, base, folds, lo=0, hi=None, light_x=None, phase=0.0, freq=1.2, ragged=None):
    """Cloth: tone falls off left to right across the shape (lit left), vertical folds as clusters
    (a lit ridge beside a dark trough), a ragged hem."""
    hi = steps - 1 if hi is None else hi
    pts = P(pts)
    cells = poly_cells(pts)
    xs = [p[0] for p in pts]
    x0, x1 = min(xs), max(xs)
    ys = [p[1] for p in pts]
    y0, y1 = min(ys), max(ys)
    out = []
    for (x, y) in cells:
        if ragged and y > y1 - 4:
            # A torn hem: some columns end early.
            cut = ragged[(x - int(x0)) % len(ragged)]
            if y > y1 - cut:
                continue
        u = (x + 0.5 - x0) / max(1, x1 - x0)
        t = base + (1 if u < 0.25 else 0 if u < 0.6 else -1 if u < 0.85 else -2)
        depth = (y - y0) / max(1, y1 - y0)
        f = math.sin((x + 0.5 - x0 + depth * 1.5) * freq + phase)
        if depth > folds:
            if f > 0.6:
                t += 1
            elif f < -0.45:
                t -= 1
        c.put(x, y, part, ramp, max(lo, min(hi, t)))
        out.append((x, y))
    return out


# ---------------- cloak (behind everything, from the far shoulder) ----------------
cloth("cloak", "cloak", [(9, 18), (17, 15), (20, 18), (19, 40), (17, 58), (6, 58), (4, 46), (6, 30)], 5, 2, 0.15,
      ragged=[0, 2, 1, 3, 0, 1, 2, 0, 3, 1, 0, 2], freq=1.0, phase=0.6)

# ---------------- plume (from the helm's crest, sweeping back) ----------------
plume = []
for i in range(16):
    t = i / 15
    x = 20 - t * 9 - t * t * 2
    y = 4 + t * 3 + t * t * 9
    for k in range(-1, 2 if i < 12 else 1):
        plume.append((int(round(x + OX)), int(round(y + OY + k))))
for (x, y) in plume:
    c.put(x, y, "plume", "crimson", 3)
for i, (x, y) in enumerate(plume):
    above = (x, y - 1) not in plume
    below = (x, y + 1) not in plume
    c.put(x, y, "plume", "crimson", 5 if above else 1 if below else 3)

# ---------------- far leg ----------------
cyl("fthigh", (19.5, 36), (18.5, 46), 3.0, 0, 5)
ball("fshin", 18.4, 47.5, 2.6, 2.2, 0, 5)
cyl("fshin", (18.3, 49), (18, 61), 2.3, 0, 5)
ft = poly_cells(P([(15, 61), (20, 60.5), (23.5, 63.5), (23.5, 65), (15, 65)]))
metal("ffoot", ft, plane_normal(ft, (-0.1, -0.7, 0.7)), 0, 5)

# ---------------- far arm (behind the body) ----------------
cyl("farm", (15, 20), (14, 27), 2.3, 0, 5)
ball("ffore", 14, 28, 2.3, 2.0, 0, 5)
cyl("ffore", (14.2, 29), (16.5, 34), 2.1, 0, 5)
ball("ffore", 17, 35, 2.1, 2.0, 0, 4)

# ---------------- body ----------------
# Faulds: lames under the waist.
for k, y0 in enumerate((30, 32.5, 35)):
    lame = poly_cells(P([(15.5 - k * 0.7, y0), (28.5 + k * 0.7, y0), (29 + k * 0.7, y0 + 2.5), (15 - k * 0.7, y0 + 2.5)]))
    nm = {}
    for (x, y) in lame:
        s = max(-0.95, min(0.95, (x + 0.5 - 22 - OX) / 8.0))
        nm[(x, y)] = norm((s, -0.3 + 0.2 * (y - y0 - OY), math.sqrt(1 - s * s)))
    metal("body", lame, nm, 1)
    yy = int(y0 + OY + 2)
    for x in range(0, W):
        if c.get(x, yy) and c.get(x, yy)[0] == "body":
            c.put(x, yy, "body", "plate", 0)
# Breastplate.
bp = poly_cells(P([(15.5, 17), (28, 17), (29.5, 23), (28, 30), (16, 30), (14.5, 23)]))
nm = {}
for (x, y) in bp:
    s = max(-0.95, min(0.95, (x + 0.5 - 21.5 - OX) / 7.5))
    # Two planes meeting at a ridge a little left of centre; the right plane turns away.
    nm[(x, y)] = norm((-0.35 if s < -0.15 else 0.5 + 0.4 * s, -0.4 + 0.06 * (y - 17 - OY), 0.75))
metal("body", bp, nm, 1)
for y in range(18, 29):
    c.put(int(20.5 + OX), y + OY, "body", "plate", 6 if y < 23 else 5)
# Gorget.
gg = poly_cells(P([(17.5, 13.5), (26, 13.5), (26.5, 17.5), (17, 17.5)]))
metal("body", gg, cyl_normal(gg, (22 + OX, 10 + OY), (22 + OX, 22 + OY), 5.0), 1)
for x in range(0, W):
    if c.get(x, 15 + OY) and c.get(x, 15 + OY)[0] == "body":
        c.put(x, 15 + OY, "body", "plate", 1 if x < 22 + OX else 0)
# Far pauldron with a gold rim.
pf = ball("body", 16, 19, 3.8, 3.2, 0, 6, light_off=(0.5, 0.5))
# Tabard: narrow at the chest, flaring, a torn hem; the gold ring of the order on the chest.
tb = cloth("tabard", "crimson", [(18, 18), (25.5, 18), (26.5, 30), (28.5, 52), (16, 52), (17.5, 30)], 7, 3, 0.45,
           ragged=[0, 1, 3, 0, 2, 0, 0, 3, 1, 0, 2, 0, 1], freq=1.3)
for (x, y) in tb:
    if y < 20 + OY and (x - 1, y) in tb and (x + 1, y) in tb:
        c.put(x, y, "tabard", "gold", 3 if x > 22 + OX else 4)
    side = (x - 1, y) not in tb or (x + 1, y) not in tb
    if side and y > 20 + OY and y < 46 + OY:
        c.put(x, y, "tabard", "gold", 3 if (x - 1, y) not in tb else 1)
for dy in range(-3, 4):
    for dx in range(-3, 4):
        d = abs(dx) + abs(dy)
        if d == 3 or (d == 2 and dx == 0 and dy == 0):
            pass
        if d == 3 or d == 2:
            x, y = 22 + dx + OX, 24 + dy + OY
            c.put(x, y, "tabard", "gold", (5 if dx <= 0 and dy <= 0 else 3 if dx <= 0 or dy <= 0 else 2) if d == 3 else (4 if dx + dy <= 0 else 2))
c.put(22 + OX, 24 + OY, "tabard", "crimson", 1)
# Belt over the tabard, a gold buckle.
for x in range(15, 30):
    c.put(x + OX, 29 + OY, "body", "leather", 3 if x < 21 else 2)
    c.put(x + OX, 30 + OY, "body", "leather", 1)
for (x, y, t) in [(21, 29, 5), (22, 29, 4), (23, 29, 3), (21, 30, 3), (23, 30, 2)]:
    c.put(x + OX, y + OY, "body", "gold", t)

# ---------------- head: a rounded armet, its visor forward ----------------
hd = poly_cells(P([(18, 8), (19.5, 5.5), (22.5, 4.5), (25.5, 5.5), (27, 8), (27.5, 11), (29, 12.5), (27.5, 14.5), (18, 14.5), (17.5, 11)]))
nm = {}
for (x, y) in hd:
    s = max(-0.95, min(0.95, (x + 0.5 - 23.0 - OX) / 5.2))
    top = max(0.0, (9.5 - (y + 0.5 - OY)) / 5.0)
    nm[(x, y)] = norm((s + 0.25, -0.1 - top, math.sqrt(max(0.05, 1 - s * s))))
metal("head", hd, nm, 1, 7)
# Visor: the slit, the breaths, the brow ridge and a gilded band.
for x in range(23, 29):
    c.put(x + OX, 10 + OY, "head", "plate", 0)
c.put(25 + OX, 10 + OY, "head", "gold", 4)  # an eye catching the light behind the slit
for x in range(18, 28):
    c.put(x + OX, 8 + OY, "head", "gold", 4 if x < 21 else 3 if x < 25 else 1)
for (x, y) in [(25, 12), (26, 12), (24, 13)]:
    c.put(x + OX, y + OY, "head", "plate", 1)
for y in range(5, 8):
    c.put(21 + OX, y + OY, "head", "plate", 7 if y < 7 else 6)

# ---------------- near pauldron, layered, gold rim ----------------
for k, (cx, cy, rx, ry) in enumerate(((27.5, 18, 4.6, 3.4), (28.2, 21.3, 3.6, 1.9), (28.6, 23.4, 3.0, 1.6))):
    pp = ball("arm", cx, cy, rx, ry, 1, 7, light_off=(0.3, 0.8 if k else 0.3))
    bottom = [(x, y) for (x, y) in pp if (x, y + 1) not in pp]
    for (x, y) in bottom:
        c.put(x, y, "arm", "gold", 3 if x < cx + OX else 1)

# ---------------- near leg ----------------
cyl("thigh", (25, 36), (25.8, 46), 3.1, 1, 5)
ball("shin", 26, 47.6, 2.7, 2.3, 1, 7)
cyl("shin", (26, 49.2), (26, 61), 2.4, 1, 6)
for x in range(22, 30):
    for (yy, t) in ((45, 0), (50, 0)):
        if c.get(x + OX, yy + OY) and c.get(x + OX, yy + OY)[0] in ("thigh", "shin"):
            c.put(x + OX, yy + OY, c.get(x + OX, yy + OY)[0], "plate", t)
c.put(26 + OX, 47 + OY, "shin", "gold", 4)
c.put(18 + OX, 47 + OY, "fshin", "gold", 2)
ft = poly_cells(P([(23, 61), (28.5, 60.5), (32.5, 63.5), (32.5, 65), (23, 65)]))
metal("foot", ft, plane_normal(ft, (-0.1, -0.7, 0.7)), 1)

# ---------------- near arm ----------------
cyl("arm", (29, 24), (29.5, 28), 2.3, 1)
ball("fore", 29.8, 29.4, 2.4, 2.1, 1)
cyl("fore", (30, 30.5), (32.6, 34.4), 2.2, 1)

# Gauntlet round the shaft.
ball("fore", 34.4, 35.4, 2.4, 2.3, 1, 6)
for x in range(32, 37):
    c.put(x + OX, 36 + OY, "fore", "plate", 1 if x < 36 else 0)

# ---------------- halberd ----------------
X = 34 + OX
wood_haft(c, X, 3, 52, "halberd")
for y in range(49, 52):
    c.put(X, y, "halberd", "plate", 4)
    c.put(X + 1, y, "halberd", "plate", 2)
for y in range(16, 21):
    c.put(X, y, "halberd", "plate", 5)
    c.put(X + 1, y, "halberd", "plate", 2)
for y in range(0, 3):
    c.put(X, y, "halberd", "plate", 7 if y == 0 else 6)
    c.put(X + 1, y, "halberd", "plate", 3)
blade = poly_cells([(X + 2, 4), (X + 5, 3), (X + 7.5, 5.5), (X + 8.5, 8.5), (X + 7.5, 11.5), (X + 5, 13), (X + 2, 11)])
for (x, y) in blade:
    edge = (x + 1, y) not in blade
    # Polished blade: lit at the top, a dark reflected band slanting across below the light, then
    # a lighter bounce toward the lower edge; the cutting edge bright.
    d = y - 0.35 * (x - X)
    t = 7 if edge and y < 8 else 5 if edge else 6 if d < 6 else 4 if d < 7.5 else 1 if d < 9 else 3
    c.put(x, y, "halberd", "plate", t)
blade = [(x, y) for (x, y) in blade if y >= 4]
for y in sorted(set(y for _, y in blade)):
    xs = [x for x, yy in blade if yy == y]
    for x in range(X + 2, min(xs)):
        c.put(x, y, "halberd", "plate", 4)
    c.put(X + 2, y, "halberd", "plate", 5 if y < 9 else 3)
for (x, y) in list(c.cell):
    if c.cell[(x, y)][0] == "halberd" and y < 4 and x > X + 1:
        c.erase(x, y)
for (x, y) in [(X - 3, 7), (X - 2, 7), (X - 1, 7), (X - 4, 8), (X - 3, 8), (X - 2, 8), (X - 1, 8), (X - 1, 9)]:
    c.put(x, y, "halberd", "plate", 6 if y == 7 else 2)
clean_lone(c)

ORDER = ["cloak", "plume", "ffoot", "fshin", "fthigh", "farm", "ffore", "body", "tabard", "head", "thigh", "shin", "foot", "arm", "fore", "halberd"]
HEAD = """# The Castellan: an original character for Doug's artist examples (milestones 9 and 10). Ornate plate
# armour, a crimson tabard with the gold lozenge of his order, a cloak and a plume, a halberd. Every
# pixel's tone is placed (one region char per part, material and tone), not shaded by the style;
# the style only draws the selective outline. Ramps are generated in Oklab with hue shifts.
sprite castellan %dx%d
ink #120d16
pass rim side=right steps=2
pass outline mode=selective soften=0.0 tones=1
""" % (W, H)
cm = write_char(c, sys.argv[1] if len(sys.argv) > 1 else "castellan.char", HEAD, RAMPS, ORDER)
path = sys.argv[1] if len(sys.argv) > 1 else "castellan.char"
rig = open(os.path.join(HERE, "castellan_rig.txt"), encoding="utf-8").read() + open(os.path.join(HERE, "castellan_clips.txt"), encoding="utf-8").read()
def chars(p):
    return "".join(ch for k, ch in cm.items() if k[0] == p)
rig = re.sub(r"chars=((?:@\w+)+)", lambda m: "chars=" + "".join(chars(p) for p in m.group(1).split("@")[1:]), rig)
open(path, "a", encoding="utf-8", newline="\n").write(rig)
