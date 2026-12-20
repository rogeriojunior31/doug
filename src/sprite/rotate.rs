// Pixel-art rotation of a part of the region grid, by one of two methods.
//
// Turning a pixel drawing by sampling the nearest pixel breaks its lines into stairs with holes and
// strays. Both methods avoid that, and both run on region chars, not colours, so neither can make a
// new colour: every output cell is one of the part's own chars, and the style shades the turned
// part like the rest of the body.
//
// - cleanEdge (the default): each output cell's centre is turned back onto the part and the char
//   there is chosen by torcado's cleanEdge rules (MIT licence, https://torcado.com/cleanEdge/,
//   source https://gist.github.com/torcado194/e2794f5a4b22049ac0a41f972d14c329): around the
//   sampled cell it looks for 45-degree and 2:1 edges in the 5x5 neighbourhood and cuts the cell
//   along them, so a diagonal edge stays a straight edge and a thin line keeps its width. The port
//   below follows the shader line by line; "colours" are region chars (equal or not), and when two
//   chars compete the one with fewer cells in the part (a thin detail) has priority, then empty
//   loses to any char, as transparent loses to opaque in the shader.
// - RotSprite (`method=rotsprite`): enlarge the part 8 times with Scale2x (three times, which
//   rounds diagonals instead of blocking them), turn the big picture by nearest sample, and sample
//   it back at each output cell's centre.
//
// Quarter turns (0, 90, 180, 270 degrees) are exact permutations of the cells with both. After a
// free turn, a lone cell with no neighbour is dropped and a one-cell hole closed by its neighbours,
// so the part stays one clean shape.

use super::grid::EMPTY;

/// A cell of a part: its position and its region char.
pub type Cell = (i32, i32, char);

/// How a free (not quarter) turn samples the part.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Method {
    #[default]
    CleanEdge,
    RotSprite,
}

impl Method {
    pub fn parse(s: &str) -> Result<Method, String> {
        match s {
            "cleanedge" => Ok(Method::CleanEdge),
            "rotsprite" => Ok(Method::RotSprite),
            m => Err(format!("method is cleanedge or rotsprite, got '{}'", m)),
        }
    }
}

/// The cells turned by `angle` degrees (clockwise on screen, y down) about `pivot`, given in pixel
/// corner coordinates: pixel (x, y) covers x..x+1, y..y+1, so (x + 0.5, y + 0.5) is its centre.
pub fn rotate_with(cells: &[Cell], pivot: (f64, f64), angle: f64, method: Method) -> Vec<Cell> {
    if quarter(angle).is_some() {
        return rotate_raw(cells, pivot, angle, method);
    }
    clean(rotate_raw(cells, pivot, angle, method))
}

/// The number of quarter turns (0 to 3) when `angle` is a whole number of them.
pub fn quarter(angle: f64) -> Option<i32> {
    let a = angle.rem_euclid(360.0);
    let q = (a / 90.0).round();
    // Within a millionth of a degree: a solved pose at rest is exactly the drawing.
    ((a - q * 90.0).abs() < 1e-6).then_some(q as i32 % 4)
}

/// The turned cells before the lone-cell and hole clean-up (what the method itself gives).
pub fn rotate_raw(cells: &[Cell], pivot: (f64, f64), angle: f64, method: Method) -> Vec<Cell> {
    if cells.is_empty() {
        return Vec::new();
    }
    if let Some(k) = quarter(angle) {
        // Exact, and never cleaned up: a quarter turn keeps the drawing as drawn.
        return quarter_turn(cells, pivot, k);
    }
    let a = angle.rem_euclid(360.0);
    match method {
        Method::CleanEdge => cleanedge(cells, pivot, a),
        Method::RotSprite => rotsprite(cells, pivot, a),
    }
}

/// An exact quarter turn: each cell centre turned about the pivot lands on a cell (on a corner
/// when the pivot's x and y differ by a half, then the cell below and right of it).
fn quarter_turn(cells: &[Cell], (px, py): (f64, f64), k: i32) -> Vec<Cell> {
    cells
        .iter()
        .map(|&(x, y, ch)| {
            let (dx, dy) = (x as f64 + 0.5 - px, y as f64 + 0.5 - py);
            let (rx, ry) = match k {
                0 => (dx, dy),
                1 => (-dy, dx),
                2 => (-dx, -dy),
                _ => (dy, -dx),
            };
            ((px + rx + 1e-9).floor() as i32, (py + ry + 1e-9).floor() as i32, ch)
        })
        .collect()
}

/// One Scale2x (EPX) step: each cell becomes 2x2; a corner takes the neighbour two sides agree on.
fn scale2x(src: &[char], w: usize, h: usize) -> Vec<char> {
    let at = |x: i32, y: i32| if x < 0 || y < 0 || x as usize >= w || y as usize >= h { EMPTY } else { src[y as usize * w + x as usize] };
    let mut out = vec![EMPTY; w * h * 4];
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let p = at(x, y);
            let (a, b, c, d) = (at(x, y - 1), at(x + 1, y), at(x - 1, y), at(x, y + 1));
            let e0 = if c == a && c != d && a != b { a } else { p };
            let e1 = if a == b && a != c && b != d { b } else { p };
            let e2 = if d == c && d != b && c != a { c } else { p };
            let e3 = if b == d && b != a && d != c { d } else { p };
            let (ox, oy) = (x as usize * 2, y as usize * 2);
            out[oy * w * 2 + ox] = e0;
            out[oy * w * 2 + ox + 1] = e1;
            out[(oy + 1) * w * 2 + ox] = e2;
            out[(oy + 1) * w * 2 + ox + 1] = e3;
        }
    }
    out
}

const UP: i32 = 8;

fn rotsprite(cells: &[Cell], (px, py): (f64, f64), a: f64) -> Vec<Cell> {
    // The part on its own small grid, a cell of margin round it.
    let x0 = cells.iter().map(|c| c.0).min().unwrap_or(0) - 1;
    let y0 = cells.iter().map(|c| c.1).min().unwrap_or(0) - 1;
    let x1 = cells.iter().map(|c| c.0).max().unwrap_or(0) + 1;
    let y1 = cells.iter().map(|c| c.1).max().unwrap_or(0) + 1;
    let (mut w, mut h) = ((x1 - x0 + 1) as usize, (y1 - y0 + 1) as usize);
    let mut big = vec![EMPTY; w * h];
    for &(x, y, ch) in cells {
        big[(y - y0) as usize * w + (x - x0) as usize] = ch;
    }
    let mut s = 1;
    while s < UP {
        big = scale2x(&big, w, h);
        w *= 2;
        h *= 2;
        s *= 2;
    }
    let t = a.to_radians();
    let (cos, sin) = (t.cos(), t.sin());
    // Where the part can land: its box's corners turned.
    let corners = [(x0, y0), (x1 + 1, y0), (x0, y1 + 1), (x1 + 1, y1 + 1)];
    let turned: Vec<(f64, f64)> = corners
        .iter()
        .map(|&(cx, cy)| {
            let (dx, dy) = (cx as f64 - px, cy as f64 - py);
            (px + dx * cos - dy * sin, py + dx * sin + dy * cos)
        })
        .collect();
    let ox0 = turned.iter().map(|p| p.0).fold(f64::MAX, f64::min).floor() as i32 - 1;
    let oy0 = turned.iter().map(|p| p.1).fold(f64::MAX, f64::min).floor() as i32 - 1;
    let ox1 = turned.iter().map(|p| p.0).fold(f64::MIN, f64::max).ceil() as i32 + 1;
    let oy1 = turned.iter().map(|p| p.1).fold(f64::MIN, f64::max).ceil() as i32 + 1;
    let mut out = Vec::new();
    for oy in oy0..=oy1 {
        for ox in ox0..=ox1 {
            // The output cell's centre, turned back onto the enlarged part.
            let (dx, dy) = (ox as f64 + 0.5 - px, oy as f64 + 0.5 - py);
            let sx = px + dx * cos + dy * sin;
            let sy = py - dx * sin + dy * cos;
            let bx = ((sx - x0 as f64) * UP as f64).floor();
            let by = ((sy - y0 as f64) * UP as f64).floor();
            if bx < 0.0 || by < 0.0 || bx >= w as f64 || by >= h as f64 {
                continue;
            }
            let ch = big[by as usize * w + bx as usize];
            if ch != EMPTY {
                out.push((ox, oy, ch));
            }
        }
    }
    out
}

// ---- cleanEdge (torcado, MIT; see the top of this file) ----

/// The part on its own small grid, for sampling: chars by cell, empty outside, and each char's
/// priority (fewer cells: higher).
struct Src {
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    cells: Vec<char>,
    count: std::collections::HashMap<char, usize>,
}

impl Src {
    fn new(cells: &[Cell]) -> Src {
        let x0 = cells.iter().map(|c| c.0).min().unwrap_or(0);
        let y0 = cells.iter().map(|c| c.1).min().unwrap_or(0);
        let w = cells.iter().map(|c| c.0).max().unwrap_or(0) - x0 + 1;
        let h = cells.iter().map(|c| c.1).max().unwrap_or(0) - y0 + 1;
        let mut g = vec![EMPTY; (w * h) as usize];
        let mut count = std::collections::HashMap::new();
        for &(x, y, ch) in cells {
            g[((y - y0) * w + x - x0) as usize] = ch;
            *count.entry(ch).or_insert(0) += 1;
        }
        Src { x0, y0, w, h, cells: g, count }
    }

    fn at(&self, x: i32, y: i32) -> char {
        let (x, y) = (x - self.x0, y - self.y0);
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            EMPTY
        } else {
            self.cells[(y * self.w + x) as usize]
        }
    }

    /// The shader's `higher`: `a` wins an overlap with `b`. Any char beats empty (opaque beats
    /// transparent); between chars, the one with fewer cells (a thin detail), then the lower char.
    fn higher(&self, a: char, b: char) -> bool {
        if a == b {
            return false;
        }
        if a == EMPTY || b == EMPTY {
            return b == EMPTY;
        }
        let (na, nb) = (self.count.get(&a).copied().unwrap_or(0), self.count.get(&b).copied().unwrap_or(0));
        (na, a) < (nb, b)
    }
}

type V2 = (f64, f64);

/// The shader's colour distance between two chars: 0 when equal, else 1.
fn cd(a: char, b: char) -> f64 {
    if a == b {
        0.0
    } else {
        1.0
    }
}

fn sim3(a: char, b: char, c: char) -> bool {
    a == b && b == c
}

fn sim4(a: char, b: char, c: char, d: char) -> bool {
    a == b && b == c && c == d
}

fn mul(a: V2, b: V2) -> V2 {
    (a.0 * b.0, a.1 * b.1)
}

fn add(a: V2, b: V2) -> V2 {
    (a.0 + b.0, a.1 + b.1)
}

/// The shader's `distToLine`: the signed distance of `p` from the line through `p1`, `p2`, positive
/// on the side `dir` points to.
fn dist_to_line(p: V2, p1: V2, p2: V2, dir: V2) -> f64 {
    let ld = (p2.0 - p1.0, p2.1 - p1.1);
    let perp = (ld.1, -ld.0);
    let to1 = (p1.0 - p.0, p1.1 - p.1);
    let len = perp.0.hypot(perp.1);
    let s = if perp.0 * dir.0 + perp.1 * dir.1 > 0.0 { 1.0 } else { -1.0 };
    s * (perp.0 * to1.0 + perp.1 * to1.1) / len
}

/// The 3x5 + 2 neighbourhood the shader's `sliceDist` reads, named as it names them (up, down,
/// forward, back, relative to the quadrant), already permuted by the caller.
struct Nb {
    ub: char,
    u: char,
    uf: char,
    uff: char,
    b: char,
    c: char,
    f: char,
    ff: char,
    db: char,
    d: char,
    df: char,
    dff: char,
    ddb: char,
    dd: char,
    ddf: char,
}

/// The shader's `sliceDist` with SLOPE and CLEANUP on and a line width of 1: the char cutting into
/// this quadrant of the cell, if any.
fn slice(src: &Src, point: V2, main_dir: V2, pd: V2, n: &Nb) -> Option<char> {
    let line_width = 1.0f64.clamp(0.45, 1.142);
    let point = add(mul(main_dir, (point.0 - 0.5, point.1 - 0.5)), (0.5, 0.5));
    let Nb { ub, u, uf, uff, b, c, f, ff, db, d, df, dff, ddb, dd, ddf } = *n;
    let hi = |a: char, b: char| src.higher(a, b);
    // Edge detection: is the edge between c and df, or between f and d?
    let against = 4.0 * cd(f, d) + cd(uf, c) + cd(c, db) + cd(ff, df) + cd(df, dd);
    let towards = 4.0 * cd(c, df) + cd(u, f) + cd(f, dff) + cd(b, d) + cd(d, ddf);
    let mut should = against < towards || (against < towards + 0.001 && !hi(c, f));
    if sim4(f, d, b, u) && sim4(uf, df, db, ub) && c != f {
        should = false; // checkerboard
    }
    if !should {
        return None;
    }
    let center = (0.5, 0.5);
    let neg = (-pd.0, -pd.1);
    let at = |v: V2| add(center, mul(v, pd));
    let pick = |dist: f64, a: char, b: char, base: char| -> Option<char> {
        let dist = dist - line_width / 2.0;
        (dist <= 0.0).then(|| if cd(base, a) <= cd(base, b) { a } else { b })
    };
    let mut flip = false;
    if sim3(f, d, db) && !sim3(f, d, b) && uf != db {
        // Lower shallow 2:1 slant.
        if !(c == df && hi(c, f)) {
            if hi(c, f) {
                flip = true;
            }
            if u == f && c != df && !hi(c, u) {
                flip = true;
            }
        }
        let mut dist = if flip {
            line_width - dist_to_line(point, at((1.5, -1.0)), at((-0.5, 0.0)), neg)
        } else {
            dist_to_line(point, at((1.5, 0.0)), at((-0.5, 1.0)), pd)
        };
        if !flip && c == uf && !(sim3(c, uf, uff) && !sim3(c, uf, ff) && d != uff) {
            dist = dist.min(dist_to_line(point, at((2.0, -1.0)), at((0.0, 1.0)), pd));
        }
        return pick(dist, f, d, c);
    }
    if sim3(uf, f, d) && !sim3(u, f, d) && uf != db {
        // Forward steep 2:1 slant.
        if !(c == df && hi(c, d)) {
            if hi(c, d) {
                flip = true;
            }
            if b == d && c != df && !hi(c, d) {
                flip = true;
            }
        }
        let mut dist = if flip {
            line_width - dist_to_line(point, at((0.0, -0.5)), at((-1.0, 1.5)), neg)
        } else {
            dist_to_line(point, at((1.0, -0.5)), at((0.0, 1.5)), pd)
        };
        if !flip && c == db && !(sim3(c, db, ddb) && !sim3(c, db, dd) && f != ddb) {
            dist = dist.min(dist_to_line(point, at((1.0, 0.0)), at((-1.0, 2.0)), pd));
        }
        return pick(dist, f, d, c);
    }
    if f == d {
        // 45-degree diagonal.
        if c == df && hi(c, f) {
            if c != dd && c != ff {
                flip = true;
            }
        } else {
            if hi(c, f) {
                flip = true;
            }
            if c != b && sim4(b, f, d, u) {
                flip = true;
            }
        }
        if ((f == db && sim3(u, f, df)) || (uf == d && sim3(b, d, df))) && c != df {
            flip = true;
        }
        let mut dist = if flip {
            line_width - dist_to_line(point, at((1.0, -1.0)), at((-1.0, 1.0)), neg)
        } else {
            dist_to_line(point, at((1.0, 0.0)), at((0.0, 1.0)), pd)
        };
        if !flip && sim3(c, uf, uff) && !sim3(c, uf, ff) && d != uff {
            dist = dist.max(dist_to_line(point, at((1.5, 0.0)), at((-0.5, 1.0)), pd));
        }
        if !flip && sim3(ddb, db, c) && !sim3(dd, db, c) && ddb != f {
            dist = dist.max(dist_to_line(point, at((1.0, -0.5)), at((0.0, 1.5)), pd));
        }
        return pick(dist, f, d, c);
    }
    if sim3(ff, df, d) && !sim3(ff, df, c) && uff != d {
        // Far corner of a shallow slant.
        if !(f == dff && hi(f, ff)) {
            if hi(f, ff) {
                flip = true;
            }
            if uf == ff && f != dff && !hi(f, uf) {
                flip = true;
            }
        }
        let dist = if flip {
            line_width - dist_to_line(point, at((2.5, -1.0)), at((0.5, 0.0)), neg)
        } else {
            dist_to_line(point, at((2.5, 0.0)), at((0.5, 1.0)), pd)
        };
        return pick(dist, ff, df, f);
    }
    if sim3(f, df, dd) && !sim3(c, df, dd) && f != ddb {
        // Far corner of a steep slant.
        if !(d == ddf && hi(d, dd)) {
            if hi(d, dd) {
                flip = true;
            }
            if db == dd && d != ddf && !hi(d, dd) {
                flip = true;
            }
        }
        let dist = if flip {
            line_width - dist_to_line(point, at((0.0, 0.5)), at((-1.0, 2.5)), neg)
        } else {
            dist_to_line(point, at((1.0, 0.5)), at((0.0, 2.5)), pd)
        };
        return pick(dist, df, dd, d);
    }
    None
}

/// The shader's main function: the char at point (x, y) of the part, in cell units (cell (i, j)
/// covers i..i+1, j..j+1).
fn cleanedge_at(src: &Src, x: f64, y: f64) -> char {
    let (cx, cy) = (x.floor(), y.floor());
    let local = (x - cx, y - cy);
    let (cx, cy) = (cx as i32, cy as i32);
    let pd = (if local.0 >= 0.5 { 1.0 } else { -1.0 }, if local.1 >= 0.5 { 1.0 } else { -1.0 });
    let (sx, sy) = (pd.0 as i32, pd.1 as i32);
    let p = |dx: i32, dy: i32| src.at(cx + dx * sx, cy + dy * sy);
    let (uub, uu, uuf) = (p(-1, -2), p(0, -2), p(1, -2));
    let (ubb, ub, u, uf, uff) = (p(-2, -1), p(-1, -1), p(0, -1), p(1, -1), p(2, -1));
    let (bb, b, c, f, ff) = (p(-2, 0), p(-1, 0), p(0, 0), p(1, 0), p(2, 0));
    let (dbb, db, d, df, dff) = (p(-2, 1), p(-1, 1), p(0, 1), p(1, 1), p(2, 1));
    let (ddb, dd, ddf) = (p(-1, 2), p(0, 2), p(1, 2));
    let mut col = c;
    // Corner, back and up slices: a neighbour's slice only ever reaches these three quadrants.
    let cn = Nb { ub, u, uf, uff, b, c, f, ff, db, d, df, dff, ddb, dd, ddf };
    let bn = Nb { ub: uf, u, uf: ub, uff: ubb, b: f, c, f: b, ff: bb, db: df, d, df: db, dff: dbb, ddb: ddf, dd, ddf: ddb };
    let un = Nb { ub: db, u: d, uf: df, uff: dff, b, c, f, ff, db: ub, d: u, df: uf, dff: uff, ddb: uub, dd: uu, ddf: uuf };
    if let Some(ch) = slice(src, local, (1.0, 1.0), pd, &cn) {
        col = ch;
    }
    if let Some(ch) = slice(src, local, (-1.0, 1.0), pd, &bn) {
        col = ch;
    }
    if let Some(ch) = slice(src, local, (1.0, -1.0), pd, &un) {
        col = ch;
    }
    col
}

fn cleanedge(cells: &[Cell], (px, py): (f64, f64), a: f64) -> Vec<Cell> {
    let src = Src::new(cells);
    let t = a.to_radians();
    let (cos, sin) = (t.cos(), t.sin());
    let (x0, y0, x1, y1) = (src.x0 - 1, src.y0 - 1, src.x0 + src.w + 1, src.y0 + src.h + 1);
    let corners = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)];
    let turned: Vec<V2> = corners
        .iter()
        .map(|&(cx, cy)| {
            let (dx, dy) = (cx as f64 - px, cy as f64 - py);
            (px + dx * cos - dy * sin, py + dx * sin + dy * cos)
        })
        .collect();
    let ox0 = turned.iter().map(|p| p.0).fold(f64::MAX, f64::min).floor() as i32 - 1;
    let oy0 = turned.iter().map(|p| p.1).fold(f64::MAX, f64::min).floor() as i32 - 1;
    let ox1 = turned.iter().map(|p| p.0).fold(f64::MIN, f64::max).ceil() as i32 + 1;
    let oy1 = turned.iter().map(|p| p.1).fold(f64::MIN, f64::max).ceil() as i32 + 1;
    let mut out = Vec::new();
    for oy in oy0..=oy1 {
        for ox in ox0..=ox1 {
            let (dx, dy) = (ox as f64 + 0.5 - px, oy as f64 + 0.5 - py);
            let sx = px + dx * cos + dy * sin;
            let sy = py - dx * sin + dy * cos;
            let ch = cleanedge_at(&src, sx, sy);
            if ch != EMPTY {
                out.push((ox, oy, ch));
            }
        }
    }
    out
}

/// Drops lone cells (no neighbour in 8 directions) and closes one-cell holes (all 4 sides filled,
/// by the char most of them have, the first in up, left, right, down order on a tie).
fn clean(cells: Vec<Cell>) -> Vec<Cell> {
    use std::collections::HashMap;
    let mut at: HashMap<(i32, i32), char> = cells.iter().map(|&(x, y, c)| ((x, y), c)).collect();
    if at.len() > 1 {
        let lone: Vec<(i32, i32)> = at
            .keys()
            .filter(|&&(x, y)| !(-1..=1).any(|dy| (-1..=1).any(|dx| (dx, dy) != (0, 0) && at.contains_key(&(x + dx, y + dy)))))
            .copied()
            .collect();
        for k in lone {
            at.remove(&k);
        }
    }
    let mut holes = Vec::new();
    let (x0, x1) = (at.keys().map(|k| k.0).min().unwrap_or(0), at.keys().map(|k| k.0).max().unwrap_or(0));
    let (y0, y1) = (at.keys().map(|k| k.1).min().unwrap_or(0), at.keys().map(|k| k.1).max().unwrap_or(0));
    for y in y0..=y1 {
        for x in x0..=x1 {
            if at.contains_key(&(x, y)) {
                continue;
            }
            let nb: Vec<char> = [(0, -1), (-1, 0), (1, 0), (0, 1)].iter().filter_map(|(dx, dy)| at.get(&(x + dx, y + dy)).copied()).collect();
            if nb.len() == 4 {
                let best = nb.iter().max_by_key(|&&c| (nb.iter().filter(|&&d| d == c).count(), std::cmp::Reverse(nb.iter().position(|&d| d == c)))).copied();
                if let Some(c) = best {
                    holes.push((x, y, c));
                }
            }
        }
    }
    let mut out: Vec<Cell> = at.into_iter().map(|((x, y), c)| (x, y, c)).collect();
    out.extend(holes);
    out.sort_by_key(|&(x, y, _)| (y, x));
    out
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    const BOTH: [Method; 2] = [Method::CleanEdge, Method::RotSprite];

    fn sorted(mut v: Vec<Cell>) -> Vec<Cell> {
        v.sort_by_key(|&(x, y, _)| (y, x));
        v
    }

    /// A blade: 2 cells wide, 8 long, pointing down from (4, 2), with a guard of another char.
    fn blade() -> Vec<Cell> {
        let mut v = Vec::new();
        for x in 2..7 {
            v.push((x, 2, 'g'));
        }
        for y in 3..11 {
            v.push((4, y, 's'));
            v.push((5, y, if y % 3 == 0 { 't' } else { 's' }));
        }
        v
    }

    /// A long plain blade for width checks: 2 wide, `len` long, pointing down from a 6-wide guard
    /// at row 0 (pivot at the guard's middle, 5,0.5).
    pub(crate) fn long_blade(len: i32) -> Vec<Cell> {
        let mut v: Vec<Cell> = (2..8).map(|x| (x, 0, 'g')).collect();
        for y in 1..=len {
            v.push((4, y, 's'));
            v.push((5, y, 's'));
        }
        v
    }

    /// One piece, joined through sides and corners (8-connected)?
    fn one_piece(r: &[Cell]) -> bool {
        let at: HashSet<(i32, i32)> = r.iter().map(|c| (c.0, c.1)).collect();
        let mut seen = HashSet::new();
        let mut todo = vec![(r[0].0, r[0].1)];
        while let Some((x, y)) = todo.pop() {
            if !seen.insert((x, y)) {
                continue;
            }
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if at.contains(&(x + dx, y + dy)) {
                        todo.push((x + dx, y + dy));
                    }
                }
            }
        }
        seen.len() == at.len()
    }

    /// Cells of `ch` with no 4-neighbour of `ch` (a corner-only stray or a broken stair step).
    pub(crate) fn strays(r: &[Cell], ch: char) -> usize {
        let at: HashSet<(i32, i32)> = r.iter().filter(|c| c.2 == ch).map(|c| (c.0, c.1)).collect();
        at.iter().filter(|&&(x, y)| ![(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| at.contains(&(x + dx, y + dy)))).count()
    }

    /// The narrowest a blade of `ch` is across its middle: along rows and along columns, the
    /// shortest run of `ch` met in the middle half of the blade's length (both are 2 or more for
    /// a blade that looks two pixels wide at any angle).
    pub(crate) fn min_width(r: &[Cell], ch: char) -> usize {
        let at: HashSet<(i32, i32)> = r.iter().filter(|c| c.2 == ch).map(|c| (c.0, c.1)).collect();
        let runs = |pts: Vec<i32>| -> Vec<usize> {
            let mut pts = pts;
            pts.sort();
            let mut out = Vec::new();
            let mut n = 0;
            for k in 0..pts.len() {
                n += 1;
                if k + 1 == pts.len() || pts[k + 1] != pts[k] + 1 {
                    out.push(n);
                    n = 0;
                }
            }
            out
        };
        let mid = |vals: Vec<i32>| {
            let (lo, hi) = (*vals.iter().min().unwrap_or(&0), *vals.iter().max().unwrap_or(&0));
            let q = (hi - lo) / 4;
            (lo + q, hi - q)
        };
        let (y0, y1) = mid(at.iter().map(|p| p.1).collect());
        let (x0, x1) = mid(at.iter().map(|p| p.0).collect());
        let mut best = usize::MAX;
        // Runs along a row count when the blade is steeper than 45 degrees, and along a column
        // when flatter; at 45 both do.
        let (w, h) = (x1 - x0, y1 - y0);
        if h >= w {
            for y in y0..=y1 {
                for n in runs(at.iter().filter(|p| p.1 == y).map(|p| p.0).collect()) {
                    best = best.min(n);
                }
            }
        }
        if w >= h {
            for x in x0..=x1 {
                for n in runs(at.iter().filter(|p| p.0 == x).map(|p| p.1).collect()) {
                    best = best.min(n);
                }
            }
        }
        best
    }

    #[test]
    fn a_zero_turn_is_the_identity() {
        let b = blade();
        for m in BOTH {
            assert_eq!(sorted(rotate_with(&b, (5.0, 2.5), 0.0, m)), sorted(b.clone()));
            assert_eq!(sorted(rotate_with(&b, (5.0, 2.5), 360.0, m)), sorted(b.clone()));
        }
    }

    #[test]
    fn a_quarter_turn_is_exact() {
        // About a cell centre: (x, y) goes to (px - (y - py), py + (x - px)) for 90 degrees.
        let b = blade();
        for m in BOTH {
            let got = sorted(rotate_with(&b, (4.5, 2.5), 90.0, m));
            let want = sorted(b.iter().map(|&(x, y, c)| (4 - (y - 2), 2 + (x - 4), c)).collect());
            assert_eq!(got, want);
            // Four quarter turns come back to the start; -90 undoes 90.
            let mut r = b.clone();
            for _ in 0..4 {
                r = rotate_with(&r, (4.5, 2.5), 90.0, m);
            }
            assert_eq!(sorted(r), sorted(b.clone()));
            assert_eq!(sorted(rotate_with(&rotate_with(&b, (4.5, 2.5), 90.0, m), (4.5, 2.5), -90.0, m)), sorted(b.clone()));
        }
    }

    #[test]
    fn a_free_turn_keeps_the_part_clean() {
        let b = blade();
        let chars: HashSet<char> = b.iter().map(|c| c.2).collect();
        for m in BOTH {
            for angle in [10.0, 30.0, 45.0, 60.0, 135.0, 200.0, -35.0] {
                let r = rotate_with(&b, (5.0, 2.5), angle, m);
                // No char the part does not have: rotation makes no new colour.
                assert!(r.iter().all(|c| chars.contains(&c.2)), "{:?} {}: new char", m, angle);
                // No lone cell.
                for &(x, y, _) in &r {
                    let near = r.iter().filter(|&&(a, b, _)| (a, b) != (x, y) && (a - x).abs() <= 1 && (b - y).abs() <= 1).count();
                    assert!(near > 0, "{:?} {}: lone cell at {},{}", m, angle, x, y);
                }
                // About the same size: no cell lost or doubled to speak of.
                let (n, k) = (b.len() as i32, r.len() as i32);
                assert!((k - n).abs() <= n / 4, "{:?} {}: {} cells from {}", m, angle, k, n);
                assert!(one_piece(&r), "{:?} {}: the part broke apart", m, angle);
            }
        }
    }

    #[test]
    fn cleanedge_makes_no_new_char_at_any_angle() {
        let b = blade();
        let chars: HashSet<char> = b.iter().map(|c| c.2).collect();
        for a in (0..360).step_by(5) {
            let r = rotate_raw(&b, (5.0, 2.5), a as f64, Method::CleanEdge);
            assert!(r.iter().all(|c| chars.contains(&c.2)), "{}: new char", a);
        }
    }

    #[test]
    fn cleanedge_keeps_a_thin_diagonal_line_joined() {
        // A 1-pixel line, 12 long, turned to many angles: one 8-connected piece every time, with
        // no cell dropped by the clean-up (the method itself makes none lone).
        let line: Vec<Cell> = (0..12).map(|x| (x, 0, 'l')).collect();
        for a in [15.0, 22.5, 30.0, 45.0, 60.0, 75.0, 110.0, 135.0, 160.0] {
            let raw = rotate_raw(&line, (0.5, 0.5), a, Method::CleanEdge);
            assert!(one_piece(&raw), "{}: the line broke", a);
            assert_eq!(sorted(clean(raw.clone())), sorted(raw.clone()), "{}: lone cells", a);
            // At least one cell per pixel the line spans along its longer axis.
            let t = (a as f64).to_radians();
            let span = (11.0 * t.cos().abs().max(t.sin().abs())).floor() as usize + 1;
            assert!(raw.len() >= span, "{}: only {} cells for {}", a, raw.len(), span);
        }
    }

    #[test]
    fn cleanedge_keeps_a_two_pixel_blade_two_wide() {
        let b = long_blade(14);
        for a in [30.0, 45.0, 60.0, 135.0, -45.0] {
            let r = rotate_with(&b, (5.0, 0.5), a, Method::CleanEdge);
            let w = min_width(&r, 's');
            assert!(w >= 2, "{}: the blade is {} wide", a, w);
            assert!(one_piece(&r));
        }
    }

    #[test]
    fn scale2x_rounds_a_diagonal() {
        // A 2x2 checker corner: the empty corner between two agreeing neighbours is filled.
        let g = vec!['a', 'a', 'a', EMPTY];
        let s = scale2x(&g, 2, 2);
        assert_eq!(s[3 * 4 + 3], EMPTY);
        assert_eq!(s[2 * 4 + 2], 'a');
    }

    fn show(r: &[Cell]) -> String {
        let (x0, x1) = (r.iter().map(|c| c.0).min().unwrap(), r.iter().map(|c| c.0).max().unwrap());
        let (y0, y1) = (r.iter().map(|c| c.1).min().unwrap(), r.iter().map(|c| c.1).max().unwrap());
        let at: HashMap<(i32, i32), char> = r.iter().map(|c| ((c.0, c.1), c.2)).collect();
        (y0..=y1).map(|y| (x0..=x1).map(|x| *at.get(&(x, y)).unwrap_or(&'.')).collect::<String>() + "\n").collect()
    }

    #[test]
    #[ignore]
    fn show_45() {
        let b = long_blade(14);
        for m in BOTH {
            println!("{:?}\n{}", m, show(&rotate_raw(&b, (5.0, 0.5), 45.0, m)));
        }
    }

    /// The knight's greatsword cells (s blade, g guard, q grip) from examples/vults/knight.char.
    fn knight_sword() -> Vec<Cell> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/vults");
        let text = std::fs::read_to_string(dir.join("knight.char")).unwrap();
        let load = |p: &str| std::fs::read_to_string(dir.join(p)).map_err(|e| e.to_string());
        let s = crate::sprite::format::parse(&text, &load).unwrap();
        let g = s.grid(None).unwrap();
        (0..g.cells.len())
            .filter_map(|i| {
                let (x, y, c) = ((i % g.w) as i32, (i / g.w) as i32, g.cells[i]);
                ("sgq".contains(c) && (16..=35).contains(&y) && (12..=17).contains(&x)).then_some((x, y, c))
            })
            .collect()
    }

    /// Measurements for the comparison of methods (run with --nocapture --ignored).
    #[test]
    #[ignore]
    fn report_rotation_measures() {
        for (name, b, pivot) in [("blade", long_blade(14), (5.0, 0.5)), ("knight sword", knight_sword(), (15.0, 20.5))] {
        let drawn: HashMap<char, usize> = b.iter().fold(HashMap::new(), |mut h, c| {
            *h.entry(c.2).or_insert(0) += 1;
            h
        });
        println!("{}: drawn {:?}", name, drawn);
        for m in BOTH {
            for a in [15.0, 30.0, 45.0, 60.0, 75.0] {
                let raw = rotate_raw(&b, pivot, a, m);
                let r = rotate_with(&b, pivot, a, m);
                let counts: HashMap<char, usize> = r.iter().fold(HashMap::new(), |mut h, c| {
                    *h.entry(c.2).or_insert(0) += 1;
                    h
                });
                let mut cs: Vec<(char, usize)> = counts.into_iter().collect();
                cs.sort();
                println!(
                    "  {:?} {:>4}: blade width {} | strays (no side neighbour of its char) s {} g {} q {} | lone cells dropped by clean-up {} | one piece {} | cells {:?}",
                    m,
                    a,
                    min_width(&r, 's'),
                    strays(&raw, 's'),
                    strays(&raw, 'g'),
                    strays(&raw, 'q'),
                    raw.len() as i32 - clean(raw.clone()).iter().filter(|c| raw.contains(c)).count() as i32,
                    one_piece(&r),
                    cs
                );
            }
        }
        }
    }
}
