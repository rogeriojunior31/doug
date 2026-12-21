// Upscale: MMPX, a pixel-art-aware 2x scaler (Morgan McGuire and Mara Gagiu, "MMPX Style-Preserving
// Pixel-Art Magnification", Journal of Graphics Techniques, 2021; the authors' reference is MIT
// licensed). Each source pixel E becomes four output pixels J K / L M, each one of E's neighbours'
// colours: the rules match 1:1 and 2:1 slopes and line crossings in the 5x5 cells round E and round
// the stairs off, so a 1-pixel diagonal comes out an even band moving a pixel a row (not a stair of 2x2 blocks)
// and no colour is ever added. Empty
// pixels take part as one more colour, the lightest (a figure's edge is smoothed into its
// surroundings, never eaten by them).
//
//   . . P . .
//   . A B C .
//   Q D E F R
//   . G H I .
//   . . S . .

use super::{Frame, Rgb};

type Px = Option<Rgb>;

fn luma(p: Px) -> u32 {
    match p {
        Some(c) => c[0] as u32 * 2 + c[1] as u32 * 5 + c[2] as u32,
        None => u32::MAX,
    }
}

/// `f` at 2x with MMPX.
pub fn mmpx(f: &Frame) -> Frame {
    let (w, h) = (f.w as i32, f.h as i32);
    let src = |x: i32, y: i32| -> Px { f.px[(y.clamp(0, h - 1) * w + x.clamp(0, w - 1)) as usize] };
    let all2 = |e: Px, a: Px, b: Px| e == a && e == b;
    let all3 = |e: Px, a: Px, b: Px, c: Px| e == a && e == b && e == c;
    let all4 = |e: Px, a: Px, b: Px, c: Px, d: Px| e == a && e == b && e == c && e == d;
    let any3 = |e: Px, a: Px, b: Px, c: Px| e == a || e == b || e == c;
    let none2 = |e: Px, a: Px, b: Px| e != a && e != b;
    let none4 = |e: Px, a: Px, b: Px, c: Px, d: Px| e != a && e != b && e != c && e != d;
    let (ow, oh) = (f.w * 2, f.h * 2);
    let mut px = vec![None; ow * oh];
    for y in 0..h {
        for x in 0..w {
            let (a, b, c) = (src(x - 1, y - 1), src(x, y - 1), src(x + 1, y - 1));
            let (d, e, ff) = (src(x - 1, y), src(x, y), src(x + 1, y));
            let (g, hh, i) = (src(x - 1, y + 1), src(x, y + 1), src(x + 1, y + 1));
            let (mut j, mut k, mut l, mut m) = (e, e, e, e);
            if a != e || b != e || c != e || d != e || ff != e || g != e || hh != e || i != e {
                let (p, s) = (src(x, y - 2), src(x, y + 2));
                let (q, r) = (src(x - 2, y), src(x + 2, y));
                let (bl, dl, el, fl, hl) = (luma(b), luma(d), luma(e), luma(ff), luma(hh));
                // 1:1 slopes.
                if d == b && d != hh && d != ff && (el >= dl || e == a) && any3(e, a, c, g) && (el < dl || a != d || e != p || e != q) {
                    j = d;
                }
                if b == ff && b != d && b != hh && (el >= bl || e == c) && any3(e, a, c, i) && (el < bl || c != b || e != p || e != r) {
                    k = b;
                }
                if hh == d && hh != ff && hh != b && (el >= hl || e == g) && any3(e, a, g, i) && (el < hl || g != hh || e != s || e != q) {
                    l = hh;
                }
                if ff == hh && ff != b && ff != d && (el >= fl || e == i) && any3(e, c, g, i) && (el < fl || i != hh || e != r || e != s) {
                    m = ff;
                }
                // Crossings: a line meeting a line, or a dot on a line.
                if e != ff && all4(e, c, i, d, q) && all2(ff, b, hh) && ff != src(x + 3, y) {
                    k = ff;
                    m = ff;
                }
                if e != d && all4(e, a, g, ff, r) && all2(d, b, hh) && d != src(x - 3, y) {
                    j = d;
                    l = d;
                }
                if e != hh && all4(e, g, i, b, p) && all2(hh, d, ff) && hh != src(x, y + 3) {
                    l = hh;
                    m = hh;
                }
                if e != b && all4(e, a, c, hh, s) && all2(b, d, ff) && b != src(x, y - 3) {
                    j = b;
                    k = b;
                }
                if bl < el && all4(e, g, hh, i, s) && none4(e, a, d, c, ff) {
                    j = b;
                    k = b;
                }
                if hl < el && all4(e, a, b, c, p) && none4(e, d, g, i, ff) {
                    l = hh;
                    m = hh;
                }
                if fl < el && all4(e, a, d, g, q) && none4(e, b, c, i, hh) {
                    k = ff;
                    m = ff;
                }
                if dl < el && all4(e, c, ff, i, r) && none4(e, b, a, g, hh) {
                    j = d;
                    l = d;
                }
                // 2:1 slopes.
                if hh != b {
                    if hh != a && hh != e && hh != c {
                        if all3(hh, g, ff, r) && none2(hh, d, src(x + 2, y - 1)) {
                            l = m;
                        }
                        if all3(hh, i, d, q) && none2(hh, ff, src(x - 2, y - 1)) {
                            m = l;
                        }
                    }
                    if b != i && b != g && b != e {
                        if all3(b, a, ff, r) && none2(b, d, src(x + 2, y + 1)) {
                            j = k;
                        }
                        if all3(b, c, d, q) && none2(b, ff, src(x - 2, y + 1)) {
                            k = j;
                        }
                    }
                }
                if ff != d {
                    if d != i && d != e && d != c {
                        if all3(d, a, hh, s) && none2(d, b, src(x + 1, y + 2)) {
                            j = l;
                        }
                        if all3(d, g, b, p) && none2(d, hh, src(x + 1, y - 2)) {
                            l = j;
                        }
                    }
                    if ff != e && ff != a && ff != g {
                        if all3(ff, c, hh, s) && none2(ff, b, src(x - 1, y + 2)) {
                            k = m;
                        }
                        if all3(ff, i, b, p) && none2(ff, hh, src(x - 1, y - 2)) {
                            m = k;
                        }
                    }
                }
            }
            let (ox, oy) = (x as usize * 2, y as usize * 2);
            px[oy * ow + ox] = j;
            px[oy * ow + ox + 1] = k;
            px[(oy + 1) * ow + ox] = l;
            px[(oy + 1) * ow + ox + 1] = m;
        }
    }
    Frame { w: ow, h: oh, px }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    const K: Rgb = [20, 20, 30];
    const W: Rgb = [230, 230, 220];

    fn frame(rows: &[&str]) -> Frame {
        let w = rows[0].len();
        let px = rows.concat().chars().map(|c| match c { 'k' => Some(K), 'w' => Some(W), _ => None }).collect();
        Frame { w, h: rows.len(), px }
    }

    #[test]
    fn a_diagonal_line_moves_one_pixel_a_row_instead_of_two() {
        let f = frame(&["k.....", ".k....", "..k...", "...k..", "....k.", ".....k"]);
        let g = mmpx(&f);
        // Nearest-pixel 2x moves a 45-degree line two pixels every two rows (a stair of 2x2
        // blocks); MMPX moves it one pixel every row, an even band of three as the source line's
        // corners fill in: a straight diagonal, no stair.
        let mut last = None;
        for y in 2..10 {
            let row: Vec<usize> = (0..g.w).filter(|&x| g.px[y * g.w + x] == Some(K)).collect();
            assert!(row.len() == 3 && row[2] == row[0] + 2, "row {}: {:?}", y, row);
            if let Some(l) = last {
                assert_eq!(row[0], l + 1, "row {}", y);
            }
            last = Some(row[0]);
        }
    }

    #[test]
    fn no_colour_is_added_and_flat_areas_just_double() {
        let f = frame(&["wwwkk", "wwkkk", "wkkk.", "kkk..", "kk..."]);
        let g = mmpx(&f);
        let before: HashSet<Option<Rgb>> = f.px.iter().copied().collect();
        let after: HashSet<Option<Rgb>> = g.px.iter().copied().collect();
        assert!(after.is_subset(&before));
        let flat = frame(&["www", "www", "www"]);
        assert!(mmpx(&flat).px.iter().all(|&p| p == Some(W)));
    }
}
