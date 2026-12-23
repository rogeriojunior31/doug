// Aseprite-compatible spritesheet JSON: one PNG holding every frame, and a JSON file in the shape
// Aseprite's "Export Sprite Sheet" writes in its array mode (`frames` with each frame's rectangle
// and duration, `meta.frameTags` with each clip's frame range), which game engines and importers
// read. Each clip is one row of the PNG; every cell has one size, the box that holds every clip's
// canvas lined up on the drawing's top-left, so frames of different clips stay aligned.
// `meta.slices` has one slice, `drawing`, the drawing's own box within a cell.

use super::appsheet::Rendered;
use super::json::{self, Json};

/// The sheet's pixels (RGBA, `w * h`) and its JSON; `image` is the PNG's file name for `meta.image`.
pub fn export(name: &str, w: usize, h: usize, clips: &[Rendered], image: &str, version: &str) -> (usize, usize, Vec<u8>, String) {
    // The cell: every canvas, placed by its origin.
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
    let (sw, sh) = (cw * cols, ch * clips.len().max(1));
    // Room for a byte more a row, so `io::png_owned` writes the PNG without a second copy.
    let mut px = Vec::with_capacity(sw * sh * 4 + sh);
    px.resize(sw * sh * 4, 0u8);
    let rect = |x: usize, y: usize, w: usize, h: usize| Json::Obj(vec![("x".into(), Json::Num(x as f64)), ("y".into(), Json::Num(y as f64)), ("w".into(), Json::Num(w as f64)), ("h".into(), Json::Num(h as f64))]);
    let size = |w: usize, h: usize| Json::Obj(vec![("w".into(), Json::Num(w as f64)), ("h".into(), Json::Num(h as f64))]);
    let (mut frames, mut tags) = (Vec::new(), Vec::new());
    let mut n = 0usize;
    for (row, c) in clips.iter().enumerate() {
        let from = n;
        for (k, (ms, f)) in c.frames.iter().enumerate() {
            let (ox, oy) = (k * cw, row * ch);
            // The canvas's top-left within the cell.
            let (dx, dy) = ((-c.origin.0 - x0) as usize, (-c.origin.1 - y0) as usize);
            for y in 0..f.h {
                for x in 0..f.w {
                    if let Some(rgb) = f.px[y * f.w + x] {
                        let o = ((oy + dy + y) * sw + ox + dx + x) * 4;
                        px[o..o + 3].copy_from_slice(&rgb);
                        px[o + 3] = 255;
                    }
                }
            }
            let mut cell = vec![
                ("filename".into(), Json::Str(format!("{} {} {}", name, c.name, k))),
                ("frame".into(), rect(ox, oy, cw, ch)),
                ("rotated".into(), Json::Bool(false)),
                ("trimmed".into(), Json::Bool(false)),
                ("spriteSourceSize".into(), rect(0, 0, cw, ch)),
                ("sourceSize".into(), size(cw, ch)),
                ("duration".into(), Json::Num(ms.round())),
            ];
            // Not Aseprite's: what happens in the game during this frame. Readers skip what they do not know.
            if let Some(e) = c.events.get(k).filter(|e| !e.is_empty()) {
                cell.push(("events".into(), Json::Arr(e.iter().map(|n| Json::Str(n.clone())).collect())));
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
    let meta = Json::Obj(vec![
        ("app".into(), Json::Str("doug".into())),
        ("version".into(), Json::Str(version.into())),
        ("image".into(), Json::Str(image.into())),
        ("format".into(), Json::Str("RGBA8888".into())),
        ("size".into(), size(sw, sh)),
        ("scale".into(), Json::Str("1".into())),
        ("frameTags".into(), Json::Arr(tags)),
        ("layers".into(), Json::Arr(vec![Json::Obj(vec![("name".into(), Json::Str(name.into())), ("opacity".into(), Json::Num(255.0)), ("blendMode".into(), Json::Str("normal".into()))])])),
        ("slices".into(), Json::Arr(vec![Json::Obj(vec![
            ("name".into(), Json::Str("drawing".into())),
            ("color".into(), Json::Str("#0000ffff".into())),
            ("keys".into(), Json::Arr(vec![Json::Obj(vec![("frame".into(), Json::Num(0.0)), ("bounds".into(), rect((-x0) as usize, (-y0) as usize, w, h))])])),
        ])])),
    ]);
    let doc = Json::Obj(vec![("frames".into(), Json::Arr(frames)), ("meta".into(), meta)]);
    (sw, sh, px, json::write(&doc) + "\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprite::Frame;

    #[test]
    fn clips_are_rows_of_aligned_cells() {
        let r = Some([255, 0, 0]);
        // Clip a: a 2x1 canvas with the drawing at its origin; clip b: 3x1 with the drawing one right.
        let a = Rendered { name: "a".into(), looped: true, origin: (0, 0), frames: vec![(100.0, Frame { w: 2, h: 1, px: vec![r, None] }), (49.6, Frame { w: 2, h: 1, px: vec![None, r] })], events: vec![vec![], vec!["hit".into(), "step".into()]], hitstop: vec![] };
        let b = Rendered { name: "b".into(), looped: false, origin: (1, 0), frames: vec![(80.0, Frame { w: 3, h: 1, px: vec![r, None, None] })], events: vec![], hitstop: vec![] };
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
    fn a_hold_becomes_the_hitting_frames_hitstop() {
        let r = Some([255, 0, 0]);
        let f = |x: usize| Frame { w: 2, h: 1, px: if x == 0 { vec![r, None] } else { vec![None, r] } };
        let mut a = Rendered { name: "a".into(), looped: false, origin: (0, 0), frames: vec![(50.0, f(0)), (60.0, f(1)), (120.0, f(1)), (70.0, f(0))], events: vec![vec![], vec!["hit".into()], vec!["hit".into()], vec![]], hitstop: vec![] };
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
