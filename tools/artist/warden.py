import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from paint import *  # noqa: E402

# The Lantern Warden: a 32-px unit for a tactics battle map (milestone 12, the Final Fantasy
# Tactics tier). Drawn in the two diagonal facings a tactics map uses, front (toward the viewer,
# down and to the right) and back (away, up and to the left); mirrored they give the other two.
# A wide-brimmed hat, a long slate coat, a tabard in the team's colour with a pale sigil, dark
# boots, and a hand lantern with a glowing pane. The team colour is one ramp, `tabard`, so the
# four teams are four palette rows of the same drawing.
W, H = 32, 38
OX, OY = 4, 3

RAMPS = [
    ("coat", "gen=#3e4250 steps=5 hue=26 sat=0.3 spread=0.5"),
    ("tabard", "gen=#2e4c8c steps=5 hue=28 sat=0.5 spread=0.55"),
    ("hat", "gen=#5a4030 steps=4 hue=18 sat=0.45 spread=0.4"),
    ("skin", "gen=#c89070 steps=4 hue=22 sat=0.4 spread=0.4"),
    ("boot", "gen=#3a2c28 steps=4 hue=14 spread=0.4"),
    ("brass", "gen=#a8823a steps=5 hue=20 sat=0.5 spread=0.5"),
    ("linen", "gen=#c4ae84 steps=4 hue=26 sat=0.55 spread=0.36"),
]
GLOW = "#ffd27a"
FLAME = "#fff4c8"


class Painter:
    def __init__(self):
        self.c = Canvas(W, H)

    def put(self, x, y, part, ramp, t):
        self.c.put(x + OX, y + OY, part, ramp, t)

    def poly(self, pts):
        return poly_cells([(x + OX, y + OY) for x, y in pts])

    def fill(self, part, ramp, pts, tone_of):
        cells = self.poly(pts)
        for (x, y) in cells:
            self.c.put(x, y, part, ramp, tone_of(x - OX, y - OY))
        return cells

    def limb(self, part, ramp, a, b, r, lo, hi):
        a, b = (a[0] + OX, a[1] + OY), (b[0] + OX, b[1] + OY)
        cells = capsule_cells(a, b, r)
        shade(self.c, cyl_normal(cells, a, b, r), part, ramp, 5, lo=lo, hi=hi)
        return cells

    def lantern(self, x, y, part="lantern"):
        """A hand lantern hanging from (x, y): a brass ring, a cap, a glowing pane, a base."""
        self.put(x, y, part, "brass", 2)
        for dx in (-1, 0, 1):
            self.put(x + dx, y + 1, part, "brass", 3 if dx < 1 else 1)
        for yy in (y + 2, y + 3, y + 4):
            self.put(x - 1, yy, part, "brass", 2)
            self.put(x + 1, yy, part, "brass", 1)
            self.put(x, yy, part, "pane", 0)
        self.put(x, y + 3, part, "flame", 0)
        for dx in (-1, 0, 1):
            self.put(x + dx, y + 5, part, "brass", 2 if dx < 1 else 0)

    def hat(self, cx, back=False):
        # brim: a wide flat ellipse, lit on top at the left; crown: a rounded block above it
        brim = ellipse_cells(cx + OX, 4.4 + OY, 7.4, 1.6)
        for (x, y) in brim:
            xx, yy = x - OX, y - OY
            t = 2 if yy <= 3 else 1 if yy == 4 else 0
            if t == 2 and xx > cx + 3:
                t = 1
            self.c.put(x, y, "hat", "hat", t)
        crown = poly_cells([(cx - 3.6 + OX, 3.8 + OY), (cx - 3 + OX, -0.2 + OY), (cx + 3 + OX, -0.2 + OY), (cx + 3.6 + OX, 3.8 + OY)])
        for (x, y) in crown:
            xx = x - OX
            t = 2 if xx < cx - 0.5 else 1 if xx < cx + 2 else 0
            if y - OY == 0 and xx < cx + 1:
                t = 3  # the crown's top catches the key light
            self.c.put(x, y, "hat", "hat", t)
        for x in range(int(cx - 3), int(cx + 4)):
            self.put(x, 3, "hat", "tabard", 1 if back else 2)  # the band, in the team's colour


# ---------------------------------------------------------------- front: toward the viewer, facing right
def front():
    p = Painter()
    cx = 12.5
    # legs and boots, the near (right of the figure, viewer's left) a step ahead
    p.fill("fleg", "coat", [(13.5, 25), (16.5, 25), (16.5, 30), (13.5, 30)], lambda x, y: 1)
    for x in range(13, 18):
        p.put(x, 30, "fleg", "boot", 1)
        p.put(x, 31, "fleg", "boot", 0)
    p.fill("leg", "coat", [(9, 25), (12.5, 25), (12.5, 30), (9, 30)], lambda x, y: 2 if x < 11 else 1)
    for x in range(8, 13):
        p.put(x, 30, "leg", "boot", 2 if x < 11 else 1)
        p.put(x, 31, "leg", "boot", 1 if x < 12 else 0)
    # the far arm (viewer's right), behind the coat
    p.limb("farm", "coat", (18, 12.5), (19.5, 18.5), 1.6, 0, 2)
    for (x, y) in ellipse_cells(19.8 + OX, 19.6 + OY, 1.2, 1.1):
        p.c.put(x, y, "farm", "skin", 1)
    # the coat: shoulders to a flared hem, lit on the left
    p.fill("body", "coat", [(7.5, 11), (18, 11), (19, 17), (20.5, 26), (5.5, 26), (6.5, 17)],
           lambda x, y: 3 if x < 9 else 2 if x < 15 else 1)
    for y in range(18, 26):
        p.put(7 + (y - 18) // 4, y, "body", "coat", 2)  # a fold toward the hem
    # the tabard over it: the team's colour, a pale sigil (a ring and a bar, the warden's lamp)
    # turned toward the right: the panel sits right of the body's middle, its far edge in shadow
    p.fill("tabard", "tabard", [(11.5, 11), (17, 11), (17.5, 25.5), (11, 25.5)],
           lambda x, y: 3 if x < 13 else 2 if x < 16 else 1)
    for x in range(9, 18):
        if p.c.get(x + OX, 25 + OY):
            p.put(x, 25, "tabard", "tabard", 0)  # the hem's shadow
    for (x, y, t) in [(14, 14, 2), (13, 15, 2), (15, 15, 1), (13, 16, 2), (15, 16, 1), (14, 17, 1), (14, 18, 1)]:
        p.put(x, y, "tabard", "linen", t)  # the sigil: a flame in a lozenge, the warden's lamp
    p.put(14, 15, "tabard", "tabard", 4)
    p.put(14, 16, "tabard", "tabard", 3)
    for x in range(6, 21):
        if p.c.get(x + OX, 21 + OY):
            p.put(x, 21, "belt", "boot", 1 if x < 15 else 0)  # the belt
    p.put(13, 21, "belt", "brass", 3)
    # the head under the hat: the face turned toward the right, eyes in the brim's shadow
    hc = (cx + 1.0 + OX, 7.2 + OY)
    hd = ellipse_cells(hc[0], hc[1], 3.6, 3.6)
    shade(p.c, sphere_normal(hd, hc[0], hc[1], 3.6, 3.6, flat=0.35), "head", "skin", 4, lo=1, hi=3)
    for x in range(int(cx - 3), int(cx + 5)):
        if p.c.get(x + OX, 5 + OY):
            p.put(x, 5, "head", "skin", 1)  # the brim's shadow over the brow
    p.put(14, 7, "head", "boot", 0)  # the eyes, turned right: the far one near the cheek's edge
    p.put(16, 7, "head", "boot", 0)
    p.put(17, 8, "head", "skin", 3)  # the nose catching the light at the profile's edge
    p.put(15, 9, "head", "skin", 1)  # the mouth's shade
    p.put(10, 7, "head", "hat", 1)   # hair at the near temple
    for (x, y) in [(10, 10), (11, 10), (12, 10), (13, 10), (14, 10), (15, 10)]:
        p.put(x, y, "head", "linen", 1 if x > 13 else 2)  # the collar
    p.hat(cx + 0.5)
    # the near arm (viewer's left), the hand holding the lantern out at the side
    a = p.limb("arm", "coat", (7.5, 12.5), (5.5, 18.5), 1.7, 2, 4)
    for (x, y) in ellipse_cells(5.2 + OX, 19.4 + OY, 1.2, 1.1):
        p.c.put(x, y, "arm", "skin", 2)
    p.lantern(4, 20)
    clean_lone(p.c)
    return p.c


# ---------------------------------------------------------------- back: away from the viewer, facing up and left
def back():
    p = Painter()
    cx = 12.5
    p.fill("leg", "coat", [(13.5, 25), (17, 25), (17, 30), (13.5, 30)], lambda x, y: 1)
    for x in range(13, 18):
        p.put(x, 30, "leg", "boot", 1)
        p.put(x, 31, "leg", "boot", 0)
    p.fill("fleg", "coat", [(8.5, 25), (12.5, 25), (12.5, 29), (8.5, 29)], lambda x, y: 2 if x < 11 else 1)
    for x in range(8, 13):
        p.put(x, 29, "fleg", "boot", 1)
        p.put(x, 30, "fleg", "boot", 0)
    # the near arm is on the viewer's right now; the lantern hand at the left, ahead of the body
    p.fill("body", "coat", [(7.5, 11), (18, 11), (19, 17), (20.5, 26), (5.5, 26), (6.5, 17)],
           lambda x, y: 2 if x < 9 else 1 if x < 17 else 0)
    for y in range(22, 26):
        p.put(11, y, "body", "coat", 0)  # the coat's back vent
    for x in range(6, 21):
        if p.c.get(x + OX, 21 + OY):
            p.put(x, 21, "belt", "boot", 1 if x < 15 else 0)
    # the tabard's back panel, the team's colour, narrower, a fold down its middle
    p.fill("tabard", "tabard", [(8.5, 11), (14.5, 11), (15, 21), (8, 21)],
           lambda x, y: 2 if x < 11 else 1)
    for y in range(12, 21):
        p.put(11, y, "tabard", "tabard", 0)
    for x in range(9, 18):
        if p.c.get(x + OX, 11 + OY):
            p.put(x, 11, "tabard", "tabard", 3 if x < 13 else 2)  # the shoulders catch the key light
    # the head seen from behind: the nape and the hair, the hat over it
    hc = (cx + OX, 7.8 + OY)
    hd = ellipse_cells(hc[0], hc[1], 3.4, 3.0)
    for (x, y) in hd:
        p.c.put(x, y, "head", "hat", 1 if x - OX < cx + 1 else 0)  # the hair
    for x in range(10, 16):
        p.put(x, 10, "head", "skin", 1)  # the nape
    p.hat(cx, back=True)
    a = p.limb("arm", "coat", (18, 12.5), (20, 18.5), 1.7, 1, 2)
    for (x, y) in ellipse_cells(20.3 + OX, 19.4 + OY, 1.2, 1.1):
        p.c.put(x, y, "arm", "skin", 1)
    p.limb("farm", "coat", (7.5, 12.5), (5.5, 18.5), 1.6, 1, 3)
    for (x, y) in ellipse_cells(5.2 + OX, 19.4 + OY, 1.2, 1.1):
        p.c.put(x, y, "farm", "skin", 2)
    p.lantern(4, 20)  # the lantern in the left hand, seen past the hip
    clean_lone(p.c)
    return p.c


ORDER = ["fleg", "farm", "leg", "body", "tabard", "belt", "head", "hat", "arm", "lantern"]
HEAD = """# The Lantern Warden: an original character for Doug's artist examples (milestone 12, the tactics
# tier): a 32-px battle-map unit in the two diagonal facings, front (main) and back, mirrored to
# four. A wide-brimmed hat, a long slate coat, a tabard in the team's colour with a pale sigil,
# and a hand lantern whose pane glows. The four teams are palette rows of the `tabard` ramp.
# Painted by tools/artist/warden.py; tones are placed by hand from simple lit forms (top-left key).
sprite warden %dx%d
ink #14101a
pass rim side=right steps=2 ramps=coat,hat
pass outline mode=selective soften=0.0 tones=1
glow %s %s
""" % (W, H, GLOW, FLAME)
FLATS = {"pane": [GLOW], "flame": [FLAME]}
TEAMS = """
# The four teams: rows of the tabard ramp (and the hat's band, which takes it).
palette blue tabard=gen:#2e4c8c
palette red tabard=gen:#8c2a2e
palette green tabard=gen:#2e6a40
palette gold tabard=gen:#9a7424
"""
path = sys.argv[1] if len(sys.argv) > 1 else "warden.char"
cm = write_char(front(), path, HEAD, RAMPS, ORDER, flats=FLATS, views={"back": back()})
rig = TEAMS + open(os.path.join(HERE, "warden_rig.txt"), encoding="utf-8").read() + open(os.path.join(HERE, "warden_clips.txt"), encoding="utf-8").read()


def chars(p):
    return "".join(ch for k, ch in cm.items() if k[0] == p)


rig = re.sub(r"chars=((?:@\w+)+)", lambda m: "chars=" + "".join(chars(p) for p in m.group(1).split("@")[1:]), rig)
open(path, "a", encoding="utf-8", newline="\n").write(rig)
