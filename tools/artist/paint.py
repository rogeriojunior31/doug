# The painter behind examples/artist: builds hand-toned region grids for Doug .char files from shaded primitives.
# Every part gets per-pixel tones from a simple form (cylinder, sphere, plane) lit from the top
# left, quantised to its ramp, then cleaned of lone tones; details are placed by hand after.
import math

L = (-0.55, -0.65, 0.52)
_n = math.sqrt(sum(v * v for v in L))
L = tuple(v / _n for v in L)


class Canvas:
    def __init__(self, w, h):
        self.w, self.h = w, h
        self.cell = {}  # (x,y) -> (part, ramp, tone)

    def put(self, x, y, part, ramp, tone):
        if 0 <= x < self.w and 0 <= y < self.h:
            self.cell[(x, y)] = (part, ramp, tone)

    def get(self, x, y):
        return self.cell.get((x, y))

    def erase(self, x, y):
        self.cell.pop((x, y), None)


def inside_poly(px, py, pts):
    c = False
    n = len(pts)
    for i in range(n):
        x1, y1 = pts[i]
        x2, y2 = pts[(i + 1) % n]
        if (y1 > py) != (y2 > py):
            xi = x1 + (py - y1) * (x2 - x1) / (y2 - y1)
            if px < xi:
                c = not c
    return c


def poly_cells(pts):
    xs = [p[0] for p in pts]
    ys = [p[1] for p in pts]
    out = []
    for y in range(int(math.floor(min(ys))), int(math.ceil(max(ys))) + 1):
        for x in range(int(math.floor(min(xs))), int(math.ceil(max(xs))) + 1):
            if inside_poly(x + 0.5, y + 0.5, pts):
                out.append((x, y))
    return out


def ellipse_cells(cx, cy, rx, ry):
    out = []
    for y in range(int(cy - ry) - 1, int(cy + ry) + 2):
        for x in range(int(cx - rx) - 1, int(cx + rx) + 2):
            dx = (x + 0.5 - cx) / rx
            dy = (y + 0.5 - cy) / ry
            if dx * dx + dy * dy <= 1.0:
                out.append((x, y))
    return out


def capsule_cells(a, b, r):
    (ax, ay), (bx, by) = a, b
    out = []
    for y in range(int(min(ay, by) - r) - 1, int(max(ay, by) + r) + 2):
        for x in range(int(min(ax, bx) - r) - 1, int(max(ax, bx) + r) + 2):
            px, py = x + 0.5, y + 0.5
            dx, dy = bx - ax, by - ay
            ll = dx * dx + dy * dy
            t = 0 if ll == 0 else max(0, min(1, ((px - ax) * dx + (py - ay) * dy) / ll))
            qx, qy = ax + t * dx, ay + t * dy
            if (px - qx) ** 2 + (py - qy) ** 2 <= r * r:
                out.append((x, y))
    return out


def light(n):
    return max(0.0, n[0] * L[0] + n[1] * L[1] + n[2] * L[2])


def spec(n, power=18):
    # Viewer along +z; reflection of light.
    d = n[0] * L[0] + n[1] * L[1] + n[2] * L[2]
    r = (2 * d * n[0] - L[0], 2 * d * n[1] - L[1], 2 * d * n[2] - L[2])
    return max(0.0, r[2]) ** power


def norm(v):
    m = math.sqrt(sum(a * a for a in v)) or 1
    return tuple(a / m for a in v)


def sphere_normal(cells, cx, cy, rx, ry, flat=0.0):
    out = {}
    for (x, y) in cells:
        dx = (x + 0.5 - cx) / rx
        dy = (y + 0.5 - cy) / ry
        z = math.sqrt(max(0.02, 1 - dx * dx - dy * dy))
        out[(x, y)] = norm((dx * (1 - flat), dy * (1 - flat), z))
    return out


def cyl_normal(cells, a, b, r, bulge=0.0):
    (ax, ay), (bx, by) = a, b
    dx, dy = bx - ax, by - ay
    ll = math.hypot(dx, dy) or 1
    ux, uy = dx / ll, dy / ll
    vx, vy = -uy, ux  # across
    out = {}
    for (x, y) in cells:
        px, py = x + 0.5 - ax, y + 0.5 - ay
        s = (px * vx + py * vy) / r
        s = max(-0.98, min(0.98, s))
        z = math.sqrt(1 - s * s)
        t = (px * ux + py * uy) / ll
        along = bulge * (t - 0.5) * 2
        out[(x, y)] = norm((s * vx + along * ux, s * vy + along * uy, z))
    return out


def plane_normal(cells, n):
    n = norm(n)
    return {c: n for c in cells}


def shade(canvas, normals, part, ramp, steps, lo=0, hi=None, metal=False, amb=0.05, gamma=1.5, cuts=None):
    """Quantise lighting into tones lo..hi; metal adds a dark band under the highlight and a hot
    specular."""
    hi = steps - 1 if hi is None else hi
    for (x, y), n in normals.items():
        v = amb + (1 - amb) * light(n)
        v = v ** gamma
        if metal:
            s = spec(n, 14)
            # Polished metal: a dark reflected band just past the lit face, a hot specular, and a
            # faint rim of reflected light on the shadow side.
            if 0.28 < v < 0.45:
                v -= 0.16
            v = min(1.0, v + 0.85 * s)
            if n[0] > 0.75 or n[1] > 0.8:
                v = max(v, 0.22)
        if cuts:
            t = sum(1 for c in cuts if v >= c)
            tone = lo + t
        else:
            tone = lo + int(round(v * (hi - lo)))
        tone = max(lo, min(hi, tone))
        canvas.put(x, y, part, ramp, tone)


# Faces. The features of a head facing right (three-quarter or profile), placed from the head's
# centre and radius so one rule serves heads 7 to 12 px wide: the eye 1x2 a little above the
# middle and toward the front, the brow over it, the nose a bump past the outline, the mouth under
# the eye, the ear behind the middle, the jaw's bottom row a step darker. Call it after the head
# is shaded and its hair placed. `mood`: calm, stern (a heavier, lower brow, a set mouth) or
# pained (the brow raised at its inner end, the mouth open). `look="down"` lowers the eye a pixel.
def paint_face(cv, cx, cy, r, part="head", skin="skin", hair="hair", mood="calm", look="ahead",
               ear=True, ear_dx=None, jaw=True):
    ex = int(round(cx + 0.55 * r))
    ey = int(round(cy - 0.3 * r)) + (1 if look == "down" else 0)
    if jaw:
        bottom = {}
        for (x, y), c in list(cv.cell.items()):
            if c[0] == part and c[1] == skin and x > cx:
                bottom[x] = max(bottom.get(x, y), y)
        for x, y in bottom.items():
            t = cv.get(x, y)[2]
            cv.put(x, y, part, skin, max(0, t - 1))
    # Nose: a bump past the face's front edge, lit on top.
    nx, ny = int(round(cx + r)), int(round(cy - 0.1 * r))
    cv.put(nx, ny, part, skin, 3)
    cv.put(nx, ny + 1, part, skin, 2)
    # Eye, 1x2, in the hair ramp's darkest step.
    cv.put(ex, ey, part, hair, 0)
    cv.put(ex, ey + 1, part, hair, 0)
    if look == "down":
        cv.put(ex, ey - 1, part, skin, 1)  # the lid
    # Brow.
    if mood == "stern":
        cv.put(ex - 1, ey - 1, part, hair, 0)
        cv.put(ex, ey - 1, part, hair, 0)
    elif mood == "pained":
        cv.put(ex - 1, ey - 2, part, hair, 1)
        cv.put(ex, ey - 1, part, hair, 1)
    else:
        cv.put(ex - 1, ey - 1, part, hair, 1)
    # Mouth.
    my = int(round(cy + 0.6 * r))
    if mood == "stern":
        cv.put(ex, my, part, skin, 1)
        cv.put(ex + 1, my, part, skin, 1)
    elif mood == "pained":
        cv.put(ex, my, part, hair, 0)
        cv.put(ex, my + 1, part, skin, 1)
    else:
        cv.put(ex, my, part, skin, 1)
    if ear:
        ax = int(round(cx - 0.45 * r)) if ear_dx is None else cx + ear_dx
        ay = int(round(cy + 0.1 * r))
        cv.put(ax, ay, part, skin, 2)
        cv.put(ax, ay + 1, part, skin, 1)


# Wood grain along a haft: the lit column carries streaks one step darker, two or three pixels
# long at uneven spacing (clusters, so an angle sheet keeps them), the shadow column a rare
# lighter fleck where a streak's far edge catches light.
GRAIN = [(5, 2), (13, 3), (19, 2), (28, 3), (34, 2), (43, 2), (49, 3), (58, 2), (64, 3), (72, 2)]


def wood_haft(canvas, x, y0, y1, part, ramp="wood", lit=3, dark=1, phase=0):
    """A 2-pixel haft from y0 to y1 (exclusive) at columns x (lit) and x + 1 (shadow), grained."""
    for y in range(y0, y1):
        canvas.put(x, y, part, ramp, lit)
        canvas.put(x + 1, y, part, ramp, dark)
    for (at, n) in GRAIN:
        y = y0 + (at + phase) % max(1, y1 - y0)
        for k in range(n):
            if y + k < y1:
                canvas.put(x, y + k, part, ramp, lit - 1)


def clean_lone(canvas, cells=None, passes=2):
    """A tone pixel with no 4-neighbour of its tone (same part and ramp) takes the most common
    neighbouring tone: clusters, not noise."""
    for _ in range(passes):
        changes = {}
        keys = list(canvas.cell.keys()) if cells is None else cells
        for (x, y) in keys:
            c = canvas.get(x, y)
            if not c:
                continue
            same = 0
            counts = {}
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                o = canvas.get(x + dx, y + dy)
                if o and o[0] == c[0] and o[1] == c[1]:
                    if o[2] == c[2]:
                        same += 1
                    else:
                        counts[o[2]] = counts.get(o[2], 0) + 1
            if same == 0 and counts:
                t = max(counts.items(), key=lambda kv: (kv[1], -abs(kv[0] - c[2])))[0]
                changes[(x, y)] = (c[0], c[1], t)
        for k, v in changes.items():
            canvas.cell[k] = v


CHARS = (
    "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789"
    "àáâãäåæçèéêëìíîïðñòóôõöøùúûüýþÿĀāĂăĄąĆćĈĉĊċČčĎďĐđĒēĔĕĖėĘęĚěĜĝĞğĠġĢģĤĥĦħĨĩĪīĬĭĮįİıĲĳĴĵĶķĸĹĺĻļĽľĿŀŁłŃńŅņŇňŉŊŋŌōŎŏŐőŒœŔŕŖŗŘřŚśŜŝŞşŠšŢţŤťŦŧŨũŪūŬŭŮůŰűŲųŴŵŶŷŸŹźŻżŽž"
)


def write_char(canvas, path, header, ramps, part_order, extra_regions="", tail="", flats=None, views=None):
    """Writes the .char: ramps, one region char per (part, ramp, tone), literal rows. `views`:
    other drawings of the character by name (canvases of the same size), as `view NAME` blocks."""
    flats = flats or {}
    views = views or {}
    every = set(canvas.cell.values())
    for v in views.values():
        every |= set(v.cell.values())
    keys = sorted(every, key=lambda k: (part_order.index(k[0]), k[1], k[2]))
    chars = iter(c for c in CHARS)
    cmap = {}
    lines = [header.rstrip("\n")]
    for name, spec_ in ramps:
        lines.append("ramp %s %s" % (name, spec_))
    lines.append(extra_regions.rstrip("\n")) if extra_regions else None
    cur = None
    for k in keys:
        if k[0] != cur:
            cur = k[0]
            lines.append("# %s" % cur)
        ch = next(chars)
        cmap[k] = ch
        if k[1] in flats:
            lines.append("region %s %s" % (ch, flats[k[1]][k[2]]))
        else:
            lines.append("region %s %s tone=%d" % (ch, k[1], k[2]))
    parts = {}
    for k, ch in cmap.items():
        parts.setdefault(k[0], []).append(ch)
    lines.append("# One group per part (the rig's bones and the clips' moves select them).")
    for p in part_order:
        if p in parts:
            lines.append("group %s chars=%s" % (p, "".join(parts[p])))
    lines.append("rows")
    for y in range(canvas.h):
        row = "".join(cmap[canvas.cell[(x, y)]] if (x, y) in canvas.cell else "." for x in range(canvas.w))
        lines.append("    " + row)
    lines.append("end")
    for name, v in views.items():
        lines.append("view %s" % name)
        for y in range(v.h):
            lines.append("    " + "".join(cmap[v.cell[(x, y)]] if (x, y) in v.cell else "." for x in range(v.w)))
        lines.append("end")
    if tail:
        lines.append(tail.rstrip("\n"))
    open(path, "w", encoding="utf-8", newline="\n").write("\n".join(l for l in lines if l is not None) + "\n")
    return cmap
