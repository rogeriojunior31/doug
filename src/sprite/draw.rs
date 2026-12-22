// Drawn items: pictures put on a frame's canvas around the posed body (a held weapon, an arm, a
// glove, a smear, a ring of light, dust). Coordinates are the sprite's pixels, as floats; a point
// lands on the pixel its coordinates round to (halves round up). An item may depend on the frame's
// parity (`odd`), so a dotted ring or a puff of dust flickers.
//
// The maths follows the usual JavaScript definitions (Math.round, Math.hypot) so drawings made
// with them elsewhere come out pixel for pixel the same.

use super::rotate::{quarter, Method};
use super::{sheet, Rgb};

/// A colour of one lane of a strip: one colour, or two in a checker by pixel parity.
#[derive(Clone, Debug, PartialEq)]
pub struct Lane {
    pub c: Rgb,
    /// On pixels where x + y is odd the lane takes `c`, on even ones this colour.
    pub even: Option<Rgb>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    /// Single pixels of one colour.
    Dots { c: Rgb, pts: Vec<(f64, f64)> },
    /// A 4-connected line. `offset` moves every pixel across the line (right of a steep line,
    /// below a flat one); `beside` adds a second pixel one further across; `every` keeps one pixel
    /// in so many (a dashed trail).
    Line { a: (f64, f64), b: (f64, f64), c: Rgb, beside: Option<Rgb>, offset: i32, every: usize },
    /// A band `width` pixels across from `a` to `b`, coloured lane by lane across it; the half
    /// nearer `b` takes `lanes2` when given.
    Strip { a: (f64, f64), b: (f64, f64), width: f64, lanes: Vec<Lane>, lanes2: Vec<Lane> },
    /// A picture from the sprite's `pic` lines, its top-left pixel at (x, y).
    Pic { name: String, x: f64, y: f64 },
    /// A piece of the sprite's own drawing (`piece` lines), its pivot at (x, y), turned to point at
    /// `angle` degrees (0 is right, 90 down).
    Piece { name: String, x: f64, y: f64, angle: f64 },
    /// A bone's angle sheet entry nearest `angle` (the bone's angle on screen: 0 as drawn), its
    /// pivot at (x, y): a held item drawn as the bone draws it.
    Held { bone: String, x: f64, y: f64, angle: f64 },
    /// A filled disc in rings of colour: `colours[k]` where the distance from the centre over
    /// `r + pad` has passed `k` of the `stops`.
    Disc { x: f64, y: f64, r: f64, pad: f64, colours: Vec<Rgb>, stops: Vec<f64> },
    /// An arc of radius `r` from `from` to `to` degrees, thickening toward its end up to `width`
    /// pixels inward; the inner pixels in `inner`.
    Arc { x: f64, y: f64, r: f64, from: f64, to: f64, c: Rgb, width: f64, inner: Rgb },
    /// An ellipse outline; `dotted` leaves out every third point, shifting on odd frames.
    Ring { x: f64, y: f64, rx: f64, ry: f64, c: Rgb, dotted: bool },
    /// Eight rays out to radius `r`, their tips in `tip`, the centre in `core`; turned a little on
    /// odd frames.
    Burst { x: f64, y: f64, r: f64, c: Rgb, tip: Rgb, core: Rgb },
    /// A dithered disc of dust: `c` in the outer part, `inner` within 0.6 of the radius.
    Puff { x: f64, y: f64, r: f64, c: Rgb, inner: Rgb },
    /// A column of light from (x0, y0) to (x1, y1): a solid core, a dithered edge.
    Pillar { x0: f64, y0: f64, x1: f64, y1: f64, core: Rgb, edge: Rgb },
}

impl Item {
    /// Moved by whole or part pixels.
    pub fn nudge(&mut self, dx: f64, dy: f64) {
        let to = |p: (&mut f64, &mut f64)| {
            *p.0 += dx;
            *p.1 += dy;
        };
        match self {
            Item::Dots { pts, .. } => pts.iter_mut().for_each(|p| to((&mut p.0, &mut p.1))),
            Item::Line { a, b, .. } | Item::Strip { a, b, .. } => {
                to((&mut a.0, &mut a.1));
                to((&mut b.0, &mut b.1));
            }
            Item::Pillar { x0, y0, x1, y1, .. } => {
                to((x0, y0));
                to((x1, y1));
            }
            Item::Pic { x, y, .. } | Item::Piece { x, y, .. } | Item::Held { x, y, .. } | Item::Disc { x, y, .. } | Item::Arc { x, y, .. } | Item::Ring { x, y, .. } | Item::Burst { x, y, .. } | Item::Puff { x, y, .. } => to((x, y)),
        }
    }

    /// This item eased `e` of the way from `from` (the same kind of item, in the key before) to
    /// itself: its points, radius and angles; None when `from` is another kind, another picture,
    /// piece or bone, or has another number of points.
    pub fn eased(&self, from: &Item, e: f64) -> Option<Item> {
        let l = |a: f64, b: f64| a + (b - a) * e;
        let p = |a: (f64, f64), b: (f64, f64)| (l(a.0, b.0), l(a.1, b.1));
        let mut it = self.clone();
        match (&mut it, from) {
            (Item::Dots { pts, .. }, Item::Dots { pts: f, .. }) if f.len() == pts.len() => {
                for (q, a) in pts.iter_mut().zip(f) {
                    *q = p(*a, *q);
                }
            }
            (Item::Line { a, b, .. }, Item::Line { a: fa, b: fb, .. }) | (Item::Strip { a, b, .. }, Item::Strip { a: fa, b: fb, .. }) => {
                *a = p(*fa, *a);
                *b = p(*fb, *b);
            }
            (Item::Pic { name, x, y }, Item::Pic { name: n, x: fx, y: fy }) if name == n => {
                *x = l(*fx, *x);
                *y = l(*fy, *y);
            }
            (Item::Piece { name, x, y, angle }, Item::Piece { name: n, x: fx, y: fy, angle: fa }) | (Item::Held { bone: name, x, y, angle }, Item::Held { bone: n, x: fx, y: fy, angle: fa }) if name == n => {
                *x = l(*fx, *x);
                *y = l(*fy, *y);
                *angle = l(*fa, *angle);
            }
            (Item::Disc { x, y, r, .. }, Item::Disc { x: fx, y: fy, r: fr, .. }) | (Item::Burst { x, y, r, .. }, Item::Burst { x: fx, y: fy, r: fr, .. }) | (Item::Puff { x, y, r, .. }, Item::Puff { x: fx, y: fy, r: fr, .. }) => {
                *x = l(*fx, *x);
                *y = l(*fy, *y);
                *r = l(*fr, *r);
            }
            (Item::Arc { x, y, r, from: a0, to: a1, .. }, Item::Arc { x: fx, y: fy, r: fr, from: f0, to: f1, .. }) => {
                *x = l(*fx, *x);
                *y = l(*fy, *y);
                *r = l(*fr, *r);
                *a0 = l(*f0, *a0);
                *a1 = l(*f1, *a1);
            }
            (Item::Ring { x, y, rx, ry, .. }, Item::Ring { x: fx, y: fy, rx: frx, ry: fry, .. }) => {
                *x = l(*fx, *x);
                *y = l(*fy, *y);
                *rx = l(*frx, *rx);
                *ry = l(*fry, *ry);
            }
            (Item::Pillar { x0, y0, x1, y1, .. }, Item::Pillar { x0: a, y0: b, x1: c, y1: d, .. }) => {
                *x0 = l(*a, *x0);
                *y0 = l(*b, *y0);
                *x1 = l(*c, *x1);
                *y1 = l(*d, *y1);
            }
            _ => return None,
        }
        Some(it)
    }
}

/// JavaScript's Math.round: the nearest whole number, halves up.
pub fn js_round(v: f64) -> f64 {
    let f = v.floor();
    if v - f >= 0.5 {
        f + 1.0
    } else {
        f
    }
}

/// JavaScript's Math.hypot for two values (V8's scaled sum), so distances compare the same.
pub fn js_hypot(a: f64, b: f64) -> f64 {
    let (a, b) = (a.abs(), b.abs());
    let max = a.max(b);
    if max == 0.0 {
        return 0.0;
    }
    let (mut sum, mut comp) = (0.0f64, 0.0f64);
    for v in [a, b] {
        let n = v / max;
        let summand = n * n - comp;
        let pre = sum + summand;
        comp = (pre - sum) - summand;
        sum = pre;
    }
    sum.sqrt() * max
}

pub fn rad(d: f64) -> f64 {
    (d * std::f64::consts::PI) / 180.0
}

/// A 4-connected line's pixels: a diagonal step takes a corner pixel, so it reads as a stroke.
pub fn line_of(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<(f64, f64)> {
    let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1.0);
    let mut pts = Vec::new();
    let mut prev: Option<(f64, f64)> = None;
    let mut i = 0.0;
    while i <= n {
        let x = js_round(x0 + ((x1 - x0) * i) / n);
        let y = js_round(y0 + ((y1 - y0) * i) / n);
        if let Some((px, py)) = prev {
            if x != px && y != py {
                pts.push((x, py));
            }
        }
        pts.push((x, y));
        prev = Some((x, y));
        i += 1.0;
    }
    pts
}

/// A canvas the items draw on: `w * h` pixels, the sprite's (0, 0) at `origin`.
pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub origin: (i32, i32),
    pub px: Vec<Option<Rgb>>,
}

impl Canvas {
    /// Puts a pixel at sprite coordinates (x, y) moved by `shift`; returns where it landed.
    pub fn plot(&mut self, x: f64, y: f64, shift: (i32, i32), c: Rgb) -> Option<(usize, usize)> {
        let px = js_round(x + shift.0 as f64) + self.origin.0 as f64;
        let py = js_round(y + shift.1 as f64) + self.origin.1 as f64;
        if px >= 0.0 && px < self.w as f64 && py >= 0.0 && py < self.h as f64 {
            let (px, py) = (px as usize, py as usize);
            self.px[py * self.w + px] = Some(c);
            Some((px, py))
        } else {
            None
        }
    }

    /// One pixel of `ink` on every empty side of the given pixels.
    pub fn outline(&mut self, inked: &[(usize, usize)], ink: Rgb) {
        for &(x, y) in inked {
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                if nx >= 0 && ny >= 0 && (nx as usize) < self.w && (ny as usize) < self.h {
                    let j = ny as usize * self.w + nx as usize;
                    if self.px[j].is_none() {
                        self.px[j] = Some(ink);
                    }
                }
            }
        }
    }
}

/// A piece cut out of the drawing: its pixels (x, y, colour), its pivot, the angle it points at,
/// and whether it turns with clean edges (`smooth`) instead of by nearest pixel; `straight` is a
/// smooth piece's measure when it is redrawn per angle.
#[derive(Clone, Debug)]
pub struct Cut {
    pub cells: Vec<(i32, i32, Rgb)>,
    pub pivot: (f64, f64),
    pub angle: f64,
    pub smooth: bool,
    pub straight: Option<sheet::Straight>,
}

impl Cut {
    pub fn new(cells: Vec<(i32, i32, Rgb)>, pivot: (f64, f64), angle: f64, smooth: bool) -> Cut {
        let tip = (pivot.0 + rad(angle).cos(), pivot.1 + rad(angle).sin());
        let straight = if smooth { sheet::redraws(&cells, pivot, tip) } else { None };
        Cut { cells, pivot, angle, smooth, straight }
    }
}

/// What items read from the sprite: its pictures and its pieces, already cut out.
pub struct Library<'a> {
    pub pics: &'a std::collections::HashMap<String, super::Pic>,
    pub pieces: &'a std::collections::HashMap<String, Cut>,
    /// Each sheet bone's entries (cells in the drawing, as if at rest) and its pivot.
    pub held: &'a std::collections::HashMap<String, (Vec<Vec<(i32, i32, Rgb)>>, (f64, f64))>,
}

/// Draws items in order; returns the pixels they inked (for an outline).
pub fn draw(cv: &mut Canvas, items: &[Item], shift: (i32, i32), odd: bool, lib: &Library) -> Vec<(usize, usize)> {
    let mut inked = Vec::new();
    let flick = if odd { 1.0 } else { 0.0 };
    for it in items {
        let mut put = |cv: &mut Canvas, x: f64, y: f64, c: Rgb| {
            if let Some(p) = cv.plot(x, y, shift, c) {
                inked.push(p);
            }
        };
        match it {
            Item::Dots { c, pts } => {
                for &(x, y) in pts {
                    put(cv, x, y, *c);
                }
            }
            Item::Line { a, b, c, beside, offset, every } => {
                let steep = (b.1 - a.1).abs() > (b.0 - a.0).abs();
                let across = |k: i32| if steep { (k as f64, 0.0) } else { (0.0, k as f64) };
                for (i, (x, y)) in line_of(a.0, a.1, b.0, b.1).into_iter().enumerate() {
                    if i % (*every).max(1) != 0 {
                        continue;
                    }
                    let (ox, oy) = across(*offset);
                    put(cv, x + ox, y + oy, *c);
                    if let Some(s) = beside {
                        let (ox, oy) = across(offset + 1);
                        put(cv, x + ox, y + oy, *s);
                    }
                }
            }
            Item::Strip { a, b, width, lanes, lanes2 } => {
                let len = js_hypot(b.0 - a.0, b.1 - a.1);
                let len = if len == 0.0 { 1.0 } else { len };
                let (ux, uy) = ((b.0 - a.0) / len, (b.1 - a.1) / len);
                let (px, py) = (-uy, ux);
                let mut seen = std::collections::HashSet::new();
                let mut t = 0.0;
                while t <= len {
                    let mut o = 0.0;
                    while o < *width {
                        let k = o.floor() as usize;
                        let x = js_round(a.0 + ux * t + px * (o - (width - 1.0) / 2.0));
                        let y = js_round(a.1 + uy * t + py * (o - (width - 1.0) / 2.0));
                        o += 0.5;
                        if !seen.insert((x as i64, y as i64)) {
                            continue;
                        }
                        let set = if t < len * 0.5 || lanes2.is_empty() { lanes } else { lanes2 };
                        if let Some(l) = set.get(k.min(set.len().saturating_sub(1))) {
                            let odd_px = (x + y) % 2.0 != 0.0;
                            put(cv, x, y, if odd_px { l.c } else { l.even.unwrap_or(l.c) });
                        }
                    }
                    t += 0.5;
                }
            }
            Item::Pic { name, x, y } => {
                if let Some(p) = lib.pics.get(name) {
                    for (r, row) in p.rows.iter().enumerate() {
                        for (cx, ch) in row.chars().enumerate() {
                            if let Some(c) = p.keys.get(&ch) {
                                put(cv, x + cx as f64, y + r as f64, *c);
                            }
                        }
                    }
                }
            }
            Item::Piece { name, x, y, angle } => {
                if let Some(p) = lib.pieces.get(name) {
                    let px = if p.smooth { turned_clean(p, *x, *y, *angle) } else { turned(&p.cells, p.pivot, p.angle, *x, *y, *angle) };
                    for (px, py, c) in px {
                        put(cv, px as f64, py as f64, c);
                    }
                }
            }
            Item::Held { bone, x, y, angle } => {
                if let Some((entries, pivot)) = lib.held.get(bone) {
                    let e = &entries[super::sheet::index(entries.len(), *angle)];
                    let (ox, oy) = (js_round(x - pivot.0), js_round(y - pivot.1));
                    for &(px, py, c) in e {
                        put(cv, px as f64 + ox, py as f64 + oy, c);
                    }
                }
            }
            Item::Disc { x, y, r, pad, colours, stops } => {
                let mut yy = -r;
                while yy <= *r {
                    let mut xx = -r;
                    while xx <= *r {
                        let d = js_hypot(xx, yy) / (r + pad);
                        let k = stops.iter().filter(|&&s| d > s).count();
                        if d <= 1.0 {
                            if let Some(c) = colours.get(k.min(colours.len().saturating_sub(1))) {
                                put(cv, x + xx, y + yy, *c);
                            }
                        }
                        xx += 1.0;
                    }
                    yy += 1.0;
                }
            }
            Item::Arc { x, y, r, from, to, c, width, inner } => {
                let n = ((to - from).abs() / 3.0).ceil();
                if n == 0.0 {
                    continue;
                }
                let mut i = 0.0;
                while i <= n {
                    let a = rad(from + ((to - from) * i) / n);
                    let w = js_round(width * (i / n)).max(1.0);
                    let mut k = 0.0;
                    while k < w {
                        put(cv, x + a.cos() * (r - k), y + a.sin() * (r - k), if k != 0.0 { *inner } else { *c });
                        k += 1.0;
                    }
                    i += 1.0;
                }
            }
            Item::Ring { x, y, rx, ry, c, dotted } => {
                let n = js_round((rx + ry) * 3.0).max(12.0) as i64;
                for i in 0..n {
                    if *dotted && (i + flick as i64) % 3 == 0 {
                        continue;
                    }
                    let a = (i as f64 / n as f64) * std::f64::consts::PI * 2.0;
                    put(cv, x + a.cos() * rx, y + a.sin() * ry, *c);
                }
            }
            Item::Burst { x, y, r, c, tip, core } => {
                for k in 0..8 {
                    let a = (k as f64 / 8.0) * std::f64::consts::PI * 2.0 + if odd { 0.2 } else { 0.0 };
                    let mut d = (r - 3.0).max(1.0);
                    while d <= *r {
                        put(cv, x + a.cos() * d, y + a.sin() * d, if d == *r { *tip } else { *c });
                        d += 1.0;
                    }
                }
                put(cv, *x, *y, *core);
            }
            Item::Puff { x, y, r, c, inner } => {
                let mut yy = -r;
                while yy <= *r {
                    let mut xx = -r;
                    while xx <= *r {
                        let d = js_hypot(xx, yy);
                        if !(d > *r || (xx + yy + flick) % 2.0 != 0.0) {
                            put(cv, x + xx, y + yy, if d > r * 0.6 { *c } else { *inner });
                        }
                        xx += 1.0;
                    }
                    yy += 1.0;
                }
            }
            Item::Pillar { x0, y0, x1, y1, core, edge } => {
                let mid = (x0 + x1) / 2.0;
                let mut x = *x0;
                while x <= *x1 {
                    let mut y = *y0;
                    while y <= *y1 {
                        let is_core = (x - mid).abs() <= (x1 - x0) / 4.0;
                        if is_core || (x + y + flick) % 2.0 == 0.0 {
                            put(cv, x, y, if is_core { *core } else { *edge });
                        }
                        y += 1.0;
                    }
                    x += 1.0;
                }
            }
        }
    }
    inked
}

/// A piece's pixels turned about its pivot and placed with the pivot at (hx, hy): every output
/// pixel takes the piece pixel its centre falls on, so the piece keeps its length, width and colours.
pub fn turned(cells: &[(i32, i32, Rgb)], pivot: (f64, f64), at: f64, hx: f64, hy: f64, angle: f64) -> Vec<(i64, i64, Rgb)> {
    let (px, py) = pivot;
    let t = rad(angle - at);
    let (cos, sin) = (t.cos(), t.sin());
    let mut reach: f64 = 0.0;
    for &(x, y, _) in cells {
        reach = reach.max(js_hypot(x as f64 + 0.5 - px, y as f64 + 0.5 - py));
    }
    let map: std::collections::HashMap<(i64, i64), Rgb> = cells.iter().map(|&(x, y, c)| ((x as i64, y as i64), c)).collect();
    let mut out = Vec::new();
    let mut yy = (hy - reach - 1.0).floor();
    while yy <= hy + reach + 1.0 {
        let mut xx = (hx - reach - 1.0).floor();
        while xx <= hx + reach + 1.0 {
            let (dx, dy) = (xx + 0.5 - hx, yy + 0.5 - hy);
            let sx = (px + dx * cos + dy * sin + 1e-6).floor() as i64;
            let sy = (py - dx * sin + dy * cos + 1e-6).floor() as i64;
            if let Some(c) = map.get(&(sx, sy)) {
                out.push((xx as i64, yy as i64, *c));
            }
            xx += 1.0;
        }
        yy += 1.0;
    }
    out
}

/// A `smooth` piece turned and placed like [`turned`], drawn as an angle sheet's entry is: a
/// straight piece (`Cut::straight`) redrawn as parallel pixel lines of constant width, any other turned with
/// cleanEdge on its colours. A quarter turn is exact already, and stays [`turned`]'s. The pivot
/// moves by whole pixels (a half goes down, as in [`turned`]), so a piece sliding by fractions keeps
/// one shape.
fn turned_clean(p: &Cut, hx: f64, hy: f64, angle: f64) -> Vec<(i64, i64, Rgb)> {
    let by = angle - p.angle;
    if quarter(by).is_some() {
        return turned(&p.cells, p.pivot, p.angle, hx, hy, angle);
    }
    let cells = match &p.straight {
        Some(st) => sheet::redraw(st, p.pivot, by),
        None => sheet::turned(&p.cells, p.pivot, by, Method::CleanEdge),
    };
    let whole = |d: f64| (d - 0.5).ceil() as i64;
    let (ox, oy) = (whole(hx - p.pivot.0), whole(hy - p.pivot.1));
    cells.into_iter().map(|(x, y, c)| (x as i64 + ox, y as i64 + oy, c)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_smooth_piece_keeps_its_width_and_colours_at_any_angle() {
        // A blade two pixels wide and twelve long, a light lane and a dark one, pointing right.
        let (l, d) = ([200, 200, 200], [90, 90, 90]);
        let cells: Vec<_> = (0..12).flat_map(|x| [(x, 0, l), (x, 1, d)]).collect();
        let cut = Cut::new(cells, (0.0, 1.0), 0.0, true);
        assert!(cut.straight.is_some());
        for deg in (0..360).step_by(5) {
            let px = turned_clean(&cut, 20.0, 20.0, deg as f64);
            let at: std::collections::HashMap<_, _> = px.iter().map(|&(x, y, c)| ((x, y), c)).collect();
            assert_eq!(at.len(), px.len(), "{}: a pixel drawn twice", deg);
            // Across the minor axis every row (or column) holds exactly the two lanes.
            let steep = rad(deg as f64).sin().abs() > rad(deg as f64).cos().abs() + 1e-9;
            let mut rows: std::collections::HashMap<i64, Vec<Rgb>> = Default::default();
            for (&(x, y), &c) in &at {
                rows.entry(if steep { y } else { x }).or_default().push(c);
            }
            for (r, cs) in rows {
                assert!(cs.len() == 2 && cs.contains(&l) && cs.contains(&d), "{} at {}: {:?}", deg, r, cs);
            }
        }
    }

    #[test]
    fn a_smooth_quarter_turn_is_the_plain_one() {
        let cells = vec![(0, 0, [1, 1, 1]), (1, 0, [2, 2, 2]), (2, 0, [3, 3, 3]), (2, 1, [4, 4, 4])];
        let cut = Cut::new(cells.clone(), (0.5, 0.5), 0.0, true);
        for deg in [0.0, 90.0, 180.0, -90.0] {
            let (mut a, mut b) = (turned_clean(&cut, 5.5, 5.5, deg), turned(&cells, (0.5, 0.5), 0.0, 5.5, 5.5, deg));
            a.sort();
            b.sort();
            assert_eq!(a, b, "{}", deg);
        }
    }

    #[test]
    fn rounding_and_distance_match_javascript() {
        assert_eq!(js_round(2.5), 3.0);
        assert_eq!(js_round(-2.5), -2.0);
        assert_eq!(js_round(0.49999999999999994), 0.0);
        assert_eq!(js_hypot(3.0, 4.0), 5.0);
    }

    #[test]
    fn lines_are_four_connected() {
        assert_eq!(line_of(0.0, 0.0, 2.0, 2.0), vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (2.0, 1.0), (2.0, 2.0)]);
    }

    #[test]
    fn a_piece_turned_a_quarter_stands_up() {
        // Three pixels pointing right from a pivot at the first one's centre, turned to point up.
        let cells = vec![(0, 0, [1, 1, 1]), (1, 0, [2, 2, 2]), (2, 0, [3, 3, 3])];
        let mut got = turned(&cells, (0.5, 0.5), 0.0, 5.5, 5.5, -90.0);
        got.sort();
        assert_eq!(got, vec![(5, 3, [3, 3, 3]), (5, 4, [2, 2, 2]), (5, 5, [1, 1, 1])]);
    }
}
