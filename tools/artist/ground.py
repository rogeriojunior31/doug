"""Writes examples/scene/ground.char: wet grass for a scene seen from above, tiles that join on
every side. Large soft patches of tone (noise that wraps), then tufts and pebbles set by hand-made
stamps, so the ground has clusters and no lone pixels. Run from the repository's root."""
import math, random

N = 64
VIEWS = ["main", "b", "c"]
# Tones: a darkest .. d lightest of the grass; m mud; n mud lit.
TUFTS = [["..c..", "c.c.c", ".ccc."], [".c.", "c.c", "ccc"], ["c..c", ".cc."], ["d.c", "cdc", ".c."]]
STONES = [[".nn.", "nnnm", ".mm."], ["nn", "mm"]]


def noise(rng, cells):
    g = [[rng.random() for _ in range(cells)] for _ in range(cells)]

    def at(x, y):
        u, v = x * cells / N, y * cells / N
        i, j, fu, fv = int(u), int(v), u % 1, v % 1
        fu, fv = fu * fu * (3 - 2 * fu), fv * fv * (3 - 2 * fv)
        p = lambda a, b: g[b % cells][a % cells]
        return (p(i, j) * (1 - fu) + p(i + 1, j) * fu) * (1 - fv) + (p(i, j + 1) * (1 - fu) + p(i + 1, j + 1) * fu) * fv

    return at


def tile(k):
    # Every tile has the same edges, so any two join, and patches of its own inside them.
    edge, own, fine = noise(random.Random(7), 4), noise(random.Random(21 + k), 3), noise(random.Random(9 + k), 10)
    t = [["b"] * N for _ in range(N)]
    for y in range(N):
        for x in range(N):
            e = min(x, y, N - 1 - x, N - 1 - y) / 16
            e = min(1, e) ** 2 * (3 - 2 * min(1, e))
            v = edge(x, y) * (1 - 0.28 * e) * (1 - e) + (0.74 * own(x, y) + 0.26 * fine(x, y)) * e
            t[y][x] = "a" if v < 0.44 else "b"
    rng = random.Random(40 + k)
    taken = []

    def stamp(s, low=False):
        for _ in range(60):
            x, y = rng.randrange(2, N - 8), rng.randrange(2, N - 6)
            if all(abs(x - a) > 7 or abs(y - b) > 5 for a, b in taken):
                taken.append((x, y))
                dark = t[y + 1][x + 1] == "a"
                for j, row in enumerate(s):
                    for i, c in enumerate(row):
                        if c != ".":
                            t[y + j][x + i] = {"c": "b", "d": "c"}.get(c, c) if dark else c
                return

    for _ in range([13, 16, 10][k]):
        stamp(rng.choice(TUFTS))
    for _ in range([2, 1, 4][k]):
        stamp(rng.choice(STONES))
    # Lone pixels join what is round them.
    for _ in range(2):
        for y in range(N):
            for x in range(N):
                near = [t[(y + b) % N][(x + a) % N] for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1))]
                if t[y][x] not in near:
                    t[y][x] = max(near, key=near.count)
    return t


def rows(t):
    return "\n".join("".join(r) for r in t)


out = """# Wet grass, seen from above, for `ground` in a scene: three tiles of 64x64 that join on every side.
# Written by tools/artist/ground.py: change it there.
sprite ground 64x64
ink #12121a
""" + "".join(f"lint allow tile {v} because it covers the ground edge to edge\n" for v in VIEWS) + """region a #35483e
region b #435c44
region c #5b7a50
region d #7c985c
region m #3c4048
region n #686a70
"""
for k, v in enumerate(VIEWS):
    out += ("rows\n" if v == "main" else "view %s\n" % v) + rows(tile(k)) + "\nend\n"
open("examples/scene/ground.char", "w", newline="\n").write(out)
