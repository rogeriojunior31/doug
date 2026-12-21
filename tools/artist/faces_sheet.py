# The face template's sheet: calm, stern and pained at two head sizes (paint_face in paint.py).
#   python tools/artist/faces_sheet.py out/faces.char && doug sprite out/faces.char -o docs/media/faces.png --scale 10
import sys
sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
from paint import *
W, H = 60, 30
c = Canvas(W, H)
RAMPS = [("skin", "gen=#c08a6a steps=6 hue=20 spread=0.5"), ("hair", "gen=#3a2c2a steps=5 hue=20 spread=0.35")]
for row, r in enumerate((3.6, 5.2)):
    for col, mood in enumerate(("calm", "stern", "pained")):
        cx, cy = 8 + col * 19, 7 + row * 14
        part = "h%d%d" % (row, col)
        head = ellipse_cells(cx, cy, r, r * 1.08)
        shade(c, sphere_normal(head, cx, cy, r, r * 1.08, flat=0.2), part, "skin", 6, lo=1, hi=5, gamma=1.6)
        for (x, y) in head:
            if y <= cy - r * 0.8 or (x <= cx - r * 0.3 and y <= cy + r * 0.2):
                c.put(x, y, part, "hair", 3 if y <= cy - r * 0.95 else 2)
        paint_face(c, cx, cy, r, part=part, mood=mood)
HEAD = "# Face template sheet.\nsprite moods %dx%d\nink #15141a\npass outline mode=selective soften=0.0 tones=1\n" % (W, H)
write_char(c, sys.argv[1], HEAD, RAMPS, sorted({k[0] for k in c.cell.values()}))
