// Aseprite-compatible spritesheet JSON: one PNG holding every frame, and a JSON file in the shape
// Aseprite's "Export Sprite Sheet" writes in its array mode (`frames` with each frame's rectangle
// and duration, `meta.frameTags` with each clip's frame range), which game engines and importers
// read. Each clip is one row of the PNG; every cell has one size, the box that holds every clip's
// canvas lined up on the drawing's top-left, so frames of different clips stay aligned.
// `meta.slices` has the slice `drawing`, the drawing's own box within a cell, and for a model a
// second one, `ground`, the same box with the ground between the feet as its pivot.
//
// Trimmed (`export_trimmed`), each frame is cut to the box of its pixels and a picture that
// repeats (a hold, a hit-stop) is kept once; the pieces are packed on shelves, and each frame says
// where its piece sits in the cell (`trimmed`, `spriteSourceSize`, `sourceSize`), as Aseprite
// writes a trimmed, packed sheet.

use super::appsheet::Rendered;
use super::json::{self, Json};

/// The sheet's pixels (RGBA, `w * h`) and its JSON; `image` is the PNG's file name for `meta.image`.
#[cfg(test)]
pub fn export(name: &str, w: usize, h: usize, clips: &[Rendered], image: &str, version: &str) -> (usize, usize, Vec<u8>, String) {
    export_from(name, w, h, clips, clips, image, version, false, 0)
}

/// As `export`, each frame cut to its pixels and each repeated picture kept once, packed.
#[cfg(test)]
pub fn export_trimmed(name: &str, w: usize, h: usize, clips: &[Rendered], image: &str, version: &str) -> (usize, usize, Vec<u8>, String) {
    export_from(name, w, h, clips, clips, image, version, true, 0)
}

/// A frame's piece of a trimmed sheet: where it is on the sheet, its size, and where it sits in
/// the cell.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Piece {
    at: (usize, usize),
    size: (usize, usize),
    off: (usize, usize),
}

/// Lays out a trimmed sheet: each frame's box of pixels in its cell (an empty frame: one clear
/// pixel), the same picture once, packed on shelves tallest first, about as wide as tall. Returns
/// the sheet's size, each frame's piece in order, and for each piece the frame that draws it.
fn pack(cells: &[(usize, usize, &crate::sprite::Frame)]) -> ((usize, usize), Vec<Piece>, Vec<Option<usize>>) {
    use std::collections::HashMap;
    // Each frame's box within its own canvas, and its picture.
    let mut boxes = Vec::new();
    let mut same: HashMap<(usize, usize, Vec<Option<[u8; 3]>>), usize> = HashMap::new();
    let mut first: Vec<usize> = Vec::new(); // per frame: the frame whose picture it shows
    for (i, (dx, dy, f)) in cells.iter().enumerate() {
        let (mut l, mut t, mut r, mut b) = (usize::MAX, usize::MAX, 0, 0);
        for y in 0..f.h {
            for x in 0..f.w {
                if f.px[y * f.w + x].is_some() {
                    (l, t, r, b) = (l.min(x), t.min(y), r.max(x + 1), b.max(y + 1));
                }
            }
        }
        let (off, size) = if l == usize::MAX { ((0, 0), (1, 1)) } else { ((dx + l, dy + t), (r - l, b - t)) };
        let pic: Vec<Option<[u8; 3]>> = if l == usize::MAX { Vec::new() } else { (t..b).flat_map(|y| (l..r).map(move |x| (x, y))).map(|(x, y)| f.px[y * f.w + x]).collect() };
        let k = *same.entry((size.0, size.1, pic)).or_insert(i);
        first.push(k);
        boxes.push((off, size));
    }
    // Shelves: the distinct pictures, tallest first, rows as wide as the square of their area.
    let mut own: Vec<usize> = (0..cells.len()).filter(|&i| first[i] == i).collect();
    let area: usize = own.iter().map(|&i| boxes[i].1 .0 * boxes[i].1 .1).sum();
    let widest = own.iter().map(|&i| boxes[i].1 .0).max().unwrap_or(1);
    let width = widest.max((area as f64 * 1.1).sqrt().ceil() as usize);
    own.sort_by(|&a, &b| boxes[b].1 .1.cmp(&boxes[a].1 .1).then(a.cmp(&b)));
    let mut at = vec![(0, 0); cells.len()];
    let (mut x, mut y, mut shelf, mut sw) = (0, 0, 0, 0);
    for &i in &own {
        let (w, h) = boxes[i].1;
        if x + w > width {
            (x, y, shelf) = (0, y + shelf, 0);
        }
        at[i] = (x, y);
        x += w;
        shelf = shelf.max(h);
        sw = sw.max(x);
    }
    let sh = y + shelf;
    let pieces = (0..cells.len()).map(|i| Piece { at: at[first[i]], size: boxes[i].1, off: boxes[i].0 }).collect();
    let draws = (0..cells.len()).map(|i| (first[i] == i).then_some(i)).collect();
    ((sw.max(1), sh.max(1)), pieces, draws)
}

/// Where each frame of a sheet goes: the cell (every canvas placed by its origin), and trimmed,
/// each frame's packed piece. Laid out once, it places any sheet of the same frames (normals,
/// masks, effects) without packing again.
pub struct Plan {
    x0: i32,
    y0: i32,
    cw: usize,
    ch: usize,
    size: (usize, usize),
    packed: Option<(Vec<Piece>, Vec<Option<usize>>)>,
    /// Times kept to the thousandth (`--ticks`), not rounded to whole milliseconds.
    pub exact: bool,
    /// Where the ground between the feet is on the drawing (a model's `foot=`), written as the
    /// `ground` slice's pivot so a game stands the character on it.
    pub ground: Option<(f64, f64)>,
}

/// The plan of a sheet of `clips`, packed by the pictures of `like` when trimmed.
pub fn plan(w: usize, h: usize, clips: &[Rendered], like: &[Rendered], trim: bool) -> Plan {
    let (mut x0, mut y0, mut x1, mut y1) = (0i32, 0i32, w as i32, h as i32);
    for c in clips {
        if let Some((_, f)) = c.frames.first() {
            x0 = x0.min(-c.origin.0);
            y0 = y0.min(-c.origin.1);
            x1 = x1.max(f.w as i32 - c.origin.0);
            y1 = y1.max(f.h as i32 - c.origin.1);
        }
    }
    let (cw, ch) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let cols = clips.iter().map(|c| c.frames.len()).max().unwrap_or(0).max(1);
    let mut size = (cw * cols, ch * clips.len().max(1));
    let packed = trim.then(|| {
        let cells: Vec<(usize, usize, &crate::sprite::Frame)> = like.iter().flat_map(|c| c.frames.iter().map(move |(_, f)| ((-c.origin.0 - x0) as usize, (-c.origin.1 - y0) as usize, f))).collect();
        let (wh, pieces, draws) = pack(&cells);
        size = wh;
        (pieces, draws)
    });
    Plan { x0, y0, cw, ch, size, packed, exact: false, ground: None }
}

/// The sheet's RGBA pixels, `clips` drawn where `plan` puts each frame: its width, height and
/// bytes (with room for a byte more a row, so `io::png_owned` writes the PNG without a copy).
pub fn pixels(plan: &Plan, clips: &[Rendered]) -> (usize, usize, Vec<u8>) {
    let (sw, sh) = plan.size;
    let mut px = Vec::with_capacity(sw * sh * 4 + sh);
    px.resize(sw * sh * 4, 0u8);
    let mut n = 0usize;
    for (row, c) in clips.iter().enumerate() {
        for (k, (_, f)) in c.frames.iter().enumerate() {
            let (dx, dy) = ((-c.origin.0 - plan.x0) as usize, (-c.origin.1 - plan.y0) as usize);
            // Where the cell's top-left falls on the sheet; trimmed, the piece's top-left less its
            // place in the cell, and drawn only by the first frame with that picture.
            let (ox, oy, draw) = match &plan.packed {
                None => ((k * plan.cw) as i64, (row * plan.ch) as i64, true),
                Some((pieces, draws)) => {
                    let p = pieces[n];
                    (p.at.0 as i64 - p.off.0 as i64, p.at.1 as i64 - p.off.1 as i64, draws[n].is_some())
                }
            };
            if draw {
                for y in 0..f.h {
                    for x in 0..f.w {
                        if let Some(rgb) = f.px[y * f.w + x] {
                            let o = (((oy + (dy + y) as i64) as usize) * sw + (ox + (dx + x) as i64) as usize) * 4;
                            px[o..o + 3].copy_from_slice(&rgb);
                            px[o + 3] = 255;
                        }
                    }
                }
            }
            n += 1;
        }
    }
    (sw, sh, px)
}

#[cfg(test)]
fn export_from(name: &str, w: usize, h: usize, clips: &[Rendered], like: &[Rendered], image: &str, version: &str, trim: bool, hull: usize) -> (usize, usize, Vec<u8>, String) {
    export_with(name, w, h, &plan(w, h, clips, like, trim), clips, image, version, hull)
}

/// The sheet of `clips` (its pixels, RGBA, and its JSON; `image` is the PNG's file name for
/// `meta.image`) on a plan made already (`plan`), so the sheets laid out with it (normals,
/// effects, masks) share one packing. `hull`: with hit areas, each joint's also as one convex
/// polygon of at most that many corners (`"hulls"`; 0 for none).
pub fn export_with(name: &str, w: usize, h: usize, plan: &Plan, clips: &[Rendered], image: &str, version: &str, hull: usize) -> (usize, usize, Vec<u8>, String) {
    let (sw, sh, px) = pixels(plan, clips);
    let (x0, y0, cw, ch) = (plan.x0, plan.y0, plan.cw, plan.ch);
    let packed = plan.packed.as_ref();
    let rect = |x: usize, y: usize, w: usize, h: usize| Json::Obj(vec![("x".into(), Json::Num(x as f64)), ("y".into(), Json::Num(y as f64)), ("w".into(), Json::Num(w as f64)), ("h".into(), Json::Num(h as f64))]);
    let size = |w: usize, h: usize| Json::Obj(vec![("w".into(), Json::Num(w as f64)), ("h".into(), Json::Num(h as f64))]);
    let (mut frames, mut tags) = (Vec::new(), Vec::new());
    let mut n = 0usize;
    for (row, c) in clips.iter().enumerate() {
        let from = n;
        for (k, (ms, _)) in c.frames.iter().enumerate() {
            // The canvas's top-left within the cell.
            let (dx, dy) = ((-c.origin.0 - x0) as usize, (-c.origin.1 - y0) as usize);
            let (frame, trimmed, source) = match packed {
                None => (rect(k * cw, row * ch, cw, ch), false, rect(0, 0, cw, ch)),
                Some((pieces, _)) => {
                    let p = pieces[n];
                    (rect(p.at.0, p.at.1, p.size.0, p.size.1), true, rect(p.off.0, p.off.1, p.size.0, p.size.1))
                }
            };
            let mut cell = vec![
                ("filename".into(), Json::Str(format!("{} {} {}", name, c.name, k))),
                ("frame".into(), frame),
                ("rotated".into(), Json::Bool(false)),
                ("trimmed".into(), Json::Bool(trimmed)),
                ("spriteSourceSize".into(), source),
                ("sourceSize".into(), size(cw, ch)),
                // Whole milliseconds, unless a time was put on a tick (`--ticks`): kept to the thousandth.
                ("duration".into(), Json::Num(if plan.exact { (ms * 1000.0).floor() / 1000.0 } else { ms.round() })),
            ];
            // Not Aseprite's: what happens in the game during this frame. Readers skip what they do not know.
            if let Some(e) = c.events.get(k).filter(|e| !e.is_empty()) {
                cell.push(("events".into(), Json::Arr(e.iter().map(|n| Json::Str(n.clone())).collect())));
            }
            // Nor this: named points (`--points`), in the cell as `spriteSourceSize` is, so a
            // trimmed frame's points need no other offset.
            if let Some(ps) = c.points.get(k).filter(|p| !p.is_empty()) {
                let at = |v: f64| Json::Num((v * 10.0).round() / 10.0);
                cell.push(("points".into(), Json::Obj(ps.iter().map(|(n, x, y)| (n.clone(), Json::Arr(vec![at(x + dx as f64), at(y + dy as f64)]))).collect())));
            }
            // Nor this: hit areas (`--areas`), capsules in the cell the same way.
            if let Some(a) = c.areas.get(k).filter(|a| !a.is_empty()) {
                let at = |v: f64| Json::Num((v * 10.0).round() / 10.0);
                let cap = |c: &[f64; 5]| Json::Arr(vec![at(c[0] + dx as f64), at(c[1] + dy as f64), at(c[2] + dx as f64), at(c[3] + dy as f64), at(c[4])]);
                cell.push(("areas".into(), Json::Obj(a.iter().map(|(n, caps)| (n.clone(), Json::Arr(caps.iter().map(cap).collect()))).collect())));
                // And each joint's as one convex polygon, for a game's hitbox.
                if hull >= 3 {
                    let corner = |p: &(f64, f64)| Json::Arr(vec![at(p.0 + dx as f64), at(p.1 + dy as f64)]);
                    cell.push(("hulls".into(), Json::Obj(a.iter().map(|(n, caps)| (n.clone(), Json::Arr(polygon(caps, hull).iter().map(corner).collect()))).collect())));
                }
            }
            // Nor this: hurt areas (`--hurt`), the body apart from the weapon, the same two ways.
            if let Some(a) = c.hurt.get(k).filter(|a| !a.is_empty()) {
                let at = |v: f64| Json::Num((v * 10.0).round() / 10.0);
                let cap = |c: &[f64; 5]| Json::Arr(vec![at(c[0] + dx as f64), at(c[1] + dy as f64), at(c[2] + dx as f64), at(c[3] + dy as f64), at(c[4])]);
                cell.push(("hurt".into(), Json::Obj(a.iter().map(|(n, caps)| (n.clone(), Json::Arr(caps.iter().map(cap).collect()))).collect())));
                if hull >= 3 {
                    let corner = |p: &(f64, f64)| Json::Arr(vec![at(p.0 + dx as f64), at(p.1 + dy as f64)]);
                    cell.push(("hurtHulls".into(), Json::Obj(a.iter().map(|(n, caps)| (n.clone(), Json::Arr(polygon(caps, hull).iter().map(corner).collect()))).collect())));
                }
            }
            // Not Aseprite's either: how long the game freezes on this frame when its blow lands.
            if let Some(&ms) = c.hitstop.get(k).filter(|ms| **ms > 0.0) {
                cell.push(("hitstop".into(), Json::Num(ms.round())));
            }
            frames.push(Json::Obj(cell));
            n += 1;
        }
        let mut tag = vec![
            ("name".into(), Json::Str(c.name.clone())),
            ("from".into(), Json::Num(from as f64)),
            ("to".into(), Json::Num(n.saturating_sub(1) as f64)),
            ("direction".into(), Json::Str("forward".into())),
        ];
        // A clip that does not loop plays once (Aseprite 1.3's `repeat`).
        if !c.looped {
            tag.push(("repeat".into(), Json::Str("1".into())));
        }
        tags.push(Json::Obj(tag));
    }
    let box_ = rect((-x0) as usize, (-y0) as usize, w, h);
    let mut slices = vec![Json::Obj(vec![
        ("name".into(), Json::Str("drawing".into())),
        ("color".into(), Json::Str("#0000ffff".into())),
        ("keys".into(), Json::Arr(vec![Json::Obj(vec![("frame".into(), Json::Num(0.0)), ("bounds".into(), box_.clone())])])),
    ])];
    // The ground between the feet, as a pivot in the drawing's box (Aseprite's slice pivot).
    if let Some((fx, fy)) = plan.ground {
        let pivot = Json::Obj(vec![("x".into(), Json::Num(fx)), ("y".into(), Json::Num(fy))]);
        slices.push(Json::Obj(vec![
            ("name".into(), Json::Str("ground".into())),
            ("color".into(), Json::Str("#00ff00ff".into())),
            ("keys".into(), Json::Arr(vec![Json::Obj(vec![("frame".into(), Json::Num(0.0)), ("bounds".into(), box_), ("pivot".into(), pivot)])])),
        ]));
    }
    let meta = Json::Obj(vec![
        ("app".into(), Json::Str("doug".into())),
        ("version".into(), Json::Str(version.into())),
        ("image".into(), Json::Str(image.into())),
        ("format".into(), Json::Str("RGBA8888".into())),
        ("size".into(), size(sw, sh)),
        ("scale".into(), Json::Str("1".into())),
        ("frameTags".into(), Json::Arr(tags)),
        ("layers".into(), Json::Arr(vec![Json::Obj(vec![("name".into(), Json::Str(name.into())), ("opacity".into(), Json::Num(255.0)), ("blendMode".into(), Json::Str("normal".into()))])])),
        ("slices".into(), Json::Arr(slices)),
    ]);
    let doc = Json::Obj(vec![("frames".into(), Json::Arr(frames)), ("meta".into(), meta)]);
    (sw, sh, px, json::write(&doc) + "\n")
}

/// The convex polygon round capsules `[x0, y0, x1, y1, r]`, at most `most` corners (3 or more):
/// the hull of each end's circle, then, till `most` are left, the side whose two neighbours,
/// carried on till they meet, add the least area is dropped. It only grows, so it holds all of
/// the capsules (a blade's tip too).
pub fn polygon(caps: &[[f64; 5]], most: usize) -> Vec<(f64, f64)> {
    let mut pts: Vec<(f64, f64)> = Vec::new();
    for c in caps {
        // The 16 corners of the polygon round each end's circle (not on it: it would cut in).
        let r = c[4] / (std::f64::consts::PI / 16.0).cos();
        for (x, y) in [(c[0], c[1]), (c[2], c[3])] {
            for k in 0..16 {
                let a = k as f64 * std::f64::consts::TAU / 16.0;
                pts.push((x + r * a.cos(), y + r * a.sin()));
            }
        }
    }
    pts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    pts.dedup();
    if pts.len() < 3 {
        return pts;
    }
    // Andrew's monotone chain.
    let cross = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let mut hull: Vec<(f64, f64)> = Vec::new();
    for pass in 0..2 {
        let start = hull.len();
        let it: Box<dyn Iterator<Item = &(f64, f64)>> = if pass == 0 { Box::new(pts.iter()) } else { Box::new(pts.iter().rev()) };
        for &p in it {
            while hull.len() >= start + 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0 {
                hull.pop();
            }
            hull.push(p);
        }
        hull.pop();
    }
    while hull.len() > most.max(3) {
        let n = hull.len();
        // Side k (from corner k to k+1): where the sides before and after it meet, and the area
        // that adds; None when they part (the turn there is half a turn or more).
        let meet = |k: usize| -> Option<((f64, f64), f64)> {
            let (a, b, c, d) = (hull[(k + n - 1) % n], hull[k], hull[(k + 1) % n], hull[(k + 2) % n]);
            let (r, s) = ((b.0 - a.0, b.1 - a.1), (c.0 - d.0, c.1 - d.1));
            let den = r.0 * s.1 - r.1 * s.0;
            if den.abs() < 1e-12 {
                return None;
            }
            let t = ((d.0 - a.0) * s.1 - (d.1 - a.1) * s.0) / den;
            let p = (a.0 + t * r.0, a.1 + t * r.1);
            let u = ((d.0 - a.0) * r.1 - (d.1 - a.1) * r.0) / den;
            (t >= 1.0 - 1e-9 && u >= 1.0 - 1e-9).then(|| (p, cross(b, p, c).abs() / 2.0))
        };
        let Some((k, (p, _))) = (0..n).filter_map(|k| meet(k).map(|m| (k, m))).min_by(|a, b| a.1 .1.total_cmp(&b.1 .1)) else { break };
        hull[k] = p;
        hull.remove((k + 1) % n);
    }
    hull
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprite::Frame;

    #[test]
    fn clips_are_rows_of_aligned_cells() {
        let r = Some([255, 0, 0]);
        // Clip a: a 2x1 canvas with the drawing at its origin; clip b: 3x1 with the drawing one right.
        let a = Rendered { name: "a".into(), looped: true, origin: (0, 0), frames: vec![(100.0, Frame { w: 2, h: 1, px: vec![r, None] }), (49.6, Frame { w: 2, h: 1, px: vec![None, r] })], events: vec![vec![], vec!["hit".into(), "step".into()]], hitstop: vec![], points: Vec::new(), areas: Vec::new(), hurt: Vec::new(), deep: Vec::new() };
        let b = Rendered { name: "b".into(), looped: false, origin: (1, 0), frames: vec![(80.0, Frame { w: 3, h: 1, px: vec![r, None, None] })], events: vec![], hitstop: vec![], points: Vec::new(), areas: Vec::new(), hurt: Vec::new(), deep: Vec::new() };
        let (w, h, px, j) = export("dot", 2, 1, &[a, b], "dot.png", "1.0");
        // The cell spans x -1..2: 3 wide; two columns, two rows.
        assert_eq!((w, h), (6, 2));
        let alpha: Vec<u8> = px.chunks(4).map(|p| p[3] / 255).collect();
        assert_eq!(alpha, vec![0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0]);
        let v = json::parse(&j).unwrap();
        let fr = v.get("frames").unwrap().as_arr().unwrap();
        assert_eq!(fr.len(), 3);
        assert_eq!(fr[1].get("duration").unwrap().as_f64(), Some(50.0));
        // A frame's events come with it; a frame without any has no such key.
        let ev: Vec<&str> = fr[1].get("events").unwrap().as_arr().unwrap().iter().filter_map(|e| e.as_str()).collect();
        assert_eq!(ev, ["hit", "step"]);
        assert!(fr[0].get("events").is_none() && fr[2].get("events").is_none());
        assert_eq!(fr[2].get("frame").unwrap().get("y").unwrap().as_f64(), Some(1.0));
        let tags = v.get("meta").unwrap().get("frameTags").unwrap().as_arr().unwrap();
        assert_eq!(tags[1].get("from").unwrap().as_f64(), Some(2.0));
        assert_eq!(tags[1].get("repeat").unwrap().as_str(), Some("1"));
    }

    #[test]
    fn a_sheet_laid_like_another_keeps_its_places_frame_for_frame() {
        let (r, g) = (Some([255, 0, 0]), Some([0, 255, 0]));
        let clip = |a, b| Rendered { name: "a".into(), looped: false, origin: (0, 0), frames: vec![(50.0, Frame { w: 2, h: 1, px: vec![a, None] }), (50.0, Frame { w: 2, h: 1, px: vec![b, None] })], events: vec![], hitstop: vec![], points: vec![], areas: vec![], hurt: Vec::new(), deep: vec![] };
        // Two pictures in colour, one in the normals: laid as the colours, each normal frame has
        // its own piece where its colour frame is.
        let (colour, normal) = (clip(r, g), clip(Some([128, 128, 255]), Some([128, 128, 255])));
        let (w1, h1, _, j1) = export_trimmed("a", 2, 1, std::slice::from_ref(&colour), "a.png", "1");
        let (w2, h2, px, _) = export_from("a", 2, 1, std::slice::from_ref(&normal), std::slice::from_ref(&colour), "a.png", "1", true, 0);
        assert_eq!((w1, h1), (w2, h2));
        let v = json::parse(&j1).unwrap();
        let fr = v.get("frames").unwrap().as_arr().unwrap();
        for f in fr {
            let at = f.get("frame").unwrap();
            let (x, y) = (at.get("x").unwrap().as_f64().unwrap() as usize, at.get("y").unwrap().as_f64().unwrap() as usize);
            assert_eq!(&px[(y * w2 + x) * 4..(y * w2 + x) * 4 + 4], &[128, 128, 255, 255]);
        }
    }

    #[test]
    fn a_trimmed_sheet_keeps_each_picture_once_and_says_where_it_sits() {
        let (r, g) = (Some([255, 0, 0]), Some([0, 255, 0]));
        // 4x3 canvases: a red pixel at 1,1; the same again (a hold); green 2x1 at 2,2; nothing.
        let mut one = Frame { w: 4, h: 3, px: vec![None; 12] };
        one.px[5] = r;
        let mut two = Frame { w: 4, h: 3, px: vec![None; 12] };
        (two.px[10], two.px[11]) = (g, g);
        let empty = Frame { w: 4, h: 3, px: vec![None; 12] };
        let a = Rendered { name: "a".into(), looped: true, origin: (0, 0), frames: vec![(50.0, one.clone()), (50.0, one), (50.0, two), (50.0, empty)], events: vec![], hitstop: vec![], points: Vec::new(), areas: Vec::new(), hurt: Vec::new(), deep: Vec::new() };
        let (w, h, px, j) = export_trimmed("dot", 4, 3, &[a], "dot.png", "1.0");
        let v = json::parse(&j).unwrap();
        let fr = v.get("frames").unwrap().as_arr().unwrap();
        let num = |f: &Json, k: &str, q: &str| f.get(k).unwrap().get(q).unwrap().as_f64().unwrap() as usize;
        // Every frame says it is trimmed, its cell stays 4x3, and its piece sits where it was drawn.
        assert!(fr.iter().all(|f| f.get("trimmed").unwrap().as_bool() == Some(true) && num(f, "sourceSize", "w") == 4));
        assert_eq!((num(&fr[0], "spriteSourceSize", "x"), num(&fr[0], "spriteSourceSize", "y"), num(&fr[0], "frame", "w")), (1, 1, 1));
        assert_eq!((num(&fr[2], "spriteSourceSize", "x"), num(&fr[2], "spriteSourceSize", "y"), num(&fr[2], "frame", "w")), (2, 2, 2));
        // The hold shows the same piece of the sheet.
        assert_eq!((num(&fr[1], "frame", "x"), num(&fr[1], "frame", "y")), (num(&fr[0], "frame", "x"), num(&fr[0], "frame", "y")));
        // Three pieces (red, green, the empty frame's clear pixel), on a sheet far smaller than 16x3.
        assert!(w * h <= 6, "{}x{}", w, h);
        let at = |f: &Json| (num(f, "frame", "y") * w + num(f, "frame", "x")) * 4;
        assert_eq!(&px[at(&fr[0])..at(&fr[0]) + 4], &[255, 0, 0, 255]);
        assert_eq!(&px[at(&fr[2])..at(&fr[2]) + 8], &[0, 255, 0, 255, 0, 255, 0, 255]);
        assert_eq!(px[at(&fr[3]) + 3], 0, "the empty frame's pixel is clear");
    }

    #[test]
    fn a_capsules_polygon_holds_it_in_few_corners() {
        // A blade from (0,0) to (10,0), 1 wide: a long box of 8 corners round it.
        let p = polygon(&[[0.0, 0.0, 10.0, 0.0, 1.0]], 8);
        assert_eq!(p.len(), 8);
        let xs = p.iter().map(|c| c.0);
        let (lo, hi) = (xs.clone().fold(f64::MAX, f64::min), xs.fold(f64::MIN, f64::max));
        assert!(lo <= -1.0 + 1e-9 && hi >= 11.0 - 1e-9 && lo > -1.6 && hi < 11.6, "{:?}", p);
        assert!(p.iter().all(|c| c.1.abs() <= 1.3), "{:?}", p);
        // Convex: every turn the same way.
        let n = p.len();
        let turns: Vec<bool> = (0..n).map(|i| {
            let (a, b, c) = (p[i], p[(i + 1) % n], p[(i + 2) % n]);
            (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0) > 0.0
        }).collect();
        assert!(turns.iter().all(|t| *t == turns[0]));
        // Every point of the capsule is inside.
        let inside = |q: (f64, f64)| (0..n).all(|i| {
            let (a, b) = (p[i], p[(i + 1) % n]);
            ((b.0 - a.0) * (q.1 - a.1) - (b.1 - a.1) * (q.0 - a.0)) * if turns[0] { 1.0 } else { -1.0 } >= -1e-9
        });
        for k in 0..64 {
            let a = k as f64 * std::f64::consts::TAU / 64.0;
            assert!(inside((10.0 + a.cos(), a.sin())) && inside((a.cos(), a.sin())), "{}", k);
        }
        assert!(polygon(&[[0.0, 0.0, 10.0, 0.0, 1.0]], 4).len() <= 4);
    }

    #[test]
    fn areas_are_written_in_the_cell() {
        let r = Some([255, 0, 0]);
        let f = Frame { w: 3, h: 1, px: vec![None, r, None] };
        let a = Rendered { name: "a".into(), looped: false, origin: (0, 0), frames: vec![(50.0, f.clone())], events: vec![], hitstop: vec![], points: vec![], areas: vec![vec![("hand".into(), vec![[0.0, 0.5, 2.04, 0.5, 0.75]])]], hurt: Vec::new(), deep: Vec::new() };
        // Trimmed, on the whole cell still (as `spriteSourceSize` and points are).
        let (_, _, _, j) = export_trimmed("dot", 3, 1, &[a], "dot.png", "1.0");
        let j = json::parse(&j).unwrap();
        let fr = j.get("frames").and_then(|f| f.as_arr()).unwrap();
        let caps = fr[0].get("areas").and_then(|a| a.get("hand")).and_then(|c| c.as_arr()).expect("areas");
        let c: Vec<f64> = caps[0].as_arr().unwrap().iter().map(|n| n.as_f64().unwrap()).collect();
        assert_eq!(c, vec![0.0, 0.5, 2.0, 0.5, 0.8]);
    }

    #[test]
    fn points_are_written_in_the_cell_and_follow_a_hold_out() {
        let r = Some([255, 0, 0]);
        let f = Frame { w: 2, h: 1, px: vec![r, None] };
        // The canvas sits 1 right in the cell (the other clip's drawing is 1 in from its corner).
        let mut a = Rendered { name: "a".into(), looped: false, origin: (0, 0), frames: vec![(50.0, f.clone()), (60.0, f.clone()), (80.0, f.clone())], events: vec![], hitstop: vec![], points: vec![vec![("tip".into(), 1.24, 0.5)], vec![("tip".into(), 2.0, 0.0)], vec![("tip".into(), 2.0, 0.0)]], areas: Vec::new(), hurt: Vec::new(), deep: Vec::new() };
        let b = Rendered { name: "b".into(), looped: false, origin: (1, 0), frames: vec![(50.0, Frame { w: 3, h: 1, px: vec![None, r, None] })], events: vec![], hitstop: vec![], points: vec![], areas: Vec::new(), hurt: Vec::new(), deep: Vec::new() };
        a.holds_as_data(&[false, false, true]);
        let (_, _, _, j) = export("dot", 2, 1, &[a, b], "dot.png", "1.0");
        let v = json::parse(&j).unwrap();
        let fr = v.get("frames").unwrap().as_arr().unwrap();
        let tip = |k: usize| fr[k].get("points").and_then(|p| p.get("tip")).map(|t| t.as_arr().unwrap().iter().map(|n| n.as_f64().unwrap()).collect::<Vec<f64>>());
        assert_eq!(tip(0), Some(vec![2.2, 0.5]));
        assert_eq!(tip(1), Some(vec![3.0, 0.0]));
        assert_eq!(fr.len(), 3, "the hold left, with its point");
        assert_eq!(tip(2), None, "a clip with no points has none");
    }

    #[test]
    fn a_hold_becomes_the_hitting_frames_hitstop() {
        let r = Some([255, 0, 0]);
        let f = |x: usize| Frame { w: 2, h: 1, px: if x == 0 { vec![r, None] } else { vec![None, r] } };
        let mut a = Rendered { name: "a".into(), looped: false, origin: (0, 0), frames: vec![(50.0, f(0)), (60.0, f(1)), (120.0, f(1)), (70.0, f(0))], events: vec![vec![], vec!["hit".into()], vec!["hit".into()], vec![]], hitstop: vec![], points: Vec::new(), areas: Vec::new(), hurt: Vec::new(), deep: Vec::new() };
        a.holds_as_data(&[false, false, true, false]);
        let (_, _, _, j) = export("dot", 2, 1, &[a], "dot.png", "1.0");
        let v = json::parse(&j).unwrap();
        let fr = v.get("frames").unwrap().as_arr().unwrap();
        // The hold is gone; its 120 ms are the hitting frame's hit-stop, its time as it was.
        assert_eq!(fr.len(), 3);
        assert_eq!(fr[1].get("duration").unwrap().as_f64(), Some(60.0));
        assert_eq!(fr[1].get("hitstop").unwrap().as_f64(), Some(120.0));
        assert!(fr[0].get("hitstop").is_none() && fr[2].get("hitstop").is_none());
        assert_eq!(fr[1].get("events").unwrap().as_arr().unwrap().len(), 1);
    }
}
