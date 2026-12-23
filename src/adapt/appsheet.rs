// The app sheet format: a character's frames as a letter palette, cropped parts and layered frames.
//
//   { "id", "name", "size": [W, H], "perch": H, "palette": { LETTER: "#rrggbb" },
//     "parts": { NAME: [ROW, ...] },                       one letter per pixel, '.' empty,
//     "clips": { NAME: { "loop": BOOL,                     each row's trailing '.' dropped
//                        "frames": [ { "ms", "dx", "dy", "layers": [[PART, X, Y], ...] } ] } } }
//
// A layer's X, Y is where the part's top-left sits, counted from the drawing's top-left pixel (a
// frame may reach above it or to its left: negative). `dx`, `dy` move the whole frame. Any other
// top-level field is the owner's; Doug carries it through (`sheet` lines) without reading it.
//
// Export renders each clip, crops each frame to its ink and keeps each different picture once
// (`f0`, `f1`... in order of first use). Letters come from `LETTERS` in order of first use, unless
// every colour is a flat region whose char is a letter (an imported sheet), which keeps its letters.

use super::json::{self, Json};
use crate::sprite::{hex, hex_of, Frame, Region, Rgb, Sprite};
use std::collections::HashMap;

/// The palette's letters in the order they are handed out: ASCII (no `A`, `K`, `z`, `.`, `"`,
/// `'`, `\` or backtick), then Greek capitals and small letters, then Cyrillic.
pub fn letters() -> Vec<char> {
    let mut v: Vec<char> = "BCDEFGHIJLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxy0123456789!#$%&()*+,-/:;<=>?@[]^_{|}~".chars().collect();
    for r in [(0x391u32, 0x3a9u32), (0x3b1, 0x3c9), (0x410, 0x44f)] {
        v.extend((r.0..=r.1).filter(|&c| c != 0x3a2).filter_map(char::from_u32));
    }
    v
}

#[derive(Clone, Debug, PartialEq)]
pub struct SheetFrame {
    pub ms: f64,
    pub dx: i32,
    pub dy: i32,
    pub layers: Vec<(String, i32, i32)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SheetClip {
    pub name: String,
    pub looped: bool,
    pub frames: Vec<SheetFrame>,
}

/// A sheet as read: its palette, parts and clips, and the whole object (for the other fields).
#[derive(Clone, Debug)]
pub struct AppSheet {
    pub all: Vec<(String, Json)>,
    pub size: Option<(usize, usize)>,
    pub palette: Vec<(char, Rgb)>,
    pub parts: Vec<(String, Vec<String>)>,
    pub clips: Vec<SheetClip>,
}

fn int(v: &Json, what: &str) -> Result<i32, String> {
    v.as_i64().map(|n| n as i32).ok_or_else(|| format!("{}: expected a whole number", what))
}

pub fn read(text: &str) -> Result<AppSheet, String> {
    let v = json::parse(text)?;
    let all = v.as_obj().ok_or("a sheet is a JSON object")?.to_vec();
    let size = match v.get("size").and_then(|s| s.as_arr()) {
        Some([w, h]) => Some((int(w, "size")?.max(0) as usize, int(h, "size")?.max(0) as usize)),
        _ => None,
    };
    let mut palette = Vec::new();
    for (k, c) in v.get("palette").and_then(|p| p.as_obj()).ok_or("the sheet has no palette object")? {
        let mut it = k.chars();
        let ch = match (it.next(), it.next()) {
            (Some(c), None) if c != '.' && !c.is_whitespace() => c,
            _ => return Err(format!("palette: '{}' is not one letter", k)),
        };
        let rgb = c.as_str().and_then(hex).ok_or_else(|| format!("palette {}: expected \"#rrggbb\"", k))?;
        palette.push((ch, rgb));
    }
    let mut parts = Vec::new();
    for (k, rows) in v.get("parts").and_then(|p| p.as_obj()).ok_or("the sheet has no parts object")? {
        let rows = rows.as_arr().ok_or_else(|| format!("part {}: expected a list of rows", k))?;
        parts.push((k.clone(), rows.iter().map(|r| r.as_str().map(|s| s.to_string()).ok_or_else(|| format!("part {}: a row is not text", k))).collect::<Result<Vec<_>, _>>()?));
    }
    let mut clips = Vec::new();
    for (name, c) in v.get("clips").and_then(|p| p.as_obj()).ok_or("the sheet has no clips object")? {
        let mut frames = Vec::new();
        for (i, f) in c.get("frames").and_then(|f| f.as_arr()).ok_or_else(|| format!("clip {}: no frames", name))?.iter().enumerate() {
            let what = format!("clip {} frame {}", name, i);
            let ms = f.get("ms").and_then(|m| m.as_f64()).ok_or_else(|| format!("{}: no ms", what))?;
            let dx = f.get("dx").map_or(Ok(0), |d| int(d, &what))?;
            let dy = f.get("dy").map_or(Ok(0), |d| int(d, &what))?;
            let mut layers = Vec::new();
            for l in f.get("layers").and_then(|l| l.as_arr()).ok_or_else(|| format!("{}: no layers", what))? {
                match l.as_arr() {
                    Some([p, x, y]) => {
                        let p = p.as_str().ok_or_else(|| format!("{}: a layer's part is not a name", what))?;
                        if !parts.iter().any(|(n, _)| n == p) {
                            return Err(format!("{}: no part '{}'", what, p));
                        }
                        layers.push((p.to_string(), int(x, &what)?, int(y, &what)?));
                    }
                    _ => return Err(format!("{}: a layer is [PART, X, Y]", what)),
                }
            }
            frames.push(SheetFrame { ms, dx, dy, layers });
        }
        let looped = c.get("loop").and_then(|l| l.as_bool()).unwrap_or(false);
        clips.push(SheetClip { name: name.clone(), looped, frames });
    }
    Ok(AppSheet { all, size, palette, parts, clips })
}

/// A frame's pixels, from the drawing's top-left: later layers over earlier ones, moved by dx, dy.
/// A letter missing from the palette is an error.
pub fn decode(s: &AppSheet, f: &SheetFrame) -> Result<HashMap<(i32, i32), Rgb>, String> {
    let mut px = HashMap::new();
    for (p, lx, ly) in &f.layers {
        let rows = &s.parts.iter().find(|(n, _)| n == p).ok_or_else(|| format!("no part '{}'", p))?.1;
        for (r, row) in rows.iter().enumerate() {
            for (c, ch) in row.chars().enumerate() {
                if ch == '.' {
                    continue;
                }
                let rgb = s.palette.iter().find(|k| k.0 == ch).map(|k| k.1).ok_or_else(|| format!("part {}: letter '{}' is not in the palette", p, ch))?;
                px.insert((lx + c as i32 + f.dx, ly + r as i32 + f.dy), rgb);
            }
        }
    }
    Ok(px)
}

/// A clip rendered for export: its frames on its canvas, the drawing's top-left at `origin`.
#[derive(Clone)]
pub struct Rendered {
    pub name: String,
    pub looped: bool,
    pub origin: (i32, i32),
    pub frames: Vec<(f64, Frame)>,
    /// Each frame's events (`frame MS event=NAME`); empty when the clip has none.
    pub events: Vec<Vec<String>>,
    /// Each frame's hit-stop in ms, as data (`--hitstop data`); empty when it is drawn as frames.
    pub hitstop: Vec<f64>,
    /// Each frame's named points (`--points`), on the canvas; empty when none were asked.
    pub points: Vec<Vec<(String, f64, f64)>>,
    /// Each frame's hit areas (`--areas`): per joint asked, capsules `[x0, y0, x1, y1, r]` on the
    /// canvas; empty when none were asked.
    pub areas: Vec<Vec<(String, Vec<[f64; 5]>)>>,
    /// Each frame's hurt areas (`--hurt`): per joint, what it carries but not what the hit joints
    /// and the other hurt joints carry, the same capsules; empty when none were asked.
    pub hurt: Vec<Vec<(String, Vec<[f64; 5]>)>>,
    /// Each frame's normals from a model's solids (`--normals`), on the canvas and encoded as a
    /// normal map is; None where no solid was met. Empty when not asked or not a model.
    pub deep: Vec<Frame>,
}

impl Rendered {
    /// The same clip with other pictures (its normals, a mask, its packed form), frame for frame,
    /// without copying its own pictures first.
    pub fn with_frames(&self, frames: Vec<(f64, Frame)>) -> Rendered {
        Rendered { name: self.name.clone(), looped: self.looped, origin: self.origin, frames, events: self.events.clone(), hitstop: self.hitstop.clone(), points: self.points.clone(), areas: self.areas.clone(), hurt: self.hurt.clone(), deep: Vec::new() }
    }

    /// Every frame's time put on whole ticks of a game running at `hz` a second: the clip's
    /// running time rounded to the nearest tick at each frame's end, a frame at least one tick, so
    /// a frame of 22 ms at 60 a second is not shown one tick and then two; a hit-stop the same.
    /// A loop has no hit to keep in place: each frame is rounded on its own, so a walk of 34 ms
    /// frames goes 2, 2, 2 ticks and not once 3 (its length a little off), unless that moves the
    /// loop's length by more than a tenth. A tick's time is written a hair short (16.666 for
    /// 16.667), so a game adding up the ticks turns the drawing on the tick it ends, not one later.
    pub fn on_ticks(&mut self, hz: f64) {
        let tick = 1000.0 / hz;
        let total: f64 = self.frames.iter().map(|f| f.0).sum();
        let each: Vec<i64> = self.frames.iter().map(|f| ((f.0 / tick).round() as i64).max(1)).collect();
        let even = self.looped && (each.iter().sum::<i64>() as f64 * tick - total).abs() <= total * 0.1;
        let (mut real, mut at) = (0.0, 0i64);
        for (i, (ms, _)) in self.frames.iter_mut().enumerate() {
            real += *ms;
            let k = if even { each[i] } else { ((real / tick).round() as i64 - at).max(1) };
            at += k;
            *ms = ticks(k, tick);
        }
        for h in self.hitstop.iter_mut().filter(|h| **h > 0.0) {
            *h = ticks(((*h / tick).round() as i64).max(1), tick);
        }
    }

    /// Hit-stop as data: each hold (`held`, one a frame) leaves the clip, and its time goes to the
    /// frame before it, the one that hits.
    pub fn holds_as_data(&mut self, held: &[bool]) {
        let mut frames = Vec::new();
        let mut events = Vec::new();
        let mut points = Vec::new();
        let mut areas = Vec::new();
        let mut deep = Vec::new();
        let mut stops: Vec<f64> = Vec::new();
        for (k, f) in std::mem::take(&mut self.frames).into_iter().enumerate() {
            match stops.last_mut() {
                Some(s) if held.get(k).copied().unwrap_or(false) => *s += f.0,
                _ => {
                    events.push(self.events.get(k).cloned().unwrap_or_default());
                    if let Some(p) = self.points.get(k) {
                        points.push(p.clone());
                    }
                    if let Some(a) = self.areas.get(k) {
                        areas.push(a.clone());
                    }
                    if let Some(d) = self.deep.get(k) {
                        deep.push(d.clone());
                    }
                    frames.push(f);
                    stops.push(0.0);
                }
            }
        }
        self.frames = frames;
        self.points = points;
        self.areas = areas;
        self.deep = deep;
        self.events = if events.iter().any(|e| !e.is_empty()) { events } else { Vec::new() };
        self.hitstop = stops;
    }
}

/// Brings loose ink down: pieces of ink (8-connected) not joined to the lowest one (the body on
/// the ground) whose top is above that one's top come down together until the highest starts on
/// canvas row `limit` (an effect over the head kept in a frame with little headroom).
pub fn fit_loose(f: &mut Frame, limit: i32) {
    let (w, h) = (f.w, f.h);
    let mut comp = vec![usize::MAX; w * h];
    let mut tops: Vec<usize> = Vec::new();
    let mut cells: Vec<Vec<usize>> = Vec::new();
    for p in 0..w * h {
        if f.px[p].is_none() || comp[p] != usize::MAX {
            continue;
        }
        let id = tops.len();
        let (mut stack, mut list, mut top) = (vec![p], Vec::new(), h);
        comp[p] = id;
        while let Some(q) = stack.pop() {
            let (x, y) = (q % w, q / w);
            list.push(q);
            top = top.min(y);
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                        continue;
                    }
                    let n = ny as usize * w + nx as usize;
                    if f.px[n].is_some() && comp[n] == usize::MAX {
                        comp[n] = id;
                        stack.push(n);
                    }
                }
            }
        }
        tops.push(top);
        cells.push(list);
    }
    let Some(last) = (0..w * h).rev().find(|&p| f.px[p].is_some()) else { return };
    let body = comp[last];
    let loose: Vec<usize> = (0..tops.len()).filter(|&i| i != body && tops[i] < tops[body]).collect();
    let Some(high) = loose.iter().map(|&i| tops[i]).min() else { return };
    let over = limit - high as i32;
    if over <= 0 {
        return;
    }
    let moved: Vec<(usize, Rgb)> = loose.iter().flat_map(|&i| cells[i].iter().map(|&q| (q, f.px[q].unwrap_or([0, 0, 0])))).collect();
    for &(q, _) in &moved {
        f.px[q] = None;
    }
    for (q, c) in moved {
        let to = q + over as usize * w;
        if to < w * h {
            f.px[to] = Some(c);
        }
    }
}

/// The sheet's JSON for a sprite's rendered clips. `fit_top`: a drawing row loose ink must not
/// rise above (`fit_loose`).
pub fn export(s: &Sprite, clips: &mut [Rendered], fit_top: Option<i32>) -> Result<String, String> {
    if let Some(row) = fit_top {
        for c in clips.iter_mut() {
            for (_, f) in c.frames.iter_mut() {
                fit_loose(f, c.origin.1 + row);
            }
        }
    }
    let alphabet = letters();
    let rank: HashMap<char, usize> = alphabet.iter().enumerate().map(|(i, &c)| (c, i)).collect();
    // The flat regions whose char is a letter, in the alphabet's order.
    let mut flat: Vec<(char, Rgb)> = s.regions.iter().filter_map(|(&ch, r)| match r {
        Region::Flat(c) if rank.contains_key(&ch) => Some((ch, *c)),
        _ => None,
    }).collect();
    flat.sort_by_key(|(ch, _)| rank[ch]);
    let mut keep: HashMap<Rgb, char> = HashMap::new();
    for &(ch, c) in &flat {
        keep.entry(c).or_insert(ch);
    }
    let keeps = clips.iter().all(|c| c.frames.iter().all(|(_, f)| f.px.iter().flatten().all(|c| keep.contains_key(c))));
    let mut key: HashMap<Rgb, char> = if keeps { keep } else { HashMap::new() };
    let mut parts: Vec<(String, Vec<String>)> = Vec::new();
    let mut part_of: HashMap<String, String> = HashMap::new();
    let mut clips_out: Vec<(String, Json)> = Vec::new();
    for c in clips.iter() {
        let mut frames = Vec::new();
        for (ms, f) in &c.frames {
            let (mut left, mut top, mut right, mut bottom) = (f.w as i32, f.h as i32, -1i32, -1i32);
            for p in 0..f.w * f.h {
                if f.px[p].is_some() {
                    let (x, y) = ((p % f.w) as i32, (p / f.w) as i32);
                    left = left.min(x);
                    right = right.max(x);
                    top = top.min(y);
                    bottom = bottom.max(y);
                }
            }
            let mut grid = Vec::new();
            for y in top..=bottom {
                let mut row = String::new();
                for x in left..=right {
                    row.push(match f.px[y as usize * f.w + x as usize] {
                        None => '.',
                        Some(rgb) => {
                            let n = key.len();
                            *key.entry(rgb).or_insert_with(|| alphabet.get(n).copied().unwrap_or('\0'))
                        }
                    });
                }
                if row.contains('\0') {
                    return Err(format!("more than {} colours: the sheet's letters run out", alphabet.len()));
                }
                grid.push(row.trim_end_matches('.').to_string());
            }
            let sig = grid.join("\n");
            let part = match part_of.get(&sig) {
                Some(p) => p.clone(),
                None => {
                    let p = format!("f{}", part_of.len());
                    part_of.insert(sig, p.clone());
                    parts.push((p.clone(), grid));
                    p
                }
            };
            frames.push(Json::Obj(vec![
                ("ms".into(), Json::Num(*ms)),
                ("dx".into(), Json::Num(0.0)),
                ("dy".into(), Json::Num(0.0)),
                ("layers".into(), Json::Arr(vec![Json::Arr(vec![Json::Str(part), Json::Num((left - c.origin.0) as f64), Json::Num((top - c.origin.1) as f64)])])),
            ]));
        }
        clips_out.push((c.name.clone(), Json::Obj(vec![("loop".into(), Json::Bool(c.looped)), ("frames".into(), Json::Arr(frames))])));
    }
    let mut pal: Vec<(char, Rgb)> = if keeps { flat } else { key.iter().map(|(&c, &ch)| (ch, c)).collect() };
    pal.sort_by_key(|(ch, _)| rank[ch]);
    let made: Vec<(&str, Json)> = vec![
        ("id", Json::Str(s.name.clone())),
        ("name", Json::Str(s.name.clone())),
        ("size", Json::Arr(vec![Json::Num(s.w as f64), Json::Num(s.h as f64)])),
        ("perch", Json::Num(s.h as f64)),
        ("palette", Json::Obj(pal.iter().map(|(ch, c)| (ch.to_string(), Json::Str(hex_of(*c)))).collect())),
        ("parts", Json::Obj(parts.into_iter().map(|(n, rows)| (n, Json::Arr(rows.into_iter().map(Json::Str).collect()))).collect())),
        ("clips", Json::Obj(clips_out)),
    ];
    // The file's `sheet` lines give the fields' order and carry the owner's own fields.
    let mut out: Vec<(String, Json)> = Vec::new();
    for (k, raw) in &s.sheet {
        if out.iter().any(|(o, _)| o == k) {
            return Err(format!("sheet {}: given twice", k));
        }
        let made_v = made.iter().find(|(m, _)| m == k).map(|(_, v)| v.clone());
        let v = match raw {
            None => made_v.ok_or_else(|| format!("sheet {}: a field without a value must be one Doug makes (id, name, size, perch, palette, parts, clips)", k))?,
            Some(_) if ["palette", "parts", "clips"].contains(&k.as_str()) => return Err(format!("sheet {}: made from the frames, it takes no value", k)),
            Some(t) => json::parse(t).map_err(|e| format!("sheet {}: {}", k, e))?,
        };
        out.push((k.clone(), v));
    }
    for (k, v) in made {
        if !out.iter().any(|(o, _)| o == k) {
            out.push((k.to_string(), v));
        }
    }
    Ok(json::write(&Json::Obj(out)) + "\n")
}

/// A region char as a `.char` line writes it.
fn quoted(c: char) -> String {
    if c == '#' || c == '"' {
        format!("\"{}\"", c)
    } else {
        c.to_string()
    }
}

/// A row of region chars as a run-length row (`3B C 2.`); a run of one is the char alone, except
/// a leading `#` (`1#`), which would start a comment.
fn run_length(row: &[char]) -> String {
    let mut toks: Vec<String> = Vec::new();
    let mut i = 0;
    let end = row.iter().rposition(|&c| c != '.').map_or(0, |p| p + 1);
    while i < end {
        let c = row[i];
        let n = row[i..end].iter().take_while(|&&d| d == c).count();
        toks.push(if n > 1 || (toks.is_empty() && c == '#') { format!("{}{}", n, c) } else { c.to_string() });
        i += n;
    }
    toks.join(" ")
}

/// A sheet as a `.char`: one flat region per palette letter, one `pic` per part (its letters
/// coloured by those regions), and clips whose frames place the pictures; the sheet's other
/// fields carried in `sheet` lines. `stem` names the sprite when the sheet has no usable id.
pub fn import(text: &str, source: &str, stem: &str) -> Result<String, String> {
    let sh = read(text)?;
    let word = |s: &str| !s.is_empty() && !s.chars().any(|c| c.is_whitespace() || c == '#');
    let id = sh.all.iter().find(|(k, _)| k == "id").and_then(|(_, v)| v.as_str()).filter(|s| word(s)).unwrap_or(stem).to_string();
    if !word(&id) {
        return Err(format!("'{}' cannot name a sprite (one word)", id));
    }
    // The drawing's size: the sheet's, else the first frame's extent.
    let first = sh.clips.first().and_then(|c| c.frames.first());
    let (w, h) = match sh.size {
        Some((w, h)) if w > 0 && h > 0 => (w, h),
        _ => {
            let px = first.map(|f| decode(&sh, f)).transpose()?.unwrap_or_default();
            let (x1, y1) = px.keys().fold((1, 1), |(a, b), &(x, y)| (a.max(x + 1), b.max(y + 1)));
            (x1.max(1) as usize, y1.max(1) as usize)
        }
    };
    let mut o = String::new();
    o.push_str(&format!("# Imported by `doug import {}`: one flat region per palette letter, one picture per part,\n", source.replace('\\', "/")));
    o.push_str("# frames that place the pictures. `doug export --format app` writes the sheet back.\n");
    o.push_str(&format!("sprite {} {}x{}\n\n", id, w, h));
    o.push_str("# The sheet's fields, in its order: a bare name is one export makes, the rest are carried as written.\n");
    for (k, v) in &sh.all {
        if !word(k) {
            return Err(format!("field '{}' cannot be carried (one word)", k));
        }
        let made = match k.as_str() {
            "palette" | "parts" | "clips" => true,
            "id" | "name" => v.as_str() == Some(id.as_str()),
            "size" => sh.size == Some((w, h)) && json::write(v) == format!("[{},{}]", w, h),
            "perch" => json::write(v) == h.to_string(),
            _ => false,
        };
        if made {
            o.push_str(&format!("sheet {}\n", k));
        } else {
            o.push_str(&format!("sheet {} {}\n", k, json::write(v)));
        }
    }
    o.push_str("\n# The palette.\n");
    for (ch, c) in &sh.palette {
        o.push_str(&format!("region {} {}\n", quoted(*ch), hex_of(*c)));
    }
    // The main drawing: the first frame, as far as it falls on the drawing.
    o.push_str("\n# The drawing: the first frame. Frames start from the empty view and place their pictures.\nrows\n");
    let px = first.map(|f| decode(&sh, f)).transpose()?.unwrap_or_default();
    let colour_char: HashMap<Rgb, char> = sh.palette.iter().rev().map(|&(ch, c)| (c, ch)).collect();
    for y in 0..h as i32 {
        let row: Vec<char> = (0..w as i32).map(|x| px.get(&(x, y)).and_then(|c| colour_char.get(c)).copied().unwrap_or('.')).collect();
        let r = run_length(&row);
        o.push_str(if r.is_empty() { "." } else { &r });
        o.push('\n');
    }
    o.push_str("end\nview empty\nend\n\n# The parts, one letter per pixel.\n");
    for (name, rows) in &sh.parts {
        if !word(name) {
            return Err(format!("part '{}' cannot name a picture (one word)", name));
        }
        let pw = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0).max(1);
        o.push_str(&format!("pic {}\n", name));
        for r in rows {
            let n = r.chars().count();
            o.push_str(r);
            o.push_str(&".".repeat(pw - n));
            o.push('\n');
        }
        o.push_str("end\n");
    }
    let size_of: HashMap<&str, (i32, i32)> = sh.parts.iter().map(|(n, r)| (n.as_str(), (r.iter().map(|r| r.chars().count()).max().unwrap_or(0) as i32, r.len() as i32))).collect();
    for c in &sh.clips {
        if !word(&c.name) {
            return Err(format!("clip '{}' cannot be named in a .char (one word)", c.name));
        }
        // The canvas holds the drawing and every layer of every frame.
        let (mut x0, mut y0, mut x1, mut y1) = (0i32, 0i32, w as i32, h as i32);
        for f in &c.frames {
            for (p, x, y) in &f.layers {
                let (pw, ph) = size_of[p.as_str()];
                x0 = x0.min(x + f.dx);
                y0 = y0.min(y + f.dy);
                x1 = x1.max(x + f.dx + pw);
                y1 = y1.max(y + f.dy + ph);
            }
        }
        o.push_str(&format!("\nclip {} canvas={}x{} at={},{}{}\n", c.name, x1 - x0, y1 - y0, -x0, -y0, if c.looped { " loop" } else { "" }));
        for f in &c.frames {
            o.push_str(&format!("frame {}\n  view empty\n", json::num(f.ms)));
            for (p, x, y) in &f.layers {
                o.push_str(&format!("  fx pic {} {},{}\n", p, x + f.dx, y + f.dy));
            }
        }
        o.push_str("end\n");
    }
    Ok(o)
}

/// How two sheets' clips compare, frame by frame, by their pixels.
pub struct Comparison {
    pub lines: Vec<String>,
    pub clips: usize,
    pub frames: usize,
    /// Frames whose pixels or ms differ.
    pub differing: usize,
    /// Clips that differ in `loop` or in how many frames they have.
    pub clips_differing: usize,
}

pub fn compare(a: &AppSheet, b: &AppSheet, only: Option<&[String]>) -> Result<Comparison, String> {
    let mut cmp = Comparison { lines: Vec::new(), clips: 0, frames: 0, differing: 0, clips_differing: 0 };
    for ca in &a.clips {
        if only.is_some_and(|o| !o.contains(&ca.name)) {
            continue;
        }
        let Some(cb) = b.clips.iter().find(|c| c.name == ca.name) else {
            cmp.lines.push(format!("{}: only in the first", ca.name));
            continue;
        };
        cmp.clips += 1;
        let mut bad = Vec::new();
        if ca.looped != cb.looped {
            bad.push(format!("loop {} vs {}", ca.looped, cb.looped));
        }
        if ca.frames.len() != cb.frames.len() {
            bad.push(format!("{} frames vs {}", ca.frames.len(), cb.frames.len()));
        }
        if !bad.is_empty() {
            cmp.clips_differing += 1;
        }
        for (i, (fa, fb)) in ca.frames.iter().zip(cb.frames.iter()).enumerate() {
            cmp.frames += 1;
            let (pa, pb) = (decode(a, fa)?, decode(b, fb)?);
            let off = pa.iter().filter(|(k, v)| pb.get(k) != Some(v)).count() + pb.keys().filter(|k| !pa.contains_key(k)).count();
            if off > 0 || fa.ms != fb.ms {
                cmp.differing += 1;
                if bad.len() < 4 {
                    bad.push(format!("frame {}: {} pixels differ{}", i, off, if fa.ms != fb.ms { format!(", ms {} vs {}", fa.ms, fb.ms) } else { String::new() }));
                }
            }
        }
        if !bad.is_empty() {
            cmp.lines.push(format!("{}: {}", ca.name, bad.join("; ")));
        }
    }
    for cb in &b.clips {
        if only.is_some_and(|o| !o.contains(&cb.name)) {
            continue;
        }
        if !a.clips.iter().any(|c| c.name == cb.name) {
            cmp.lines.push(format!("{}: only in the second", cb.name));
        }
    }
    Ok(cmp)
}


/// `k` ticks of `tick` ms, a thousandth short and cut to thousandths.
fn ticks(k: i64, tick: f64) -> f64 {
    ((k as f64 * tick * 1000.0).floor() - 1.0) / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_on_ticks_keep_the_clip_and_show_each_frame_for_whole_ticks() {
        let f = Frame { w: 1, h: 1, px: vec![None] };
        let mut r = Rendered { name: "a".into(), looped: false, origin: (0, 0), frames: [22.0, 22.0, 22.0, 34.0, 8.0, 60.0].iter().map(|ms| (*ms, f.clone())).collect(), events: Vec::new(), hitstop: vec![0.0, 0.0, 0.0, 70.0, 0.0, 0.0], points: Vec::new(), areas: Vec::new(), hurt: Vec::new(), deep: Vec::new() };
        r.on_ticks(60.0);
        let ticks: Vec<f64> = r.frames.iter().map(|(ms, _)| *ms * 60.0 / 1000.0).collect();
        assert!(ticks.iter().all(|t| (t - t.round()).abs() < 0.001 && *t < t.round() && t.round() >= 1.0), "{:?}", ticks);
        assert_eq!(ticks.iter().map(|t| t.round() as i64).collect::<Vec<_>>(), [1, 2, 1, 2, 1, 3], "168 ms: 10 ticks; the 8 ms frame gets one, the next gives it back");
        assert_eq!((r.hitstop[3] * 60.0 / 1000.0).round(), 4.0);
        assert_eq!(r.hitstop[0], 0.0);
        // A loop of 34 ms frames: 2 ticks each, the loop 667 ms and not 683.
        let mut walk = Rendered { looped: true, frames: vec![(34.0, f.clone()); 20], hitstop: Vec::new(), ..r.clone() };
        walk.on_ticks(60.0);
        assert!(walk.frames.iter().all(|(ms, _)| (ms * 60.0 / 1000.0).round() == 2.0));
    }

    const SHEET: &str = r##"{"id":"dot","name":"Dot","size":[3,2],"perch":2,"palette":{"0":"#000000","B":"#ff0000","#":"#00ff00"},"parts":{"f0":[".B","0#"],"f1":["B"]},"clips":{"idle":{"loop":true,"frames":[{"ms":100,"dx":0,"dy":0,"layers":[["f0",0,0]]},{"ms":50.5,"dx":0,"dy":0,"layers":[["f1",-1,-2]]}]}},"extra":{"pad":4}}"##;

    #[test]
    fn letters_skip_the_reserved_ones() {
        let l = letters();
        assert_eq!(l[0], 'B');
        assert!(!l.contains(&'A') && !l.contains(&'K') && !l.contains(&'z') && !l.contains(&'.'));
        assert!(!l.contains(&'\u{3a2}'));
        assert_eq!(l.len(), 86 + 24 + 25 + 64);
    }

    #[test]
    fn a_sheet_imports_and_exports_back_byte_for_byte() {
        let text = import(SHEET, "dot.json", "dot").unwrap();
        assert!(text.contains("sheet name \"Dot\"\n") && text.contains("sheet extra {\"pad\":4}\n") && text.contains("region \"#\" #00ff00\n"), "{}", text);
        let s = crate::sprite::format::parse(&text, &|_| Err("no files".to_string())).unwrap();
        let mut clips: Vec<Rendered> = s.clips.iter().map(|c| Rendered {
            name: c.name.clone(),
            looped: c.looped,
            origin: c.origin,
            frames: crate::sprite::anim::render_clip(&s, &c.name).unwrap(),
            events: Vec::new(),
            hitstop: Vec::new(),
            points: Vec::new(),
            areas: Vec::new(),
            hurt: Vec::new(),
            deep: Vec::new(),
        }).collect();
        assert_eq!(export(&s, &mut clips, None).unwrap(), format!("{}\n", SHEET));
        let a = read(SHEET).unwrap();
        let cmp = compare(&a, &a, None).unwrap();
        assert_eq!((cmp.clips, cmp.frames, cmp.differing, cmp.clips_differing), (1, 2, 0, 0));
        // A clip played once against the same clip looping differs.
        let mut b = a.clone();
        b.clips[0].looped = false;
        b.clips[0].frames[1].ms = 60.0;
        let cmp = compare(&a, &b, None).unwrap();
        assert_eq!((cmp.differing, cmp.clips_differing), (1, 1));
    }

    #[test]
    fn loose_ink_comes_down_and_the_body_stays() {
        // A spark (top row) apart from the body (bottom two rows): brought down to row 1.
        let c = Some([1, 1, 1]);
        let mut f = Frame { w: 3, h: 4, px: vec![None, None, c, None, None, None, None, None, None, c, c, c] };
        f.px[6] = c; // the body is rows 2-3
        fit_loose(&mut f, 1);
        assert_eq!(f.px.iter().map(|p| p.is_some() as u8).collect::<Vec<_>>(), vec![0, 0, 0, 0, 0, 1, 1, 0, 0, 1, 1, 1]);
        // Already low enough: unchanged.
        let before = f.px.clone();
        fit_loose(&mut f, 0);
        assert_eq!(f.px, before);
    }

    #[test]
    fn rows_run_length_keeps_digits_and_hashes() {
        assert_eq!(run_length(&['#', '.', '5', '5', '5', '.', '.']), "1# . 35");
        let back = crate::sprite::grid::expand("1# . 35", 7);
        assert_eq!(back, vec!['#', '.', '5', '5', '5', '.', '.']);
    }
}
