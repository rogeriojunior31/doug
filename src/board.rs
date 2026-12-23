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

pub const GROUND: Rgb = [0x26, 0x24, 0x2e];
const TEXT: Rgb = [0xb8, 0xb2, 0xc4];
const TITLE: Rgb = [0xff, 0xd8, 0x8a];
pub const MARK: Rgb = [0xff, 0x3d, 0xf2];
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

/// A frame of a contact sheet: its picture, how long it shows, its events and its hit-stop.
pub struct Shot<'a> {
    pub frame: &'a Frame,
    pub ms: f64,
    pub events: Vec<String>,
    pub stop: f64,
}

const EVENT: Rgb = [0xff, 0xd8, 0x4a];
const STOP: Rgb = [0xff, 0x4a, 0x4a];

/// Every clip on one sheet (`doug contact`): a row of frames a clip, all cut to the clip's one box
/// so what moves shows, each under its number and time in ms, over its events (yellow) and its
/// hit-stop (red, framed); the clip's title says its frames, its length and whether it loops.
pub fn contact(clips: &[(String, bool, Vec<Shot>, Option<(u32, u32, u32)>)], max_w: usize, scale: usize) -> Frame {
    let scale = scale.max(1);
    struct Spot {
        x: usize,
        y: usize,
    }
    // Each clip's frames on one box, a cell a frame; its words above and below.
    let boxes: Vec<(i32, i32, usize, usize)> = clips.iter().map(|c| cut(&c.2.iter().map(|s| s.frame).collect::<Vec<_>>())).collect();
    let words = |s: &Shot| (format!("{}", s.ms.round()), s.events.join(","), if s.stop > 0.0 { format!("stop {}", s.stop.round()) } else { String::new() });
    let mut spots: Vec<Spot> = Vec::new();
    let mut titles = Vec::new();
    let (mut y, mut w) = (GAP, 0);
    for (c, b) in clips.iter().zip(&boxes) {
        titles.push(y);
        y += LINE;
        let (mut x, mut tall) = (GAP, 0);
        for (k, s) in c.2.iter().enumerate() {
            let (a, e, t) = words(s);
            let cw = (b.2 * scale).max(wide(&format!("{} {}", k, a))).max(wide(&e)).max(wide(&t));
            if x > GAP && x + cw + GAP > max_w {
                y += tall + GAP;
                (x, tall) = (GAP, 0);
            }
            spots.push(Spot { x, y });
            x += cw + GAP;
            w = w.max(x);
            tall = tall.max(LINE + b.3 * scale + 2 * LINE);
        }
        y += tall + GAP;
    }
    let (w, h) = (w.max(GAP + clips.iter().map(|c| wide(&c.0) + wide("  000 frames 0000 ms loop  startup 00 active 00 recovery 000")).max().unwrap_or(0)) + GAP, y);
    let mut out = Frame { w, h, px: vec![Some(GROUND); w * h] };
    let mut at = spots.iter();
    for ((c, b), ty) in clips.iter().zip(&boxes).zip(titles) {
        let total: f64 = c.2.iter().map(|s| s.ms + s.stop).sum();
        let data = c.3.map_or(String::new(), |(a, b, r)| format!("  startup {} active {} recovery {}", a, b, r));
        write(&mut out, GAP, ty, &format!("{}  {} frames {} ms{}{}", c.0, c.2.len(), total.round(), if c.1 { " loop" } else { "" }, data), TITLE);
        for (k, s) in c.2.iter().enumerate() {
            let Some(p) = at.next() else { break };
            let (a, e, t) = words(s);
            write(&mut out, p.x, p.y, &format!("{} {}", k, a), TEXT);
            let top = p.y + LINE;
            for py in 0..b.3 {
                for px in 0..b.2 {
                    let (fx, fy) = (b.0 + px as i32, b.1 + py as i32);
                    if fx < 0 || fy < 0 || fx as usize >= s.frame.w || fy as usize >= s.frame.h {
                        continue;
                    }
                    if let Some(col) = s.frame.px[fy as usize * s.frame.w + fx as usize] {
                        fill(&mut out, p.x + px * scale, top + py * scale, scale, scale, col);
                    }
                }
            }
            // A frame round a hitting frame (red) or one with an event (yellow).
            let edge = if s.stop > 0.0 { Some(STOP) } else if !s.events.is_empty() { Some(EVENT) } else { None };
            if let Some(col) = edge {
                let (bw, bh) = (b.2 * scale, b.3 * scale);
                fill(&mut out, p.x, top, bw, 1, col);
                fill(&mut out, p.x, top + bh - 1, bw, 1, col);
                fill(&mut out, p.x, top, 1, bh, col);
                fill(&mut out, p.x + bw - 1, top, 1, bh, col);
            }
            let below = top + b.3 * scale + 3;
            write(&mut out, p.x, below, &e, EVENT);
            write(&mut out, p.x, below + LINE, &t, STOP);
        }
    }
    out
}

/// One large picture: where the drawing's corner is on it, and the part of it to show (left, top,
/// right, bottom, on the picture), outlined.
pub struct Close<'a> {
    pub label: String,
    pub frame: &'a Frame,
    pub corner: (i32, i32),
    pub part: Option<(i32, i32, i32, i32)>,
}

/// Large pictures with a ruler on two sides, in the drawing's pixels, as large as fits a square of
/// `side` (`top` times at most, never under 1).
pub fn close(pics: &[Close], side: usize, top: usize) -> Frame {
    // Room for the ruler's numbers: four letters, one row.
    const LEFT: usize = 4 * 4 * DOT + 6;
    const HEAD: usize = LINE * 2;
    // Some of what is round a part is shown with it.
    const ROUND: i32 = 4;
    let one = cut(&pics.iter().map(|p| p.frame).collect::<Vec<_>>());
    let boxes: Vec<_> = pics.iter().map(|p| p.part.map_or(one, |a| (a.0 - ROUND, a.1 - ROUND, (a.2 - a.0 + 1 + 2 * ROUND) as usize, (a.3 - a.1 + 1 + 2 * ROUND) as usize))).collect();
    let (bw, bh) = boxes.iter().fold((1, 1), |m, b| (m.0.max(b.2), m.1.max(b.3)));
    let label = pics.iter().map(|p| wide(&p.label)).max().unwrap_or(0);
    let cell = |k: usize| (LEFT + (bw * k).max(label) + GAP, HEAD + bh * k + GAP);
    let rows = |cols: usize| pics.len().div_ceil(cols);
    let fits = |k: usize, cols: usize| cell(k).0 * cols + GAP <= side && cell(k).1 * rows(cols) + GAP <= side;
    let (k, cols) = (1..=top.max(1)).rev().find_map(|k| (1..=pics.len()).rev().find(|&c| fits(k, c)).map(|c| (k, c))).unwrap_or((1, 1));
    let (cw, ch) = cell(k);
    let (w, h) = (cw * cols + GAP, ch * rows(cols) + GAP);
    let mut out = Frame { w, h, px: vec![Some(GROUND); w * h] };
    const RULE: Rgb = [0x3a, 0x37, 0x46];
    for (i, (p, b)) in pics.iter().zip(&boxes).enumerate() {
        let (x0, y0) = (GAP + (i % cols) * cw, GAP + (i / cols) * ch);
        write(&mut out, x0 + LEFT, y0, &p.label, TITLE);
        let (x0, y0) = (x0 + LEFT, y0 + HEAD);
        // Lines each 10 pixels, under the picture; a number where there is room for it.
        let step = if 10 * k >= wide("-100") { 10 } else { 20 };
        for px in 0..b.2 {
            let n = b.0 + px as i32 - p.corner.0;
            if n % 10 == 0 {
                fill(&mut out, x0 + px * k, y0, 1, b.3 * k, RULE);
            }
            if n % step == 0 {
                write(&mut out, x0 + px * k, y0 - LINE + 3, &n.to_string(), TEXT);
            }
        }
        for py in 0..b.3 {
            let n = b.1 + py as i32 - p.corner.1;
            if n % 10 == 0 {
                fill(&mut out, x0, y0 + py * k, b.2 * k, 1, RULE);
                let t = n.to_string();
                write(&mut out, (x0 - 6).saturating_sub(wide(&t)), y0 + py * k, &t, TEXT);
            }
        }
        for py in 0..b.3 {
            for px in 0..b.2 {
                let (fx, fy) = (b.0 + px as i32, b.1 + py as i32);
                if fx >= 0 && fy >= 0 && (fx as usize) < p.frame.w && (fy as usize) < p.frame.h {
                    if let Some(c) = p.frame.px[fy as usize * p.frame.w + fx as usize] {
                        fill(&mut out, x0 + px * k, y0 + py * k, k, k, c);
                    }
                }
            }
        }
        if p.part.is_some() {
            let (x, y) = (x0 + ROUND as usize * k, y0 + ROUND as usize * k);
            let (w, h) = ((b.2 - 2 * ROUND as usize) * k, (b.3 - 2 * ROUND as usize) * k);
            fill(&mut out, x - 2, y - 2, w + 4, 2, MARK);
            fill(&mut out, x - 2, y + h, w + 4, 2, MARK);
            fill(&mut out, x - 2, y, 2, h, MARK);
            fill(&mut out, x + w, y, 2, h, MARK);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_contact_sheet_frames_hits_and_events_and_titles_each_clip() {
        let f = Frame { w: 2, h: 2, px: vec![Some([9, 9, 9]); 4] };
        let shot = |ms: f64, ev: &[&str], stop: f64| Shot { frame: &f, ms, events: ev.iter().map(|e| e.to_string()).collect(), stop };
        let sheet = contact(&[("light".into(), false, vec![shot(30.0, &[], 0.0), shot(40.0, &["hit1"], 90.0), shot(50.0, &["step"], 0.0)], Some((2, 2, 3)))], 2000, 4);
        let has = |c: Rgb| sheet.px.iter().any(|p| *p == Some(c));
        assert!(has(STOP) && has(EVENT) && has(TITLE) && has([9, 9, 9]));
        let one = contact(&[("idle".into(), true, vec![shot(100.0, &[], 0.0)], None)], 2000, 4);
        assert!(!one.px.iter().any(|p| *p == Some(STOP) || *p == Some(EVENT)), "nothing to mark, nothing marked");
    }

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
