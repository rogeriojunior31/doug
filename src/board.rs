// A board: many pictures on one ground, enlarged alike, each under a small label, so one look
// shows a whole sprite (`doug make`).

use crate::sprite::{Frame, Rgb};

/// A labelled picture, with cells to mark.
pub struct Cell<'a> {
    pub label: String,
    pub frame: &'a Frame,
    pub marks: Vec<(i32, i32)>,
}

/// Pictures under one heading. With `still`, all are cut to one box, so what moves between them
/// shows; else each to its own.
pub struct Strip<'a> {
    pub title: String,
    pub cells: Vec<Cell<'a>>,
    pub still: bool,
}

const GROUND: Rgb = [0x26, 0x24, 0x2e];
const TEXT: Rgb = [0xb8, 0xb2, 0xc4];
const TITLE: Rgb = [0xff, 0xd8, 0x8a];
const MARK: Rgb = [0xff, 0x3d, 0xf2];
/// The size of a letter's dot, in pixels of the board.
const DOT: usize = 3;
const LINE: usize = 5 * DOT + 6;
const GAP: usize = 12;

/// The 3x5 letters: five rows of three dots, a digit a row (4 is the left dot, 1 the right).
fn glyph(c: char) -> [u8; 5] {
    let i = match c.to_ascii_uppercase() {
        c @ '0'..='9' => c as usize - '0' as usize,
        c @ 'A'..='Z' => 10 + c as usize - 'A' as usize,
        '-' => 36,
        '.' => 37,
        '_' => 38,
        ',' => 39,
        ':' => 40,
        _ => return [0; 5],
    };
    const DOTS: [&str; 41] = [
        "75557", "26227", "71747", "71717", "55711", "74717", "74757", "71111", "75757", "75717",
        "25755", "65656", "34443", "65556", "74647", "74644", "34553", "55755", "72227",
        "11152", "55655", "44447", "57755", "65555", "25552", "65644", "25563", "65655",
        "34216", "72222", "55557", "55552", "55775", "55255", "55222", "71247",
        "00700", "00002", "00007", "00024", "02020",
    ];
    let mut g = [0; 5];
    for (k, d) in DOTS[i].bytes().enumerate() {
        g[k] = d - b'0';
    }
    g
}

fn wide(text: &str) -> usize {
    text.chars().count() * 4 * DOT
}

fn write(out: &mut Frame, x: usize, y: usize, text: &str, colour: Rgb) {
    for (i, c) in text.chars().enumerate() {
        for (r, bits) in glyph(c).iter().enumerate() {
            for b in 0..3 {
                if bits & (4 >> b) != 0 {
                    fill(out, x + (i * 4 + b) * DOT, y + r * DOT, DOT, DOT, colour);
                }
            }
        }
    }
}

fn fill(out: &mut Frame, x: usize, y: usize, w: usize, h: usize, c: Rgb) {
    for yy in y..(y + h).min(out.h) {
        for xx in x..(x + w).min(out.w) {
            out.px[yy * out.w + xx] = Some(c);
        }
    }
}

/// The box of a frame's pixels, one empty pixel round it: x, y, width, height.
fn cut(frames: &[&Frame]) -> (i32, i32, usize, usize) {
    let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for f in frames {
        for j in (0..f.px.len()).filter(|&j| f.px[j].is_some()) {
            let (x, y) = ((j % f.w) as i32, (j / f.w) as i32);
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
        }
    }
    if x0 > x1 { (0, 0, 1, 1) } else { (x0 - 1, y0 - 1, (x1 - x0) as usize + 3, (y1 - y0) as usize + 3) }
}

/// Lays the strips out no wider than `max_w`, enlarged as far as fits `max_h` (`top` times at
/// most, never under 1).
pub fn board(strips: &[Strip], max_w: usize, max_h: usize, top: usize) -> Frame {
    let boxes: Vec<Vec<(i32, i32, usize, usize)>> = strips
        .iter()
        .map(|s| {
            let all: Vec<&Frame> = s.cells.iter().map(|c| c.frame).collect();
            let one = cut(&all);
            s.cells.iter().map(|c| if s.still { one } else { cut(&[c.frame]) }).collect()
        })
        .collect();
    // Where everything goes at a scale: each cell's corner, each title's height, the size.
    let lay = |scale: usize| {
        let (mut at, mut titles) = (Vec::new(), Vec::new());
        let (mut y, mut w) = (GAP, 0);
        for (s, bx) in strips.iter().zip(&boxes) {
            titles.push(y);
            w = w.max(GAP + wide(&s.title));
            y += LINE;
            let (mut x, mut tall) = (GAP, 0);
            for (c, b) in s.cells.iter().zip(bx) {
                let cw = (b.2 * scale).max(wide(&c.label));
                if x > GAP && x + cw + GAP > max_w {
                    y += tall + GAP;
                    (x, tall) = (GAP, 0);
                }
                at.push((x, y));
                x += cw + GAP;
                w = w.max(x);
                tall = tall.max(LINE + b.3 * scale);
            }
            y += tall + GAP;
        }
        (at, titles, w + GAP, y)
    };
    let scale = (1..=top.max(1)).rev().find(|&k| { let l = lay(k); l.2 <= max_w + GAP && l.3 <= max_h }).unwrap_or(1);
    let (at, titles, w, h) = lay(scale);
    let mut out = Frame { w, h, px: vec![Some(GROUND); w * h] };
    let mut spots = at.into_iter();
    for ((s, bx), ty) in strips.iter().zip(&boxes).zip(titles) {
        write(&mut out, GAP, ty, &s.title, TITLE);
        for (c, b) in s.cells.iter().zip(bx) {
            let Some((x, y)) = spots.next() else { break };
            write(&mut out, x, y, &c.label, TEXT);
            let y = y + LINE;
            for py in 0..b.3 {
                for px in 0..b.2 {
                    let (fx, fy) = (b.0 + px as i32, b.1 + py as i32);
                    if fx < 0 || fy < 0 || fx as usize >= c.frame.w || fy as usize >= c.frame.h {
                        continue;
                    }
                    if let Some(col) = c.frame.px[fy as usize * c.frame.w + fx as usize] {
                        fill(&mut out, x + px * scale, y + py * scale, scale, scale, col);
                    }
                }
            }
            // A thin frame round each marked cell, the cell itself left to see.
            for &(mx, my) in &c.marks {
                let (px, py) = (mx - b.0, my - b.1);
                if px < 0 || py < 0 || px as usize >= b.2 || py as usize >= b.3 {
                    continue;
                }
                let (x, y) = (x + px as usize * scale, y + py as usize * scale);
                fill(&mut out, x, y, scale, 1, MARK);
                fill(&mut out, x, y + scale - 1, scale, 1, MARK);
                fill(&mut out, x, y, 1, scale, MARK);
                fill(&mut out, x + scale - 1, y, 1, scale, MARK);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_board_fits_its_limits_and_keeps_the_pixels() {
        let red = Frame { w: 10, h: 10, px: vec![Some([255, 0, 0]); 100] };
        let cell = |i: usize| Cell { label: i.to_string(), frame: &red, marks: vec![(0, 0)] };
        let strips = [Strip { title: "RED".into(), cells: (0..20).map(cell).collect(), still: true }];
        let b = board(&strips, 400, 400, 8);
        assert!(b.w <= 400 + GAP && b.h <= 400, "{}x{}", b.w, b.h);
        let n = |c: Rgb| b.px.iter().filter(|p| **p == Some(c)).count();
        assert!(n(MARK) > 0 && (n([255, 0, 0]) + n(MARK)) % 2000 == 0, "20 whole pictures at one scale");
    }

    #[test]
    fn every_letter_has_dots() {
        for c in ('0'..='9').chain('A'..='Z').chain("-._,:".chars()) {
            assert!(glyph(c).iter().any(|r| *r != 0) && glyph(c).iter().all(|r| *r < 8), "{}", c);
        }
        assert_eq!(glyph(' '), [0; 5]);
        assert_eq!(glyph('L'), [4, 4, 4, 4, 7]);
        assert_eq!(glyph('Z'), [7, 1, 2, 4, 7]);
    }
}
