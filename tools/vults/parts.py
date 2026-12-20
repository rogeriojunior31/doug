#!/usr/bin/env python3
"""Cuts the part library (examples/vults/parts/*.parts) out of the converted warriors.

Each part is a selection of one warrior's drawing (region chars inside a box), taken from the
main drawing and from each of its views, with the region, glint and mark lines that belong to it.
Its chars are renamed into its role's pool (heads A-P, gear Q-X q-t, capes u-z, weapons Y Z and
symbols, bodies a-p), so any head goes with any body without a clash. A part's anchor is a point of
the warrior it came from (the back of the neck for heads, gear and capes; the grip for weapons):
a template places it with that anchor on its body's matching point.

The body (`body-knight`) is the knight with his head, cape and sword taken out; where the sword
covered the torso the hole is filled from the torso beside it, so another weapon (or none) leaves
no gap. Placing the knight's own parts back gives his drawing again, cell for cell.

Run from the repository root: python tools/vults/parts.py
"""

import os
import re

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
SRC = os.path.join(ROOT, "examples", "vults")
OUT = os.path.join(SRC, "parts")

POOLS = {
    "body": "abcdefghijklmnop",
    "head": "ABCDEFGHIJKLMNOP",
    "gear": "QRSTUVWXqrst",
    "cape": "uvwxyz",
    "weapon": "YZ%&*+!?@~^<>",
}

# What each part is cut from. rows/cols are inclusive boxes; skip lists rows left out.
PARTS = [
    # Heads: species, with the eye chars a blink paints (`eyes`) and the lid it paints them with.
    dict(lib="heads", name="head-black-helm", role="head", src="knight", chars="hvyk", rows=(0, 10),
         anchor=(9, 11), eyes="y", lid="k", note="Black vulture in a closed helm (the knight)"),
    dict(lib="heads", name="head-turkey", role="head", src="hunter", chars="RrstwkBpq", rows=(10, 14),
         anchor=(8, 16), eyes="w", lid="r", note="Turkey vulture: bare red head, pale bill (the hunter)"),
    dict(lib="heads", name="head-king", role="head", src="cleric", chars="KJHewkqcPpRrty", rows=(2, 9), cols=(0, 21),
         anchor=(10, 12), eyes="w", lid="J", note="King vulture: dark crown, orange wattles (the cleric)"),
    dict(lib="heads", name="head-condor", role="head", src="sentinel", chars="kKhHjeDBbw", rows=(0, 8),
         anchor=(11, 10), eyes="ew", lid="h", note="Andean condor: dark head, red comb (the sentinel)"),
    dict(lib="heads", name="head-hooded", role="head", src="necromancer", chars="YKcxXCdiFfoekbBO", rows=(0, 10), cols=(4, 23),
         anchor=(9, 11), eyes="e", lid="f", note="Hooded vulture under a cowl (the necromancer)"),
    # Gear over or round the head.
    dict(lib="gear", name="hood-hunter", role="gear", src="hunter", chars="bcdefJyYnva", rows=(0, 9),
         anchor=(8, 15), note="A ranger's hood with a brim, eyes glowing in its shadow"),
    dict(lib="gear", name="halo-king", role="gear", src="cleric", chars="oO", rows=(0, 12),
         anchor=(10, 10), note="A sun halo round the head"),
    dict(lib="gear", name="ruff-condor", role="gear", src="sentinel", chars="Wwg", rows=(9, 11), cols=(8, 21),
         anchor=(11, 9), note="A condor's white neck ruff"),
    # Capes, hanging from the back of the neck.
    dict(lib="capes", name="cape-knight", role="cape", src="knight", chars="cw",
         anchor=(9, 11), note="A long cloak, lined in red (the knight)"),
    dict(lib="capes", name="cape-hunter", role="cape", src="hunter", chars="abcd", rows=(10, 35), cols=(0, 6),
         anchor=(8, 15), note="A ranger's cloak falling from the hood (the hunter)"),
    dict(lib="capes", name="cape-king", role="cape", src="cleric", chars="dbf", rows=(12, 35), cols=(0, 5),
         anchor=(10, 10), note="A robe's back panel (the cleric)"),
    # Weapons with the hand that holds them; anchor and grip at the app's pivot. raise and strike
    # are the turns (degrees, clockwise) the template's attack uses for this weapon; rest is the drawn
    # pose again (0, or 360 when the swing carries on round to it); lift holds it up high (a cheer).
    dict(lib="weapons", name="greatsword", role="weapon", src="knight", chars="sgq", rows=(16, 35), cols=(13, 16), skip=[20],
         anchor=(15, 19), grip=(15, 19), raise_=150, strike=300, rest=360, lift=180, note="A greatsword held point down"),
    dict(lib="weapons", name="glaive", role="weapon", src="hunter", chars="xXSZWijCDF", cols=(20, 29),
         anchor=(23, 20), grip=(23.5, 20), raise_=-35, strike=60, rest=0, lift=-10, note="A glaive held upright, in a gloved hand"),
    dict(lib="weapons", name="staff", role="weapon", src="cleric", chars="xXjvYCDF", cols=(20, 29),
         anchor=(23, 19), grip=(23.5, 19), raise_=-35, strike=60, rest=0, lift=-10, note="A sun staff with a mace head"),
    dict(lib="weapons", name="spear", role="weapon", src="sentinel", chars="xXzPpCF", cols=(4, 8),
         anchor=(6, 18), grip=(6.5, 18), raise_=-35, strike=60, rest=0, lift=-10, note="A bone spear"),
]

# The body: the knight without the parts above that come from him.
BODY = dict(lib="bodies", name="body-knight", role="body", src="knight", neck=(9, 11), hand=(15, 19), side=(22, 19), chest=(11, 24), waist=20,
            note="An armoured torso and legs (the knight's), the head, cape and weapon taken out")


def expand(row, w):
    out = []
    for tok in row.split(" "):
        if not tok:
            continue
        ch, d = tok[-1], tok[:-1]
        out += [ch] * (int(d) if d else 1)
    return (out + ["."] * w)[:w]


def read_char(name):
    """The warrior's size, drawings (main and views), regions, glints and marks."""
    text = open(os.path.join(SRC, name + ".char"), encoding="utf-8").read().split("\n")
    w = h = 0
    drawings, regions, glints, marks = {}, {}, [], []
    cur, buf = None, []
    for line in text:
        t = line.strip()
        if cur is not None:
            if t == "end":
                drawings[cur] = [expand(r, w) for r in buf] + [["."] * w for _ in range(h - len(buf))]
                cur = None
            elif not (t.startswith("# ") or t == "#"):
                buf += re.findall(r'"([^"]*)"', t) if '"' in t else ([t] if t else [])
            continue
        t = re.sub(r"\s+#(\s.*)?$", "", t)
        wd = t.split()
        if not wd:
            continue
        if wd[0] == "sprite":
            w, h = map(int, wd[2].split("x"))
        elif wd[0] == "rows":
            cur, buf = "main", []
        elif wd[0] == "view":
            cur, buf = wd[1], []
        elif wd[0] == "region":
            ch = wd[1].strip('"')
            regions[ch] = " ".join(wd[2:])
        elif wd[0] == "glint":
            x, y = map(int, wd[1].split(","))
            glints.append((x, y, wd[2] if len(wd) > 2 else None))
        elif wd[0] == "mark":
            (x0, y0), (x1, y1) = (map(int, wd[1].split(",")), map(int, wd[2].split(",")))
            marks.append((x0, y0, x1, y1, wd[3]))
        elif wd[0] == "clip":
            break
    return dict(w=w, h=h, drawings=drawings, regions=regions, glints=glints, marks=marks)


def selected(spec, x, y, ch):
    r0, r1 = spec.get("rows", (0, 999))
    c0, c1 = spec.get("cols", (0, 999))
    return ch in spec["chars"] and r0 <= y <= r1 and c0 <= x <= c1 and y not in spec.get("skip", [])


def cut(spec, src):
    """The part's cells in each drawing of its warrior: {drawing: {(x, y): ch}}."""
    out = {}
    for name, g in src["drawings"].items():
        out[name] = {(x, y): ch for y, row in enumerate(g) for x, ch in enumerate(row) if selected(spec, x, y, ch)}
    return out


def encode(cells):
    """Run-length rows for a cell map, in the part's own frame (from its box's top-left)."""
    if not cells:
        return []
    ys = [y for _, y in cells]
    xs = [x for x, _ in cells]
    rows = []
    for y in range(min(ys), max(ys) + 1):
        line = "".join(cells.get((x, y), ".") for x in range(0, max(xs) + 1))
        rows.append(line)
    return rows


def rle(line):
    line = line.rstrip(".")
    toks, i = [], 0
    while i < len(line):
        j = i
        while j < len(line) and line[j] == line[i]:
            j += 1
        toks.append(line[i] if j - i == 1 else "%d%s" % (j - i, line[i]))
        i = j
    return " ".join(toks)


def q(ch):
    return '"%s"' % ch if ch in '#"' else ch


def num(v):
    return str(int(v)) if float(v).is_integer() else str(v)


def write_part(spec, cells, src, rename):
    """A part block. Coordinates are moved so the part's box starts at (0, 0)."""
    allc = [c for d in cells.values() for c in d]
    x0 = min(x for x, _ in allc)
    y0 = min(y for _, y in allc)
    mv = lambda d: {(x - x0, y - y0): rename[ch] for (x, y), ch in d.items()}
    ax, ay = spec["anchor"]
    lines = ["# " + spec["note"], "part %s anchor=%d,%d" % (spec["name"], ax - x0, ay - y0)]
    for ch in rename:
        if ch in src["regions"]:
            lines.append("region %s %s" % (q(rename[ch]), src["regions"][ch]))
    main = cells.get("main", {})
    for gx, gy, on in src["glints"]:
        if (gx, gy) in main:
            lines.append("glint %d,%d%s" % (gx - x0, gy - y0, (" on=" + "".join(rename.get(c, c) for c in on)) if on else ""))
    for mx0, my0, mx1, my1, ch in src["marks"]:
        if ch in rename:
            lines.append("mark %d,%d %d,%d %s" % (mx0 - x0, my0 - y0, mx1 - x0, my1 - y0, q(rename[ch])))
    if "grip" in spec:
        gx, gy = spec["grip"]
        lines.append("point grip %s,%s" % (num(gx - x0), num(gy - y0)))
        lines.append("value raise %d" % spec["raise_"])
        lines.append("value strike %d" % spec["strike"])
        lines.append("value rest %d" % spec["rest"])
        lines.append("value lift %d" % spec["lift"])
        # The far end from the grip, where a spell or a glint goes.
        tx, ty = max(main, key=lambda p: ((p[0] + 0.5 - gx) ** 2 + (p[1] + 0.5 - gy) ** 2, -p[1]))
        lines.append("point tip %d,%d" % (tx - x0, ty - y0))
    for key in ("neck", "hand", "side"):
        if key in spec:
            px, py = spec[key]
            lines.append("point %s %d,%d" % (key, px - x0, py - y0))
    if "chest" in spec:
        # Values are text and do not move with the part: these rows are the warrior's own, where a
        # template places the body (at its top-left, 0,0).
        lines.append("value chest %d-%d" % spec["chest"])
        lines.append("value waist %d" % spec["waist"])
    if "eyes" in spec:
        lines.append("chars eyes %s" % "".join(rename[c] for c in spec["eyes"]))
        lines.append("chars lid %s" % rename[spec["lid"]])
    for name in ["main"] + [v for v in cells if v != "main"]:
        # A view drawn as the main drawing needs no block: a part without a view uses its rows.
        if name != "main" and cells[name] and mv(cells[name]) == mv(main):
            continue
        lines.append("rows" if name == "main" else "view %s" % name)
        for r in encode(mv(cells[name])):
            lines.append('"%s"' % rle(r))
        lines.append("end")
    lines.append("end")
    return lines


def src_name(spec):
    return spec["src"]


def renaming(spec, cells, src):
    order = []
    for name in ["main"] + sorted(k for k in cells if k != "main"):
        for (x, y) in sorted(cells[name], key=lambda p: (p[1], p[0])):
            ch = cells[name][(x, y)]
            if ch not in order:
                order.append(ch)
    for *_, ch in src["marks"]:
        if ch in spec["chars"] and ch not in order:
            order.append(ch)
    pool = POOLS[spec["role"]]
    if len(order) > len(pool):
        raise SystemExit("%s: %d chars, the %s pool has %d" % (spec["name"], len(order), spec["role"], len(pool)))
    return {ch: pool[i] for i, ch in enumerate(order)}


def body(src, taken, weapon):
    """The knight's drawings without his parts; the weapon's hole in the torso filled from beside it."""
    out = {}
    for name, g in src["drawings"].items():
        cells = {}
        removed = set(taken.get(name, {}))
        for y, row in enumerate(g):
            for x, ch in enumerate(row):
                if ch != "." and (x, y) not in removed:
                    cells[(x, y)] = ch
        for (x, y) in weapon.get(name, {}):
            left = next((cells[(x - d, y)] for d in range(1, 4) if (x - d, y) in cells), None)
            right = next((cells[(x + d, y)] for d in range(1, 4) if (x + d, y) in cells), None)
            if left and right:
                cells[(x, y)] = left
        out[name] = cells
    return out


def main():
    libs = {}
    srcs = {}
    knight_taken = {}
    knight_weapon = {}
    for spec in PARTS:
        src = srcs.setdefault(spec["src"], read_char(spec["src"]))
        cells = cut(spec, src)
        if spec["src"] == BODY["src"]:
            for k, v in cells.items():
                knight_taken.setdefault(k, {}).update(v)
            if spec["role"] == "weapon":
                knight_weapon = cells
        rename = renaming(spec, cells, src)
        libs.setdefault(spec["lib"], []).append(write_part(spec, cells, src, rename))
    src = srcs[BODY["src"]]
    cells = body(src, knight_taken, knight_weapon)
    spec = dict(BODY, chars="".join(sorted({c for d in cells.values() for c in d.values()})), anchor=(0, 0))
    rename = renaming(spec, cells, src)
    # The body keeps the warrior's frame: anchor at his top-left corner.
    lines = write_part(spec, cells, src, rename)
    allc = [c for d in cells.values() for c in d]
    x0, y0 = min(x for x, _ in allc), min(y for _, y in allc)
    lines[1] = "part %s anchor=%d,%d" % (spec["name"], -x0, -y0)
    libs.setdefault("bodies", []).append(lines)
    os.makedirs(OUT, exist_ok=True)
    heads = {
        "heads": "Heads, one per species. `chars eyes` are the eye chars a blink paints, `chars lid` what it paints them with.",
        "gear": "Gear on or round the head: hoods, halos, ruffs.",
        "capes": "Capes and cloaks, hung from the back of the neck.",
        "weapons": "Weapons with the hand holding them. `point grip` is where the hand closes; `value raise`, `value strike` and `value rest` are the turns an attack goes through (rest: the drawn pose, 0 or a whole turn, so the swing comes back the way it went on); `value lift` holds it up high; `point tip` is its far end.",
        "bodies": "Bodies: torso and legs. `point neck` is where heads, gear and capes go; `point hand` where a weapon held in front has its grip, `point side` one held at the side.",
    }
    for lib, parts in libs.items():
        with open(os.path.join(OUT, lib + ".parts"), "w", newline="") as f:
            f.write("# %s\n# Cut from the example warriors by tools/vults/parts.py; anchors and points are in each part's own frame.\n\n" % heads[lib])
            f.write("\n\n".join("\n".join(p) for p in parts) + "\n")
    print("wrote", ", ".join("%s (%d)" % (k, len(v)) for k, v in libs.items()))


if __name__ == "__main__":
    main()
