# Composes the README pictures: tools/doug/readme_media.sh calls it with the rendered clips.
import sys, os
from PIL import Image, ImageSequence
src, dst = sys.argv[1], sys.argv[2]
BG = (27, 26, 34)
def frames(p):
    im = Image.open(p); out = []
    for f in ImageSequence.Iterator(im):
        out.append((f.convert('RGBA'), f.info.get('duration', 100)))
    return out
def bbox_all(fr):
    b = None
    for f, _ in fr:
        bb = f.getbbox()
        if bb: b = bb if b is None else (min(b[0], bb[0]), min(b[1], bb[1]), max(b[2], bb[2]), max(b[3], bb[3]))
    return b
def bg(w, h):
    im = Image.new('RGBA', (w, h), BG + (255,)); px = im.load()
    # A faint floor glow under the figure: a vertical gradient, lighter low.
    for y in range(h):
        t = max(0, (y - h * 0.55) / (h * 0.45))
        c = tuple(int(BG[i] + (t * 10)) for i in range(3)) + (255,)
        for x in range(w): px[x, y] = c
    return im
def gif(name, H=420, pad=24):
    fr = frames(os.path.join(src, name))
    b = bbox_all(fr)
    w, h = b[2] - b[0], b[3] - b[1]
    W = max(w + pad * 2, 400); Hh = max(H, h + pad * 2)
    out = []
    for f, d in fr:
        c = bg(W, Hh); crop = f.crop(b)
        c.alpha_composite(crop, ((W - w) // 2, Hh - pad - h))
        out.append((c.convert('RGB'), d))
    imgs = [o for o, _ in out]
    imgs[0].save(os.path.join(dst, name), save_all=True, append_images=imgs[1:], duration=[d for _, d in out], loop=0, optimize=True, disposal=1)
for n in sorted(os.listdir(src)):
    if n.endswith('.gif'): gif(n)
# The banner: the artist characters in a row, at one scale (the courier is half their height).
stills = [Image.open(os.path.join(src, n + '.png')).convert('RGBA') for n in ['castellan', 'hunter', 'pilgrim', 'friar', 'monk', 'courier', 'rider', 'warden']]
stills = [s.crop(s.getbbox()) for s in stills]
stills = [s.resize((s.width * 2, s.height * 2), Image.NEAREST) for s in stills]
gap = 72; H = max(s.height for s in stills) + 120
W = sum(s.width for s in stills) + gap * (len(stills) + 1)
c = bg(W, H); x = gap
for s in stills:
    c.alpha_composite(s, (x, H - 60 - s.height)); x += s.width + gap
c.convert('RGB').save(os.path.join(dst, 'banner.png'), optimize=True)
# The monk relit (as drawn, day, dusk, night) on the dark ground.
lit = Image.open(os.path.join(src, 'monk_light.png')).convert('RGBA')
c = bg(lit.width + 48, lit.height + 48); c.alpha_composite(lit, (24, 24))
c.convert('RGB').save(os.path.join(dst, 'monk_light.png'), optimize=True)
# Glows and the neon rim: the knight's eye, the warden's lantern, the courier's baton, each as
# drawn, then at day, dusk, night and neon, a row each.
rows = [Image.open(os.path.join(src, 'lit_%s.png' % n)).convert('RGBA') for n in ['knight', 'warden', 'courier']]
c = bg(max(r.width for r in rows) + 48, sum(r.height for r in rows) + 48); y = 24
for r in rows:
    c.alpha_composite(r, (24, y)); y += r.height
c.convert('RGB').save(os.path.join(dst, 'neon.png'), optimize=True)
# The warden's board: the four facings (front, mirrored, back, mirrored) of the four teams.
cells = [[Image.open(os.path.join(src, 'wb_%s_%d.png' % (t, k))).convert('RGBA') for k in range(4)] for t in ['blue', 'red', 'green', 'gold']]
cw, ch = cells[0][0].width, cells[0][0].height
c = bg(cw * 4 + 48, ch * 4 + 48)
for r, row in enumerate(cells):
    for k, im in enumerate(row):
        c.alpha_composite(im, (24 + k * cw, 24 + r * ch))
c.convert('RGB').save(os.path.join(dst, 'warden_board.png'), optimize=True)
