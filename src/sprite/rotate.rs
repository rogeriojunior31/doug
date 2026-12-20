// Pixel-art rotation of a part of the region grid (RotSprite-style).
//
// Turning a pixel drawing by sampling the nearest pixel breaks its lines into stairs with holes and
// strays. RotSprite avoids that: enlarge the part 8 times with an edge-aware scaler (Scale2x three
// times, which rounds diagonals instead of blocking them), turn the big picture by nearest sample,
// and sample it back at each output pixel's centre. Since it runs on region chars, not colours, it
// can make no new colour: every output cell is one of the part's own chars, and the style shades
// the turned part like the rest of the body.
//
// Quarter turns (0, 90, 180, 270 degrees) are exact permutations of the cells. After a free turn,
// a lone cell with no neighbour is dropped and a one-cell hole closed by its neighbours, so the
// part stays one clean shape.

use super::grid::EMPTY;

/// A cell of a part: its position and its region char.
pub type Cell = (i32, i32, char);

/// The cells turned by `angle` degrees (clockwise on screen, y down) about `pivot`, given in pixel
/// corner coordinates: pixel (x, y) covers x..x+1, y..y+1, so (x + 0.5, y + 0.5) is its centre.
pub fn rotate(cells: &[Cell], pivot: (f64, f64), angle: f64) -> Vec<Cell> {
    if cells.is_empty() {
        return Vec::new();
    }
    let a = angle.rem_euclid(360.0);
    let quarter = (a / 90.0).round();
    if (a - quarter * 90.0).abs() < 1e-9 {
        return quarter_turn(cells, pivot, quarter as i32 % 4);
    }
    let out = rotsprite(cells, pivot, a);
    clean(out)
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
mod tests {
    use super::*;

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

    #[test]
    fn a_zero_turn_is_the_identity() {
        let b = blade();
        assert_eq!(sorted(rotate(&b, (5.0, 2.5), 0.0)), sorted(b.clone()));
        assert_eq!(sorted(rotate(&b, (5.0, 2.5), 360.0)), sorted(b));
    }

    #[test]
    fn a_quarter_turn_is_exact() {
        // About a cell centre: (x, y) goes to (px - (y - py), py + (x - px)) for 90 degrees.
        let b = blade();
        let got = sorted(rotate(&b, (4.5, 2.5), 90.0));
        let want = sorted(b.iter().map(|&(x, y, c)| (4 - (y - 2), 2 + (x - 4), c)).collect());
        assert_eq!(got, want);
        // Four quarter turns come back to the start; -90 undoes 90.
        let mut r = b.clone();
        for _ in 0..4 {
            r = rotate(&r, (4.5, 2.5), 90.0);
        }
        assert_eq!(sorted(r), sorted(b.clone()));
        assert_eq!(sorted(rotate(&rotate(&b, (4.5, 2.5), 90.0), (4.5, 2.5), -90.0)), sorted(b));
    }

    #[test]
    fn a_free_turn_keeps_the_part_clean() {
        let b = blade();
        let chars: std::collections::HashSet<char> = b.iter().map(|c| c.2).collect();
        for angle in [10.0, 30.0, 45.0, 60.0, 135.0, 200.0, -35.0] {
            let r = rotate(&b, (5.0, 2.5), angle);
            // No char the part does not have: rotation makes no new colour.
            assert!(r.iter().all(|c| chars.contains(&c.2)), "{}: new char", angle);
            // No lone cell.
            for &(x, y, _) in &r {
                let near = r.iter().filter(|&&(a, b, _)| (a, b) != (x, y) && (a - x).abs() <= 1 && (b - y).abs() <= 1).count();
                assert!(near > 0, "{}: lone cell at {},{}", angle, x, y);
            }
            // About the same size: no cell lost or doubled to speak of.
            let (n, m) = (b.len() as i32, r.len() as i32);
            assert!((m - n).abs() <= n / 4, "{}: {} cells from {}", angle, m, n);
            // One piece (8-connected).
            let mut seen = vec![r[0]];
            let mut k = 0;
            while k < seen.len() {
                let (x, y, _) = seen[k];
                for &c in &r {
                    if !seen.contains(&c) && (c.0 - x).abs() <= 1 && (c.1 - y).abs() <= 1 {
                        seen.push(c);
                    }
                }
                k += 1;
            }
            assert_eq!(seen.len(), r.len(), "{}: the part broke apart", angle);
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
}
