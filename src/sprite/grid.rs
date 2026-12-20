// Region grids: one char per pixel, '.' for empty.

use super::Mark;

pub const EMPTY: char = '.';

#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    pub w: usize,
    pub h: usize,
    pub cells: Vec<char>,
}

/// One drawing row's cells, as long as its tokens make it. A token is a run, `COUNT` then the
/// char (`5h`, `12.`), or one char alone; a longer token whose start is not a number is literal
/// chars, one per pixel (`..hhk` is `.`, `.`, `h`, `h`, `k`), so a row can be pasted as it looks.
pub fn runs(row: &str) -> Vec<char> {
    let mut out = Vec::new();
    for tok in row.split(' ').filter(|t| !t.is_empty()) {
        let ch = tok.chars().last().unwrap_or(EMPTY);
        let digits = &tok[..tok.len() - ch.len_utf8()];
        if digits.is_empty() {
            out.push(ch);
        } else if let Ok(n) = digits.parse::<usize>() {
            out.extend(std::iter::repeat(ch).take(n));
        } else {
            out.extend(tok.chars());
        }
    }
    out
}

/// One row (`"8. 5h k 2y"`, see `runs`) expanded to `w` chars.
pub fn expand(row: &str, w: usize) -> Vec<char> {
    let mut out = runs(row);
    out.resize(w, EMPTY);
    out
}

impl Grid {
    pub fn empty(w: usize, h: usize) -> Grid {
        Grid { w, h, cells: vec![EMPTY; w * h] }
    }

    /// The grid of a drawing, then its marks stroked over existing ink.
    pub fn from_rows(rows: &[String], w: usize, h: usize, marks: &[Mark]) -> Grid {
        let mut g = Grid::empty(w, h);
        for (y, row) in rows.iter().take(h).enumerate() {
            g.cells[y * w..(y + 1) * w].copy_from_slice(&expand(row, w));
        }
        for m in marks {
            g.stroke(m);
        }
        g
    }

    /// The char at (x, y); outside the grid is empty.
    pub fn at(&self, x: i32, y: i32) -> char {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            EMPTY
        } else {
            self.cells[y as usize * self.w + x as usize]
        }
    }

    fn put_over_ink(&mut self, x: i32, y: i32, ch: char) {
        if self.at(x, y) != EMPTY {
            self.cells[y as usize * self.w + x as usize] = ch;
        }
    }

    /// A 4-connected line: a diagonal step takes a corner pixel, so a fold is a stroke, not dots.
    pub fn stroke(&mut self, m: &Mark) {
        let n = (m.x1 - m.x0).abs().max((m.y1 - m.y0).abs());
        let (mut px, mut py) = (m.x0, m.y0);
        for i in 0..=n {
            let along = |a: i32, b: i32| if n == 0 { a } else { (a as f64 + ((b - a) * i) as f64 / n as f64 + 0.5).floor() as i32 };
            let (x, y) = (along(m.x0, m.x1), along(m.y0, m.y1));
            if i > 0 && x != px && y != py {
                self.put_over_ink(x, py, m.ch);
            }
            self.put_over_ink(x, y, m.ch);
            px = x;
            py = y;
        }
    }

    /// Connected masses (4-neighbours of the same char): each cell's mass id (-1 when empty) and
    /// each mass's box (x0, y0, x1, y1).
    pub fn masses(&self) -> (Vec<i32>, Vec<[i32; 4]>) {
        let (w, h) = (self.w, self.h);
        let mut comp = vec![-1i32; w * h];
        let mut boxes: Vec<[i32; 4]> = Vec::new();
        for y in 0..h {
            for x in 0..w {
                let ch = self.cells[y * w + x];
                if ch == EMPTY || comp[y * w + x] >= 0 {
                    continue;
                }
                let id = boxes.len() as i32;
                let mut b = [x as i32, y as i32, x as i32, y as i32];
                comp[y * w + x] = id;
                let mut stack = vec![(x as i32, y as i32)];
                while let Some((cx, cy)) = stack.pop() {
                    b = [b[0].min(cx), b[1].min(cy), b[2].max(cx), b[3].max(cy)];
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let (nx, ny) = (cx + dx, cy + dy);
                        if self.at(nx, ny) == ch && comp[ny as usize * w + nx as usize] < 0 {
                            comp[ny as usize * w + nx as usize] = id;
                            stack.push((nx, ny));
                        }
                    }
                }
                boxes.push(b);
            }
        }
        (comp, boxes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_expand_to_width() {
        assert_eq!(expand("2. 3h k", 8).iter().collect::<String>(), "..hhhk..");
        assert_eq!(expand("", 3).iter().collect::<String>(), "...");
        assert_eq!(expand("12a", 4).iter().collect::<String>(), "aaaa");
        // Literal tokens, one char per pixel, mixed with runs.
        assert_eq!(expand("..hhk 2y", 9).iter().collect::<String>(), "..hhkyy..");
        assert_eq!(expand("1# . 35 #a", 8).iter().collect::<String>(), "#.555#a.");
    }

    #[test]
    fn marks_only_cover_ink_and_stay_connected() {
        let rows: Vec<String> = ["3a", "3a", "3a"].iter().map(|s| s.to_string()).collect();
        let g = Grid::from_rows(&rows, 4, 3, &[Mark { x0: 0, y0: 0, x1: 3, y1: 2, ch: 'm' }]);
        let s: String = g.cells.iter().collect();
        assert_eq!(s, "mma.amm.aaa.");
    }
}
