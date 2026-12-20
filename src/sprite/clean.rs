// Clean-up of turned cells: what a pixel artist fixes by hand after rotating a part, done on the
// region grid before the style runs (so the outline is drawn again round the cleaned part).
//
// Only cells a free turn put there (a `turn`, or a bone turned live without an angle sheet) are
// touched, so an unturned drawing never changes. The `clean` style pass switches it on:
//
//   pass clean [perfect=1] [orphans=1] [notches=0]
//
// - notches (off by default: it also fills a drawn star's or crown's notches): an empty cell with
//   3 or 4 sides on one turned char is filled with it (a bite out of an edge, left by resampling);
// - perfect: the pixel-perfect rule on 1-pixel lines of a char: a cell joining one horizontal and
//   one vertical neighbour into an L, which the line does not need, is taken out;
// - orphans: a turned cell with no 8-neighbour of its own char takes its neighbours' char.

use super::grid::{Grid, EMPTY};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opts {
    pub notches: bool,
    pub perfect: bool,
    pub orphans: bool,
}

const N4: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// Cleans the cells `turned` marks (and the empty cells beside them), in place.
pub fn run(g: &mut Grid, turned: &mut [bool], o: Opts) {
    let (w, h) = (g.w as i32, g.h as i32);
    let at = |c: &[char], x: i32, y: i32| if x < 0 || y < 0 || x >= w || y >= h { EMPTY } else { c[(y * w + x) as usize] };
    let idx = |x: i32, y: i32| (y * w + x) as usize;
    if o.notches {
        let src = g.cells.clone();
        for y in 0..h {
            for x in 0..w {
                if src[idx(x, y)] != EMPTY {
                    continue;
                }
                let mut best: Option<(char, usize)> = None;
                for &(dx, dy) in &N4 {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= w || ny >= h || !turned[idx(nx, ny)] {
                        continue;
                    }
                    let c = src[idx(nx, ny)];
                    if c == EMPTY {
                        continue;
                    }
                    let n = N4.iter().filter(|&&(ex, ey)| {
                        let (mx, my) = (x + ex, y + ey);
                        mx >= 0 && my >= 0 && mx < w && my < h && src[idx(mx, my)] == c
                    }).count();
                    if n >= 3 && best.map_or(true, |b| n > b.1) {
                        best = Some((c, n));
                    }
                }
                if let Some((c, _)) = best {
                    g.cells[idx(x, y)] = c;
                    turned[idx(x, y)] = true;
                }
            }
        }
    }
    if o.perfect {
        let src = g.cells.clone();
        for y in 0..h {
            for x in 0..w {
                let i = idx(x, y);
                let c = src[i];
                if c == EMPTY || !turned[i] {
                    continue;
                }
                let same = |dx: i32, dy: i32| {
                    let (nx, ny) = (x + dx, y + dy);
                    nx >= 0 && ny >= 0 && nx < w && ny < h && src[idx(nx, ny)] == c
                };
                let hs: Vec<i32> = [-1, 1].into_iter().filter(|&d| same(d, 0)).collect();
                let vs: Vec<i32> = [-1, 1].into_iter().filter(|&d| same(0, d)).collect();
                if hs.len() != 1 || vs.len() != 1 || same(hs[0], vs[0]) {
                    continue;
                }
                // A 1-pixel line: no other cell of the char round it, but for the far corners of
                // its two arms.
                let others = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))).filter(|&(dx, dy)| (dx, dy) != (0, 0) && (dx, dy) != (hs[0], 0) && (dx, dy) != (0, vs[0]) && same(dx, dy)).count();
                if others > 0 {
                    continue;
                }
                // A square corner (both arms run straight on) stays.
                if same(2 * hs[0], 0) && same(0, 2 * vs[0]) {
                    continue;
                }
                // The arms must stay joined: they touch diagonally, so taking this cell out keeps
                // the line one 8-connected piece.
                let mut fill = EMPTY;
                let mut count = 0;
                for &(dx, dy) in &N4 {
                    let n = at(&src, x + dx, y + dy);
                    if n != c && n != EMPTY {
                        let k = N4.iter().filter(|&&(ex, ey)| at(&src, x + ex, y + ey) == n).count();
                        if k > count {
                            count = k;
                            fill = n;
                        }
                    }
                }
                g.cells[i] = fill;
            }
        }
    }
    if o.orphans {
        let src = g.cells.clone();
        for y in 0..h {
            for x in 0..w {
                let i = idx(x, y);
                let c = src[i];
                if c == EMPTY || !turned[i] {
                    continue;
                }
                let alone = (-1..=1).all(|dy| (-1..=1).all(|dx| (dx, dy) == (0, 0) || at(&src, x + dx, y + dy) != c));
                if !alone {
                    continue;
                }
                // The char most of its 4 neighbours have (empty when most are empty).
                let mut best = (EMPTY, 0usize);
                for &(dx, dy) in &N4 {
                    let n = at(&src, x + dx, y + dy);
                    let k = N4.iter().filter(|&&(ex, ey)| at(&src, x + ex, y + ey) == n).count();
                    if k > best.1 || (k == best.1 && best.0 == EMPTY) {
                        best = (n, k);
                    }
                }
                g.cells[i] = best.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(rows: &[&str]) -> Grid {
        Grid { w: rows[0].len(), h: rows.len(), cells: rows.concat().chars().collect() }
    }

    fn text(g: &Grid) -> String {
        g.cells.chunks(g.w).map(|r| r.iter().collect::<String>()).collect::<Vec<_>>().join("/")
    }

    const ALL: Opts = Opts { notches: true, perfect: true, orphans: true };

    #[test]
    fn a_doubled_corner_in_a_line_goes() {
        let mut g = grid(&["s....", ".s...", ".ss..", "...s."]);
        let mut t = vec![true; g.cells.len()];
        run(&mut g, &mut t, ALL);
        assert_eq!(text(&g), "s..../.s.../..s../...s.");
    }

    #[test]
    fn untouched_cells_never_change() {
        let mut g = grid(&["s....", ".s...", ".ss..", "...s.", "..x.."]);
        let mut t = vec![false; g.cells.len()];
        run(&mut g, &mut t, ALL);
        assert_eq!(text(&g), "s..../.s.../.ss../...s./..x..");
    }

    #[test]
    fn a_notch_fills_and_an_orphan_goes() {
        let mut g = grid(&["aaaa", "a.aa", "aaaa", "...b"]);
        let mut t = vec![true; g.cells.len()];
        run(&mut g, &mut t, ALL);
        assert_eq!(text(&g), "aaaa/aaaa/aaaa/....");
    }
}
