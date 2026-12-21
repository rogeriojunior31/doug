import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from paint import *  # noqa: E402

# The Bell-Warden Friar: an original 64-px baroque character (milestone 11's acceptance). A heavy
# oxblood-plum monastic habit with shaped fold clusters, a woven parchment scapular, a burnished
# bronze shoulder yoke, a tonsured head with a face in light and shadow, and a great bronze bell
# hung on an iron chain. Main drawing: standing (for the banner and the attack); `view kneel`:
# kneeling in vigil (for the idle).
W, H = 62, 74
OX, OY = 2, 2

RAMPS = [
    ("robe", "gen=#522634 steps=7 hue=26 sat=0.42 spread=0.54"),
    ("scap", "gen=#9a886c steps=6 hue=20 sat=0.35 spread=0.48"),
    ("bronze", "gen=#7e5c2c steps=8 hue=24 sat=0.46 spread=0.78"),
    ("iron", "gen=#4c505e steps=6 hue=60 sat=0.32 spread=0.50"),
    ("skin", "gen=#aa7a62 steps=6 hue=22 sat=0.42 spread=0.46"),
    ("hair", "gen=#382a2c steps=5 hue=20 sat=0.32 spread=0.36"),
    ("rope", "gen=#8c744c steps=5 hue=18 sat=0.38 spread=0.40"),
]


def cloth_base(cv, part, ramp, pts, base, hi, lo=0):
    pts = [(x + OX, y + OY) for x, y in pts]
    cells = poly_cells(pts)
    xs = [p[0] for p in pts]
    x0, x1 = min(xs), max(xs)
    for (x, y) in cells:
        u = (x + 0.5 - x0) / max(1, x1 - x0)
        t = base + (1 if u < 0.28 else 0 if u < 0.58 else -1 if u < 0.84 else -2)
        cv.put(x, y, part, ramp, max(lo, min(hi, t)))
    return cells


def shade_bronze(cv, normals, part, lo=0, hi=7, spec_pow=22, spec_gain=0.55):
    """Burnished antique bronze: rich dark-to-warm midtones, a dark reflected band past the lit
    face, and a tight sharp specular (reserved for highlights, never washing out a whole surface)."""
    for (x, y), n in normals.items():
        v = 0.05 + 0.95 * light(n)
        v = (v ** 1.65) * 0.72
        # Dark reflected band just past the lit crest
        if 0.22 < v < 0.36:
            v -= 0.13
        s = spec(n, spec_pow)
        v = min(1.0, v + spec_gain * s)
        # Faint warm reflected bounce on the shadow edge
        if n[0] > 0.76 or n[1] > 0.82:
            v = max(v, 0.20)
        tone = lo + int(round(v * (hi - lo)))
        cv.put(x, y, part, "bronze", max(lo, min(hi, tone)))


def paint_head(cv, hx, hy, bowed=False):
    """Tonsured friar head facing right: shaved crown catching top-left light, dark ring of hair
    and short austere beard, face clearly modelled in light and shadow."""
    cx, cy = int(round(hx + OX)), int(round(hy + OY))
    head = ellipse_cells(cx + 0.2, cy, 4.6, 5.1)
    nm = sphere_normal(head, cx - 0.5, cy - 0.8, 4.6, 5.1, flat=0.10)
    shade(cv, nm, "head", "skin", 6, lo=1, hi=5, gamma=1.6)
    # Tonsure hair ring: wraps back of skull, temples and nape; crown top stays shaved skin.
    for (x, y) in head:
        dx, dy = x - cx, y - cy
        # The tonsure's fringe seen from the side: a band three rows high round the back of the
        # skull at the ear's height, lit along its top, darker toward the back edge.
        in_band = (dx <= -1 and -1 <= dy <= 1) or (dx == 0 and 0 <= dy <= 1)
        if in_band:
            t = 4 if dy == -1 else 3 if dy == 0 else 2
            if dx <= -4:
                t -= 1
            cv.put(x, y, "head", "hair", t)
    fy = 1 if bowed else 0
    # Lit forehead, cheekbone, nose, and shadowed under-brow / jaw
    face_px = [
        # Forehead catching top-left key light
        (1, -3, 5), (2, -3, 4), (3, -3, 3),
        (1, -2, 4), (2, -2, 4), (3, -2, 3), (4, -2, 2),
        # Brow ridge & temple shadow
        (1, -1 + fy, 3), (2, -1 + fy, 2), (4, -1 + fy, 2),
        # Lit cheekbone & bridge of nose
        (1, 0 + fy, 4), (2, 0 + fy, 4), (4, 0 + fy, 3),
        (1, 1 + fy, 3), (2, 1 + fy, 4), (3, 1 + fy, 3), (4, 1 + fy, 4),
        # Nose bump catching light on top, shadowed underside
        (5, 0 + fy, 4), (5, 1 + fy, 3),
        # Lower cheek and shadowed upper lip
        (1, 2 + fy, 2), (2, 2 + fy, 3), (3, 2 + fy, 2), (4, 2 + fy, 1),
    ]
    for (dx, dy, t) in face_px:
        cv.put(cx + dx, cy + dy, "head", "skin", t)
    # Eye: 1x2 dark in a shadowed socket (standing: solemn gaze; bowed: lowered in prayer)
    if bowed:
        cv.put(cx + 3, cy + 0, "head", "hair", 0)
        cv.put(cx + 3, cy + 1, "head", "hair", 0)
        cv.put(cx + 2, cy - 1, "head", "skin", 2)
        cv.put(cx + 3, cy - 1, "head", "skin", 1)
    else:
        cv.put(cx + 3, cy - 1, "head", "hair", 0)
        cv.put(cx + 3, cy + 0, "head", "hair", 0)
    # Ear nestled at the edge of the hair ring
    cv.put(cx + 0, cy + 0, "head", "skin", 3)
    cv.put(cx + 0, cy + 1, "head", "skin", 2)
    # Austere short beard along jaw and chin
    for (dx, dy, t) in [
        (-1, 3, 1), (0, 3, 2), (1, 3, 2), (2, 3 + fy, 2), (3, 3 + fy, 1), (4, 3 + fy, 1),
        (0, 4, 1), (1, 4, 2), (2, 4 + fy, 1), (3, 4 + fy, 0),
    ]:
        if cy + dy <= cy + 5:
            cv.put(cx + dx, cy + dy, "head", "hair", t)
    # Short neck tucked into the bronze collar
    for dy in range(4, 7):
        for dx in range(-2, 2):
            if cv.get(cx + dx, cy + dy) is None:
                cv.put(cx + dx, cy + dy, "head", "skin", 3 if dx < 0 else 2)


def paint_chain_seg(cv, cx, y0, y1, part):
    """Interlocking iron chain links from y0 to y1 (exclusive) in unshifted coords: 2-px tall
    clustered links alternating wide front-facing (3 px) and narrow edge-on (2 px) with clean
    clusters that rotate without speckle."""
    x = cx + OX
    for i, y in enumerate(range(y0, y1)):
        yy = y + OY
        wide = (i % 4) < 2
        if wide:
            cv.put(x - 1, yy, part, "iron", 4)
            cv.put(x, yy, part, "iron", 1)
            cv.put(x + 1, yy, part, "iron", 1)
        else:
            cv.put(x, yy, part, "iron", 4)
            cv.put(x + 1, yy, part, "iron", 2)


def paint_bell(cv, bx, by, part="bell"):
    """Great bronze bell with crown loop at (bx, by) in unshifted coords. Wide 8-step bronze ramp
    with sharp specular streak + dark reflected band; hollow mouth flanking the iron clapper so
    the angle sheet keeps cleanEdge on colours with all colours clustered."""
    cx, top = bx + OX, by + OY
    # Heavy bronze crown cannon/yoke loop (3x3 solid cluster)
    for dy in range(0, 3):
        for dx in range(-1, 2):
            t = 5 if (dx <= 0 and dy == 0) else 4 if dx <= 0 else 2
            cv.put(cx + dx, top + dy, part, "bronze", t)
    # Bell body: smoothly flaring silhouette from shoulder (top+3) to sound-bow lip (top+16).
    bell_pts = [
        (cx - 3.3, top + 3), (cx + 3.3, top + 3),
        (cx + 4.4, top + 5.5), (cx + 5.2, top + 9.0),
        (cx + 6.2, top + 12.5), (cx + 7.2, top + 15.8), (cx + 7.2, top + 16.6),
        (cx - 7.2, top + 16.6), (cx - 7.2, top + 15.8),
        (cx - 6.2, top + 12.5), (cx - 5.2, top + 9.0), (cx - 4.4, top + 5.5),
    ]
    cells = poly_cells(bell_pts)
    nm = {}
    for (x, y) in cells:
        depth = (y - (top + 3)) / 13.5
        half_w = 3.3 + 3.9 * (depth ** 1.25)
        s = max(-0.96, min(0.96, (x + 0.5 - cx) / max(1.0, half_w)))
        ny = -0.32 if depth < 0.22 else -0.05 if depth < 0.68 else -0.38
        nz = math.sqrt(max(0.05, 1.0 - s * s))
        nm[(x, y)] = norm((s, ny, nz))
    shade_bronze(cv, nm, part, lo=0, hi=6, spec_pow=24, spec_gain=0.45)
    bs = set(cells)
    # Moulded upper shoulder inscription band & lower sound-bow bead
    for band_y in (top + 5, top + 13):
        for x in range(cx - 7, cx + 8):
            if (x, band_y) in bs:
                u = (x - cx) / 7.0
                t = 6 if -0.5 <= u <= -0.1 else 4 if u < 0.15 else 2 if u < 0.55 else 1
                cv.put(x, band_y, part, "bronze", t)
            if (x, band_y + 1) in bs and band_y == top + 5:
                u = (x - cx) / 7.0
                cv.put(x, band_y + 1, part, "bronze", 1 if u > -0.15 else 2)
    # Crisp, tight specular highlight streak down the lit flank (2 px wide cluster of tone 7 so
    # angle-sheet rotation preserves the specular tone at all 32 angles without blowing out the bell)
    for y in range(top + 4, top + 15):
        depth = (y - (top + 3)) / 13.5
        sx = int(round(cx - 1.6 - 1.4 * (depth ** 1.25)))
        if (sx, y) in bs:
            cv.put(sx, y, part, "bronze", 7 if y in range(top + 5, top + 14) else 6)
        if (sx + 1, y) in bs:
            cv.put(sx + 1, y, part, "bronze", 6 if y in range(top + 6, top + 13) else 5)
    # Dark reflected vertical band just right of centre (classic polished metal read)
    for y in range(top + 6, top + 15):
        depth = (y - (top + 3)) / 13.5
        dx_r = int(round(cx + 1.0 + 0.9 * (depth ** 1.2)))
        if (dx_r, y) in bs:
            cv.put(dx_r, y, part, "bronze", 0)
        if (dx_r + 1, y) in bs:
            cv.put(dx_r + 1, y, part, "bronze", 1)
    # Hollow mouth underside flanking the iron clapper (breaks slice into 3 runs -> cleanEdge sheet)
    mouth_y = top + 16
    for x in range(cx - 6, cx + 7):
        if abs(x - cx) >= 4:
            cv.put(x, mouth_y, part, "bronze", 3 if x < cx else 1)
        elif abs(x - cx) == 3:
            cv.put(x, mouth_y, part, "bronze", 0)
        elif abs(x - cx) == 2:
            cv.erase(x, mouth_y)
    # Heavy iron clapper ball (3x3 solid cluster)
    for dy in range(0, 3):
        for dx in range(-1, 2):
            t = 4 if (dx <= 0 and dy == 0) else 3 if (dx <= 0 and dy == 1) else 1
            cv.put(cx + dx, mouth_y + dy, part, "iron", t)


def paint_yoke(cv, pts, cx_ref, cy_ref, part="body"):
    """Heavy cast-bronze shoulder yoke with tight specular crest, rich bronze midtones, and
    dark lower lip."""
    yoke = poly_cells([(x + OX, y + OY) for x, y in pts])
    nm = {}
    for (x, y) in yoke:
        s = max(-0.95, min(0.95, (x + 0.5 - cx_ref - OX) / 9.5))
        top = max(0.0, (cy_ref - (y + 0.5 - OY)) / 6.0)
        nm[(x, y)] = norm((s, -0.18 - 0.40 * top, math.sqrt(max(0.06, 1.0 - s * s))))
    shade_bronze(cv, nm, part, lo=1, hi=6, spec_pow=20, spec_gain=0.45)
    ys = set(yoke)
    # Tight curved specular highlight cluster on the top-left shoulder arch
    for (x, y) in yoke:
        xx, yy = x - OX, y - OY
        dx_s = (xx - (cx_ref - 4.2)) / 4.8
        dy_s = (yy - (cy_ref - 3.8)) / 1.8
        # The specular is a thin crescent on the arch's top edge (with one lit row under it), not
        # a filled blob: polished metal shows a sharp line of light.
        if dx_s * dx_s + dy_s * dy_s <= 1.6:
            if (x, y - 1) not in ys:
                cv.put(x, y, part, "bronze", 7)
            elif (x, y - 2) not in ys:
                cv.put(x, y, part, "bronze", 5)
        if (x, y + 1) not in ys:
            cv.put(x, y, part, "bronze", 1)
        elif (x, y + 2) not in ys and (x - OX) > cx_ref - 4:
            cv.put(x, y, part, "bronze", 2)
    return yoke


def build_standing():
    c = Canvas(W, H)

    # ---- far arm (behind the body, tucked cleanly behind the robe) ----
    cloth_base(c, "farm", "robe", [(15, 21), (20, 20), (19, 34), (15, 34)], 1, 3)
    for (x, y) in ellipse_cells(17.5 + OX, 35.0 + OY, 1.8, 1.6):
        c.put(x, y, "farm", "skin", 2 if x < 18 + OX else 1)

    # ---- heavy monastic robe: flaring to the ankles, folds as shaped clusters ----
    robe = cloth_base(c, "body", "robe", [(15, 17), (28, 17), (30, 33), (33, 64), (9, 64), (12, 33)], 3, 6)
    rs = set(robe)
    FOLDS = [
        (13.0, -0.10, 35, 5, 1),
        (17.5, -0.04, 34, 5, 1),
        (23.5, 0.04, 35, 4, 1),
        (28.0, 0.11, 37, 3, 0),
    ]
    for (x0, lean, y0, ridge, trough) in FOLDS:
        for y in range(y0, 64):
            d = (y - y0) / max(1, 63 - y0)
            xc = int(round(x0 + lean * (y - y0))) + OX
            yy = y + OY
            w = 1 if d < 0.35 else 2
            if (xc, yy) in rs:
                c.put(xc, yy, "body", "robe", ridge if d > 0.12 else ridge - 1)
            for k in range(1, w + 1):
                if (xc + k, yy) in rs:
                    c.put(xc + k, yy, "body", "robe", trough if k == 1 else trough + 1)
        xe = int(round(x0 + lean * (63 - y0))) + OX
        for k in (1, 2):
            c.put(xe + k, 64 + OY, "body", "robe", trough)
    for (x, y) in robe:
        if (x - 1, y) not in rs:
            c.put(x, y, "body", "robe", 2)

    # ---- woven parchment scapular (narrower so deep robe folds flank both sides) ----
    scap = cloth_base(c, "body", "scap", [(18.5, 18), (25.5, 18), (26.5, 34), (27.5, 56), (17.5, 56), (18, 34)], 3, 5, lo=1)
    ss = set(scap)
    # Sculpted vertical fold down the scapular (lit left ridge, shadowed right trough)
    for y in range(34, 56):
        if (21 + OX, y + OY) in ss:
            c.put(21 + OX, y + OY, "body", "scap", 5 if y < 48 else 4)
        if (22 + OX, y + OY) in ss:
            c.put(22 + OX, y + OY, "body", "scap", 4)
        if (23 + OX, y + OY) in ss:
            c.put(23 + OX, y + OY, "body", "scap", 2)
        if (24 + OX, y + OY) in ss:
            c.put(24 + OX, y + OY, "body", "scap", 1)
    for x in range(18, 28):
        if (x + OX, 55 + OY) in ss:
            c.put(x + OX, 55 + OY, "body", "bronze", 5 if x < 22 else 3)
        if (x + OX, 54 + OY) in ss:
            c.put(x + OX, 54 + OY, "body", "bronze", 2)
    # Woven bronze bell emblem on the chest below the yoke
    for (dx, dy, t) in [
        (0, 0, 3), (-1, 1, 5), (0, 1, 4), (1, 1, 3),
        (-1, 2, 5), (0, 2, 4), (1, 2, 3),
        (-2, 3, 4), (-1, 3, 4), (0, 3, 4), (1, 3, 3), (2, 3, 2),
        (0, 4, 1),
    ]:
        c.put(22 + dx + OX, 26 + dy + OY, "body", "bronze", t)

    # ---- dark leather sandals peeking beneath the hem ----
    for x in range(12, 18):
        c.put(x + OX, 65 + OY, "body", "hair", 2 if x < 15 else 1)
    for x in range(25, 32):
        c.put(x + OX, 65 + OY, "body", "hair", 3 if x < 29 else 1)
    for x in range(26, 30):
        c.put(x + OX, 64 + OY, "body", "skin", 3 if x < 28 else 2)

    # ---- knotted rope girdle + hanging cord ----
    for x in range(12, 31):
        y = 32 + (1 if x > 23 else 0)
        c.put(x + OX, y + OY, "body", "rope", 4 if x < 18 else 3 if x < 24 else 1)
        c.put(x + OX, y + 1 + OY, "body", "rope", 2 if x < 21 else 0)
    for (x, y, t) in [(24, 32, 4), (25, 32, 3), (24, 33, 3), (25, 33, 2)]:
        c.put(x + OX, y + OY, "body", "rope", t)
    for y in range(34, 46):
        c.put(24 + OX, y + OY, "cord", "rope", 3 if y % 3 else 2)
        c.put(25 + OX, y + OY, "cord", "rope", 1)

    # ---- burnished bronze shoulder yoke ----
    paint_yoke(c, [
        (12.5, 16.5), (17.5, 13.5), (26.5, 13.5), (31, 17), (32, 22),
        (28, 24.5), (22, 23.5), (16, 24.5), (12, 22),
    ], 22.0, 19.5, part="body")
    # Riveted iron chain-ring on the left shoulder plate
    c.put(16 + OX, 19 + OY, "body", "bronze", 7)
    c.put(16 + OX, 20 + OY, "body", "bronze", 1)

    # ---- head (tonsured friar, face in light and shadow) ----
    paint_head(c, 22.0, 9.0, bowed=False)

    # ---- near arm: wide monastic sleeve reaching forward to hold the chain clear of the robe ----
    ua = capsule_cells((27.5 + OX, 19.5 + OY), (31.5 + OX, 27.5 + OY), 3.0)
    shade(c, cyl_normal(ua, (27.5 + OX, 19.5 + OY), (31.5 + OX, 27.5 + OY), 3.0), "arm", "robe", 7, lo=1, hi=5)
    fo = capsule_cells((31.5 + OX, 28.0 + OY), (38.5 + OX, 31.0 + OY), 2.4)
    shade(c, cyl_normal(fo, (31.5 + OX, 28.0 + OY), (38.5 + OX, 31.0 + OY), 2.4), "fore", "robe", 7, lo=1, hi=5)
    for (x, y) in fo:
        if x >= 37 + OX:
            c.put(x, y, "fore", "bronze", 5 if y < 31 + OY else 2)
    # Strong fist gripping the top chain link
    for (x, y) in ellipse_cells(41.0 + OX, 31.5 + OY, 2.3, 2.1):
        c.put(x, y, "fore", "skin", 4 if (x < 41 + OX and y < 31 + OY) else 3 if x < 42 + OX else 1)

    # ---- interlocking iron chain (2 bone segments hanging clear of the robe) ----
    paint_chain_seg(c, 43, 33, 41, "chain1")
    paint_chain_seg(c, 43, 41, 48, "chain2")

    # ---- great bronze bell hanging clear of the robe ----
    paint_bell(c, 43, 47, part="bell")

    clean_lone(c)
    return c


def build_kneel():
    """Kneeling vigil view (`view kneel`) for `clip idle`: the friar kneels unmistakably on one
    knee — trailing leg and upright sandal resting along the stone floor behind him, front knee
    planted forward, torso bowed reverently over hands gripping the heavy chain and bell."""
    c = Canvas(W, H)

    # ---- trailing lower leg & heavy robe pooling flat along the floor behind him ----
    # Trailing calf resting horizontally along y=58..65 from x=7..22, then rising to the hips.
    trail = cloth_base(c, "body", "robe", [
        (13, 46), (25, 45), (32, 54), (33, 64), (7, 64), (7, 58), (11, 52),
    ], 3, 6)
    ts = set(trail)
    # Upright rear sandal heel & sole at the far left (classic kneeling silhouette cue!)
    for y in range(58, 65):
        c.put(6 + OX, y + OY, "body", "hair", 2 if y < 61 else 1)
        c.put(7 + OX, y + OY, "body", "hair", 1 if y < 63 else 0)
    # Shaped diagonal drapery folds sweeping down from the hip over the trailing calf
    for (y0, x0, x1, slope, ridge, trough) in [
        (51, 12, 26, 0.25, 5, 1),
        (56, 9, 28, 0.18, 5, 1),
        (61, 8, 32, 0.05, 4, 0),
    ]:
        for x in range(x0, x1):
            yy = int(round(y0 + slope * (x - x0)))
            if (x + OX, yy + OY) in ts:
                c.put(x + OX, yy + OY, "body", "robe", ridge)
            if (x + OX, yy + 1 + OY) in ts:
                c.put(x + OX, yy + 1 + OY, "body", "robe", trough)

    # ---- front bent thigh & planted knee resting on the floor (x=25..34, y=47..65) ----
    knee = cloth_base(c, "body", "robe", [
        (19, 44), (31, 47), (34, 57), (34, 64), (24, 64), (21, 53),
    ], 4, 6)
    ks = set(knee)
    # Lit top of thigh + deep shadow crease under the bent knee
    for (x, y) in knee:
        xx, yy = x - OX, y - OY
        if yy <= 50 and xx >= 22:
            c.put(x, y, "body", "robe", 5 if xx < 29 else 4)
        if yy >= 62:
            c.put(x, y, "body", "robe", 1 if xx < 30 else 0)
        if (x - 1, y) not in ks and yy > 49:
            c.put(x, y, "body", "robe", 1)
    # Front sandal tucked under the planted knee
    for x in range(25, 33):
        c.put(x + OX, 65 + OY, "body", "hair", 3 if x < 29 else 1)

    # ---- upper torso leaning slightly forward in solemn vigil ----
    cloth_base(c, "body", "robe", [(15, 28), (28, 29), (30, 46), (14, 46)], 3, 6)
    # Scapular draped down chest and over the front knee
    scap = cloth_base(c, "body", "scap", [
        (19, 30), (26, 30), (28, 45), (31, 59), (23, 59), (20, 45),
    ], 3, 5, lo=1)
    ss = set(scap)
    for y in range(44, 59):
        xc = int(round(25 + (y - 44) * 0.14))
        if (xc + OX, y + OY) in ss:
            c.put(xc + OX, y + OY, "body", "scap", 5)
        if (xc + 2 + OX, y + OY) in ss:
            c.put(xc + 2 + OX, y + OY, "body", "scap", 2)
    for x in range(23, 32):
        if (x + OX, 58 + OY) in ss:
            c.put(x + OX, 58 + OY, "body", "bronze", 5 if x < 27 else 3)
    # Rope girdle at the kneeling waist
    for x in range(14, 29):
        c.put(x + OX, 44 + OY, "body", "rope", 4 if x < 21 else 2)
        c.put(x + OX, 45 + OY, "body", "rope", 1)
    for y in range(46, 56):
        c.put(23 + OX, y + OY, "cord", "rope", 3 if y % 3 else 2)
        c.put(24 + OX, y + OY, "cord", "rope", 1)

    # ---- burnished bronze shoulder yoke (hunched slightly forward) ----
    paint_yoke(c, [
        (14, 29), (19, 26), (27, 26.5), (31, 30), (31.5, 35),
        (27, 37), (21, 36.5), (15, 36.5), (13, 33.5),
    ], 22.5, 32.0, part="body")

    # ---- head bowed forward in vigil ----
    paint_head(c, 25.0, 21.5, bowed=True)

    # ---- arms reaching forward-down to clasp the heavy chain clear of the knee ----
    ua = capsule_cells((27.5 + OX, 32.0 + OY), (32.5 + OX, 39.5 + OY), 2.8)
    shade(c, cyl_normal(ua, (27.5 + OX, 32.0 + OY), (32.5 + OX, 39.5 + OY), 2.8), "arm", "robe", 7, lo=1, hi=5)
    fo = capsule_cells((32.5 + OX, 40.0 + OY), (41.0 + OX, 41.0 + OY), 2.3)
    shade(c, cyl_normal(fo, (32.5 + OX, 40.0 + OY), (41.0 + OX, 41.0 + OY), 2.3), "fore", "robe", 7, lo=1, hi=5)
    for (x, y) in fo:
        if x >= 39 + OX:
            c.put(x, y, "fore", "bronze", 5 if y < 41 + OY else 2)
    for (x, y) in ellipse_cells(43.0 + OX, 41.5 + OY, 2.3, 2.0):
        c.put(x, y, "fore", "skin", 4 if (x < 42 + OX and y < 41 + OY) else 3 if x < 44 + OX else 1)

    # ---- short iron chain hanging down to the great bronze bell (clear of the knee) ----
    paint_chain_seg(c, 45, 43, 48, "chain1")
    paint_bell(c, 45, 47, part="bell")

    clean_lone(c)
    return c


standing = build_standing()
kneel = build_kneel()

ORDER = ["farm", "body", "cord", "head", "arm", "fore", "chain1", "chain2", "bell"]
HEAD = """# The Bell-Warden Friar: an original 64-px baroque character for Doug's artist examples
# (milestone 11's acceptance). A heavy oxblood-plum habit with shaped fold clusters, a woven
# parchment scapular, a burnished bronze shoulder yoke, a tonsured head with a face in light and
# shadow, and a great bronze bell hung on an iron chain. Every pixel's tone is placed by hand from
# simple lit forms; the style adds rim light, selective outline and selective anti-aliasing.
sprite friar %dx%d
ink #120d16
pass rim side=right steps=2
pass outline mode=selective soften=0.0 tones=1
""" % (W, H)

all_keys = sorted(
    set(standing.cell.values()) | set(kneel.cell.values()),
    key=lambda k: (ORDER.index(k[0]), k[1], k[2]),
)
chars_iter = iter(c for c in CHARS)
cm = {}
lines = [HEAD.rstrip("\n")]
for name, spec_ in RAMPS:
    lines.append("ramp %s %s" % (name, spec_))
cur = None
for k in all_keys:
    if k[0] != cur:
        cur = k[0]
        lines.append("# %s" % cur)
    ch = next(chars_iter)
    cm[k] = ch
    lines.append("region %s %s tone=%d" % (ch, k[1], k[2]))
parts = {}
for k, ch in cm.items():
    parts.setdefault(k[0], []).append(ch)
lines.append("# One group per part (the rig's bones and the clips' moves select them).")
for p in ORDER:
    if p in parts:
        lines.append("group %s chars=%s" % (p, "".join(parts[p])))


def emit_grid(cv, block_name):
    lines.append(block_name)
    for y in range(cv.h):
        row = "".join(cm[cv.cell[(x, y)]] if (x, y) in cv.cell else "." for x in range(cv.w))
        lines.append("    " + row)
    lines.append("end")


emit_grid(standing, "rows")
emit_grid(kneel, "view kneel")

path = sys.argv[1] if len(sys.argv) > 1 else "friar.char"
rig_path = os.path.join(HERE, "friar_rig.txt")
clips_path = os.path.join(HERE, "friar_clips.txt")
tail = ""
if os.path.exists(rig_path):
    tail += open(rig_path, encoding="utf-8").read()
if os.path.exists(clips_path):
    tail += open(clips_path, encoding="utf-8").read()


def pchars(p):
    return "".join(ch for k, ch in cm.items() if k[0] == p)


tail = re.sub(r"chars=((?:@\w+)+)", lambda m: "chars=" + "".join(pchars(p) for p in m.group(1).split("@")[1:]), tail)
if tail:
    lines.append(tail.rstrip("\n"))
open(path, "w", encoding="utf-8", newline="\n").write("\n".join(lines) + "\n")
