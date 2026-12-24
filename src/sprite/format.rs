// The text files: `.char` (a character), `.style` (a style), and any file of shared lines
// (ramps) pulled in with `include`. One line per fact; `rows` and `view NAME` open a block of
// drawing rows closed by `end`. A comment starts with `# ` or a line's first `#`; inside a block,
// where `#` can be a region char, only a whole line starting with `# ` is a comment.
//
//   sprite knight 30x36
//   style vults.style            # passes and ink, from another file
//   include ramps.txt            # shared `ramp` lines
//   ramp iron #2a2d37 #4a505e #767e90 #b4bccb
//   region h iron                # shaded from a ramp
//   region v rustD tone=0        # one step of a ramp
//   region y #ffb347             # one colour
//   region "#" #a8a8b6           # a char a line would read as a comment, quoted
//   mark 4,23 2,33 w             # a seam of `w`, over ink only
//   glint 11,2 [on=hv]
//   lamp 25,7 r=13 #ffa040
//   flicker O #f08428            # a flat region's colour on odd frames
//   spark 0 26,0                 # a spark pixel on even (0) or odd (1) frames
//   sparks-need W                # sparks only while the grid holds W
//   sheet name "Carrion Knight"  # a field a sheet adapter writes (JSON, carried as written)
//   rows ... end                 # the drawing: run-length rows; quoted, comma-separated rows
//   view front ... end           #   pasted from code are read as they are
//
// A style file holds `ink #hex` and `pass NAME key=value ...` lines, run in order:
//   pass shade weights=0.45,0.55 cuts=0.3,0.75 light=top-left
//   pass despeckle times=2
//   pass lamp near=0.55 mix=0.42 mix-odd=0.5 far=0.3
//   pass lift-dark below=0.13
//   pass glints color=#f6f8fb
//   pass sparks color=#ffd25a
//   pass outline mode=selective soften=0.2

use super::anim::{self, Clip, ClipFrame, Ease, Fill, Follow, Op, PieceDef, Sel, Smear};
use super::bones::Bone;
use super::rotate::Method;
use super::draw::{Item, Lane};
use super::style::Pass;
use super::{hex, hex_of, Frame, Glint, Lamp, Mark, Pic, Region, Rgb, Sprite};
use std::collections::HashMap;

/// Reads a file's text by path; `parse` asks it for `style` and `include` targets.
pub type Loader<'a> = dyn Fn(&str) -> Result<String, String> + 'a;

pub(crate) fn strip_comment(line: &str) -> &str {
    let t = line.trim_start();
    if t.starts_with('#') && !t.get(1..7).map_or(false, |h| h.chars().all(|c| c.is_ascii_hexdigit())) {
        return "";
    }
    // `#` then a space or the line's end starts a comment; `#rrggbb` is a colour.
    for (i, _) in line.match_indices(" #") {
        let rest = &line[i + 2..];
        if rest.is_empty() || rest.starts_with(' ') {
            return &line[..i];
        }
    }
    line
}

/// The rows on one line of a block: each quoted string, or the whole line when nothing is quoted.
pub(crate) fn block_rows(line: &str) -> Vec<String> {
    if !line.contains('"') {
        return vec![line.trim().to_string()];
    }
    line.split('"').skip(1).step_by(2).map(|s| s.to_string()).collect()
}

fn xy(s: &str) -> Result<(i32, i32), String> {
    let (a, b) = s.split_once(',').ok_or_else(|| format!("expected X,Y, got '{}'", s))?;
    let p = |v: &str| v.trim().parse::<i32>().map_err(|_| format!("expected a whole number, got '{}'", v));
    Ok((p(a)?, p(b)?))
}

fn colour(s: &str) -> Result<Rgb, String> {
    hex(s).ok_or_else(|| format!("expected a colour #rrggbb, got '{}'", s))
}

fn num(s: &str) -> Result<f64, String> {
    s.parse::<f64>().map_err(|_| format!("expected a number, got '{}'", s))
}

/// A region char; `"#"` quoted for the chars a line would otherwise read as a comment or a quote.
fn one_char(s: &str) -> Result<char, String> {
    let s = if s.len() > 2 && s.starts_with('"') && s.ends_with('"') { &s[1..s.len() - 1] } else { s };
    let mut it = s.chars();
    match (it.next(), it.next()) {
        (Some(c), None) if c != '.' => Ok(c),
        _ => Err(format!("expected one char (not '.'), got '{}'", s)),
    }
}

fn pass(words: &[&str]) -> Result<Pass, String> {
    let kv: HashMap<&str, &str> = words[1..].iter().filter_map(|w| w.split_once('=')).collect();
    for w in &words[1..] {
        if !w.contains('=') {
            return Err(format!("pass {}: expected key=value, got '{}'", words[0], w));
        }
    }
    let f = |k: &str, d: f64| kv.get(k).map_or(Ok(d), |v| num(v));
    let pair = |k: &str, d: (f64, f64)| -> Result<(f64, f64), String> {
        match kv.get(k) {
            None => Ok(d),
            Some(v) => {
                let (a, b) = v.split_once(',').ok_or_else(|| format!("{}: expected A,B", k))?;
                Ok((num(a)?, num(b)?))
            }
        }
    };
    let c = |k: &str, d: Rgb| kv.get(k).map_or(Ok(d), |v| colour(v));
    let known = |keys: &[&str]| -> Result<(), String> {
        match kv.keys().find(|k| !keys.contains(k)) {
            Some(k) => Err(format!("pass {}: unknown setting '{}' (has: {})", words[0], k, keys.join(", "))),
            None => Ok(()),
        }
    };
    Ok(match words[0] {
        "shade" => {
            known(&["weights", "cuts", "light"])?;
            let (wx, wy) = pair("weights", (0.45, 0.55))?;
            let right = match kv.get("light").copied().unwrap_or("top-left") {
                "top-left" => false,
                "top-right" => true,
                v => return Err(format!("pass shade: light is top-left or top-right, got '{}'", v)),
            };
            Pass::Shade { wx, wy, cuts: pair("cuts", (0.3, 0.75))?, right }
        }
        "despeckle" => {
            known(&["times"])?;
            Pass::Despeckle { times: f("times", 2.0)? as usize }
        }
        "lamp" => {
            known(&["near", "mix", "mix-odd", "far"])?;
            Pass::Lamp { near: f("near", 0.55)?, mix: f("mix", 0.42)?, mix_odd: f("mix-odd", 0.5)?, far: f("far", 0.3)? }
        }
        "lift-dark" => {
            known(&["below"])?;
            Pass::LiftDark { below: f("below", 0.13)? }
        }
        "glints" => {
            known(&["color"])?;
            Pass::Glints { color: c("color", [0xf6, 0xf8, 0xfb])? }
        }
        "sparks" => {
            known(&["color"])?;
            Pass::Sparks { color: c("color", [0xff, 0xd2, 0x5a])? }
        }
        "outline" => {
            known(&["mode", "soften", "tones"])?;
            let selective = match kv.get("mode").copied().unwrap_or("selective") {
                "selective" => true,
                "full" => false,
                v => return Err(format!("pass outline: mode is selective or full, got '{}'", v)),
            };
            Pass::Outline { selective, soften: f("soften", 0.2)?, tones: f("tones", 0.0)? != 0.0 }
        }
        "rim" => {
            known(&["steps", "side", "depth", "ramps"])?;
            let side = match kv.get("side").copied().unwrap_or("right") {
                "right" => (1, 0),
                "left" => (-1, 0),
                "top" => (0, -1),
                "bottom" => (0, 1),
                v => return Err(format!("pass rim: side is right, left, top or bottom, got '{}'", v)),
            };
            let ramps: Vec<String> = kv.get("ramps").map_or(Vec::new(), |v| v.split(',').map(|r| r.to_string()).collect());
            let steps = f("steps", 2.0)?;
            let depth = f("depth", 1.0)?;
            if steps < 1.0 || depth < 1.0 || depth > 3.0 {
                return Err("pass rim: steps is 1 or more, depth 1 to 3 pixels".to_string());
            }
            Pass::Rim { steps: steps as i32, side, depth: depth as i32, ramps }
        }
        "aa" => {
            known(&["mix"])?;
            let m = f("mix", 0.5)?;
            if !(0.0..=1.0).contains(&m) {
                return Err("pass aa: mix is 0 to 1".to_string());
            }
            Pass::Aa { mix: m }
        }
        "clean" => {
            known(&["notches", "perfect", "orphans"])?;
            let on = |k: &str, d: f64| f(k, d).map(|v| v != 0.0);
            Pass::Clean(super::clean::Opts { notches: on("notches", 0.0)?, perfect: on("perfect", 1.0)?, orphans: on("orphans", 1.0)? })
        }
        p => return Err(format!("unknown pass '{}' (shade, despeckle, lamp, lift-dark, glints, sparks, rim, outline, aa, clean)", p)),
    })
}

/// Parses a `.char` file (and the files it names, through `load`).
pub fn parse(text: &str, load: &Loader) -> Result<Sprite, String> {
    parse_with(text, load, &[])
}

/// Parses a `.char` file; a template (`extends`, `slot`, `place`...) is expanded first, with
/// `sets` filling its slots (`template::expand`).
pub fn parse_with(text: &str, load: &Loader, sets: &[(String, String)]) -> Result<Sprite, String> {
    parse_in(text, load, sets, None)
}

/// As `parse_with`, in one of the file's colourways (`palette NAME ...` lines): its ramps replace
/// the drawing's before anything is built from them (the angle sheets keep the new colours).
pub fn parse_in(text: &str, load: &Loader, sets: &[(String, String)], palette: Option<&str>) -> Result<Sprite, String> {
    parse_only(text, load, sets, palette, None)
}

/// As `parse_in`, keeping only some of a model's clips (all when one of `only` is not there, so
/// the caller can say which): the others' stances, a drawing each, are then never drawn.
pub fn parse_only(text: &str, load: &Loader, sets: &[(String, String)], palette: Option<&str>, only: Option<&[String]>) -> Result<Sprite, String> {
    let expanded;
    let text = if super::template::uses_templates(text) {
        expanded = super::template::expand(text, load, sets)?;
        expanded.as_str()
    } else if let Some((k, _)) = sets.first() {
        return Err(format!("--set {}: this file has no slots", k));
    } else {
        text
    };
    // A model is drawn from its ramps' lengths, never their colours (and a palette keeps every
    // ramp's length), so one drawing serves each colourway: shared ones are kept, by text.
    let keep = KEEP.load(std::sync::atomic::Ordering::Relaxed);
    let s = if keep > 0 {
        let key = (text.to_string(), only.map(|o| o.to_vec()));
        let cell = {
            let mut all = SHARED.lock().map_err(|_| "a drawing stopped".to_string())?;
            let (map, order) = all.get_or_insert_with(Default::default);
            match map.get(&key) {
                Some(c) => c.clone(),
                None => {
                    // The oldest kept drawing goes when there are too many (a job still
                    // using it keeps its own handle).
                    let c = Drawn::default();
                    map.insert(key.clone(), c.clone());
                    order.push_back(key);
                    while order.len() > keep {
                        if let Some(old) = order.pop_front() {
                            map.remove(&old);
                        }
                    }
                    c
                }
            }
        };
        // The files the drawing read come with it, so a job that finds it kept still says it
        // read them (`doug build` skips a job whose files have not changed).
        let (s, reads) = cell.get_or_init(|| reading(|| drawn(text, load, only))).clone();
        for r in &reads {
            note_read(r);
        }
        s?
    } else {
        drawn(text, load, only)?
    };
    coloured(s, palette)
}

/// How many drawn models `parse_only` keeps for the colourways and jobs that follow
/// (`share_drawings`; 0: none), and those it keeps, by expanded text and clips asked, oldest first.
static KEEP: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
type Drawn = std::sync::Arc<std::sync::OnceLock<(Result<Sprite, String>, Vec<String>)>>;
type Key = (String, Option<Vec<String>>);
static SHARED: std::sync::Mutex<Option<(HashMap<Key, Drawn>, std::collections::VecDeque<Key>)>> = std::sync::Mutex::new(None);

thread_local! {
    /// The files read on this thread while something listens (`reading`).
    static READS: std::cell::RefCell<Option<Vec<String>>> = const { std::cell::RefCell::new(None) };
}

/// A file `include` or `style` names: one of Doug's own (`doug:NAME`, built into the program:
/// `spec::library`), or the reader's.
/// An included file's text: `doug:NAME` is one built into Doug, else the loader reads it. After
/// the name, `KEY=VALUE` words fill the file's `${KEY}`; a `param KEY DEFAULT` line in the file
/// gives a value when the include gives none, and names what it takes.
fn fetch(load: &Loader, words: &[&str]) -> Result<String, String> {
    let name = words.first().copied().ok_or("include: missing file")?;
    let text = match name.strip_prefix("doug:") {
        Some(n) => crate::spec::library(n).map(|t| t.to_string()).ok_or_else(|| format!("no doug:{} (has: {})", n, crate::spec::library_names()))?,
        None => load(name)?,
    };
    let mut vals: Vec<(String, String)> = Vec::new();
    let mut body = String::with_capacity(text.len());
    for l in text.lines() {
        let w: Vec<&str> = l.split_whitespace().collect();
        if w.first() == Some(&"param") {
            let [_, k, v] = w[..] else { return Err(format!("{}: param KEY DEFAULT", name)) };
            vals.push((k.to_string(), v.to_string()));
        } else {
            body.push_str(l);
            body.push('\n');
        }
    }
    for kv in &words[1..] {
        let (k, v) = kv.split_once('=').ok_or_else(|| format!("include {}: '{}' is not KEY=VALUE", name, kv))?;
        match vals.iter_mut().find(|p| p.0 == k) {
            Some(p) => p.1 = v.to_string(),
            None => {
                let has: Vec<&str> = vals.iter().map(|p| p.0.as_str()).collect();
                return Err(format!("include {}: no '{}' (takes: {})", name, k, if has.is_empty() { "nothing".to_string() } else { has.join(", ") }));
            }
        }
    }
    for (k, v) in &vals {
        body = body.replace(&format!("${{{}}}", k), v);
    }
    Ok(body)
}

/// Says that a file was read (the main file and each one it includes), for whoever listens.
pub fn note_read(path: &str) {
    READS.with(|r| {
        if let Some(v) = r.borrow_mut().as_mut() {
            v.push(path.to_string());
        }
    });
}

/// Runs `f`, returning the files read meanwhile on this thread (they still count for an outer
/// listener).
pub fn reading<R>(f: impl FnOnce() -> R) -> (R, Vec<String>) {
    let outer = READS.with(|r| r.borrow_mut().replace(Vec::new()));
    let out = f();
    let mut read = READS.with(|r| r.borrow_mut().take()).unwrap_or_default();
    if let Some(mut o) = outer {
        o.extend(read.iter().cloned());
        READS.with(|r| *r.borrow_mut() = Some(o));
    }
    read.sort();
    read.dedup();
    (out, read)
}

/// From now on a model is drawn once for every colourway and job that asks for it while it is
/// among the last `keep` drawn (a drawing can take tens of MB, so they are not all kept). 0: each is
/// drawn again, and the kept ones are let go. Returns the earlier `keep`.
pub fn share_drawings(keep: usize) -> usize {
    let was = KEEP.swap(keep, std::sync::atomic::Ordering::Relaxed);
    if keep == 0 {
        if let Ok(mut all) = SHARED.lock() {
            *all = None;
        }
    }
    was
}

/// A file's text read and its model drawn, before any colourway is put in.
fn drawn(text: &str, load: &Loader, only: Option<&[String]>) -> Result<Sprite, String> {
    let mut s = Sprite::default();
    let mut ink_set = false;
    let t = std::time::Instant::now();
    read_into(&mut s, text, load, &mut ink_set, 0)?;
    crate::par::lap("read", t);
    if s.w == 0 || s.h == 0 {
        return Err("missing `sprite NAME WxH` line".to_string());
    }
    // A free colour in place of a ramp's name (`region c gen:#3a7a4a[:steps]`, or a slot set to
    // it): a ramp generated round it, as long as the file's usual ramp, so the style shades it.
    let usual = {
        let mut lens: Vec<usize> = s.ramps.values().map(|r| r.len()).collect();
        lens.sort();
        let mut best = (0usize, 5usize);
        for &l in &lens {
            let n = lens.iter().filter(|&&m| m == l).count();
            if n > best.0 {
                best = (n, l);
            }
        }
        best.1
    };
    let free: Vec<String> = s
        .regions
        .values()
        .filter_map(|r| match r {
            Region::Ramp(n) | Region::Tone(n, _) if n.starts_with("gen:") && !s.ramps.contains_key(n) => Some(n.clone()),
            _ => None,
        })
        .collect();
    for n in free {
        let rest = &n["gen:".len()..];
        let (base, steps) = match rest.rsplit_once(':') {
            Some((b, k)) => (b, k.parse::<usize>().ok().filter(|k| (2..=16).contains(k)).ok_or_else(|| format!("{}: steps is a whole number from 2 to 16", n))?),
            None => (rest, usual),
        };
        let base = super::hex(base).ok_or_else(|| format!("{}: a free colour is gen:#rrggbb or gen:#rrggbb:STEPS", n))?;
        s.ramps.insert(n.clone(), super::ramp::generate(base, steps, 20.0, 0.45, None));
    }
    for (ch, r) in &s.regions {
        if let Region::Ramp(n) | Region::Tone(n, _) = r {
            if !s.ramps.contains_key(n) {
                return Err(format!("region {}: no ramp '{}'", ch, n));
            }
        }
    }
    if let Some(only) = only.filter(|only| s.model.is_some() && only.iter().all(|n| s.clips.iter().any(|c| &c.name == n))) {
        s.clips.retain(|c| only.contains(&c.name));
    }
    let t = std::time::Instant::now();
    crate::model::build(&mut s)?;
    crate::par::lap("model drawn", t);
    Ok(s)
}

/// A drawn sprite in one colourway (none: its own ramps), with its angle sheets, which take the
/// colours, built after.
fn coloured(mut s: Sprite, palette: Option<&str>) -> Result<Sprite, String> {
    if let Some(name) = palette {
        let Some((_, rows)) = s.palettes.iter().find(|(n, _)| n == name).cloned() else {
            let names: Vec<&str> = s.palettes.iter().map(|(n, _)| n.as_str()).collect();
            return Err(format!("no palette '{}' (this file has: {})", name, if names.is_empty() { "none".to_string() } else { names.join(", ") }));
        };
        for (ramp, tones) in rows {
            s.ramps.insert(ramp, tones);
        }
    }
    let t = std::time::Instant::now();
    build_sheets(&mut s)?;
    crate::par::lap("colours and angle sheets", t);
    // Which sheet entry each frame's sheet bones take (drawn poses among them).
    let mut clips = std::mem::take(&mut s.clips);
    for c in clips.iter_mut() {
        anim::snap(c, &s)?;
    }
    s.clips = clips;
    // A picture's char with no key of its own takes the colour of the flat region of that char.
    for p in s.pics.values_mut() {
        for row in &p.rows {
            for ch in row.chars() {
                if let (false, Some(Region::Flat(c))) = (p.keys.contains_key(&ch), s.regions.get(&ch)) {
                    p.keys.insert(ch, *c);
                }
            }
        }
    }
    Ok(s)
}

/// The angle sheets of the bones with `angles=N`: each built from the bone's cells in the main
/// drawing as the style shades them, its approved `angle` blocks put in, and each colour of its
/// entries given a private region char (a flat region), so frames can draw entries on the grid.
fn build_sheets(s: &mut Sprite) -> Result<(), String> {
    for (bone, name, _, _) in &s.pose_blocks {
        if !s.bones.iter().any(|b| &b.name == bone && b.angles > 0) {
            return Err(format!("pose {} {}: no bone '{}' with angles= (a drawn pose joins its angle sheet)", bone, name, bone));
        }
    }
    for (bone, deg, _) in &s.angle_blocks {
        match s.bones.iter().find(|b| &b.name == bone) {
            Some(b) if b.angles > 0 => {
                let step = 360.0 / b.angles as f64;
                if ((deg / step) - (deg / step).round()).abs() > 1e-6 {
                    return Err(format!("angle {} {}: not one of the bone's {} angles (steps of {})", bone, deg, b.angles, step));
                }
            }
            _ => return Err(format!("angle {} {}: no bone '{}' with angles=", bone, deg, bone)),
        }
    }
    if !s.bones.iter().any(|b| b.angles > 0) {
        return Ok(());
    }
    let mut sheets = HashMap::new();
    for (k, b) in s.bones.iter().enumerate() {
        if b.angles == 0 {
            continue;
        }
        // The item at rest: the bone's cells in the main drawing, or in its view (`from=`).
        let g = s.grid(b.view.as_deref()).map_err(|e| format!("bone {}: from={}", b.name, e))?;
        let look = super::style::apply(s, &g, false);
        let w = g.w as i32;
        let rest: Vec<super::sheet::Px> = (0..g.cells.len())
            .filter_map(|i| {
                let (x, y, ch) = (i as i32 % w, i as i32 / w, g.cells[i]);
                let owner = (0..s.bones.len()).rev().find(|&j| anim::matches(s, &s.bones[j].sel, x, y, ch, 0));
                (owner == Some(k)).then(|| look.px[i].map(|c| (x, y, c))).flatten()
            })
            .collect();
        if rest.is_empty() {
            return Err(format!("bone {}: angles= needs its cells in the main drawing (or the view from= names)", b.name));
        }
        let light = s.style.passes.iter().any(|p| matches!(p, super::style::Pass::Shade { right: true, .. }));
        let mut sh = super::sheet::build(&rest, b.pivot, b.tip, b.angles, b.light.then(|| super::sheet::light_dir(light)));
        for (bone, deg, cells) in &s.angle_blocks {
            if bone == &b.name {
                let i = super::sheet::index(b.angles, *deg);
                sh.entries[i] = cells.clone();
                sh.approved[i] = true;
            }
        }
        for (bone, name, deg, cells) in &s.pose_blocks {
            if bone == &b.name {
                if sh.names.contains(name) {
                    return Err(format!("pose {} {}: drawn twice", bone, name));
                }
                sh.entries.push(cells.clone());
                sh.angles.push(*deg);
                sh.names.push(name.clone());
            }
        }
        sheets.insert(k, sh);
    }
    let mut cols: Vec<Rgb> = sheets.values().flat_map(|sh: &super::sheet::Sheet| sh.entries.iter().flatten().map(|p| p.2)).collect();
    cols.sort();
    cols.dedup();
    for c in cols {
        let ch = char::from_u32(0xE000 + s.held_char.len() as u32).ok_or("too many sheet colours")?;
        s.held_char.insert(c, ch);
        s.regions.insert(ch, Region::Flat(c));
    }
    s.sheets = sheets;
    Ok(())
}

fn read_into(s: &mut Sprite, text: &str, load: &Loader, ink_set: &mut bool, depth: usize) -> Result<(), String> {
    if depth > 8 {
        return Err("include nested too deep".to_string());
    }
    // The block being read: the main drawing, a view, or a picture; and the clip being read.
    let mut block: Option<Block> = None;
    let mut rows: Vec<String> = Vec::new();
    let mut clip: Option<Clip> = None;
    let mut model: Option<crate::model::Model> = None;
    // Region chars this file defines: one char named twice in one file is a mistake (the second
    // silently recolours the first); a file that `extends` another may redefine its parent's.
    let mut here: std::collections::HashSet<char> = std::collections::HashSet::new();
    for (n, raw) in text.lines().enumerate() {
        // In a drawing block `#` is a region char: only a line starting with `# ` is a comment.
        let line = if block.is_some() {
            let t = raw.trim();
            if t == "#" || t.starts_with("# ") { "" } else { t }
        } else {
            strip_comment(raw).trim()
        };
        let err = |e: String| format!("line {}: {}", n + 1, e);
        if let Some(b) = &block {
            if line == "end" {
                match block.take() {
                    Some(Block::Rows) => s.rows = std::mem::take(&mut rows),
                    Some(Block::View(v)) => {
                        s.views.insert(v, std::mem::take(&mut rows));
                    }
                    Some(Block::Pic(name, keys)) => {
                        s.pics.insert(name, Pic { keys, rows: std::mem::take(&mut rows) });
                    }
                    Some(Block::Angle(bone, deg, (x0, y0), keys, name)) => {
                        let mut cells = Vec::new();
                        let what = if name.is_some() { "pose" } else { "angle" };
                        for (r, row) in std::mem::take(&mut rows).iter().enumerate() {
                            for (c, ch) in row.chars().enumerate() {
                                if ch == '.' {
                                    continue;
                                }
                                let col = keys.get(&ch).ok_or_else(|| err(format!("{} {} {}: char '{}' has no colour (KEY=COLOUR on the {} line)", what, bone, deg, ch, what)))?;
                                cells.push((x0 + c as i32, y0 + r as i32, *col));
                            }
                        }
                        match name {
                            Some(nm) => s.pose_blocks.push((bone, nm, deg, cells)),
                            None => s.angle_blocks.push((bone, deg, cells)),
                        }
                    }
                    None => {}
                }
            } else if !line.is_empty() {
                // A picture's rows are literal, one char per pixel; a drawing's are run-length.
                match b {
                    Block::Pic(..) | Block::Angle(..) => rows.push(line.trim_matches('"').to_string()),
                    _ => rows.extend(block_rows(line)),
                }
            }
            continue;
        }
        if line.is_empty() {
            continue;
        }
        if let Some(c) = clip.as_mut() {
            if line == "end" {
                let mut c = clip.take().unwrap_or_default();
                anim::finish(&mut c, &s.bones);
                s.clips.push(c);
            } else {
                clip_line(s, c, line).map_err(err)?;
            }
            continue;
        }
        if let Some(m) = model.as_mut() {
            if line == "end" {
                if let Some(p) = m.open_part() {
                    return Err(err(format!("part {}: no `end part` before the model's end", p)));
                }
                m.finish();
                s.model = model.take();
            } else if let Some(file) = line.strip_prefix("include ") {
                // A file of parts (or any model lines), read as if written here.
                let words: Vec<&str> = file.split_whitespace().collect();
                let file = words.first().copied().unwrap_or("");
                let t = fetch(load, &words).map_err(err)?;
                for l in t.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("# ") && *l != "#") {
                    m.line(l).map_err(|e| err(format!("{}: {}", file, e)))?;
                }
            } else {
                m.line(line).map_err(err)?;
            }
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        let arg = |i: usize| words.get(i).copied().ok_or_else(|| err(format!("{}: missing value", words[0])));
        match words[0] {
            "sprite" => {
                s.name = arg(1)?.to_string();
                let (w, h) = arg(2)?.split_once('x').ok_or_else(|| err("size is WxH".to_string()))?;
                s.w = w.parse().map_err(|_| err("size is WxH".to_string()))?;
                s.h = h.parse().map_err(|_| err("size is WxH".to_string()))?;
            }
            "style" | "include" => {
                arg(1)?;
                let t = fetch(load, &words[1..]).map_err(err)?;
                read_into(s, &t, load, ink_set, depth + 1).map_err(|e| format!("{}: {}", arg(1).unwrap_or(""), e))?;
            }
            "ink" => {
                s.style.ink = colour(arg(1)?).map_err(err)?;
                *ink_set = true;
            }
            "pass" => s.style.passes.push(pass(&words[1..]).map_err(err)?),
            "ramp" if words.get(2).map_or(false, |w| w.starts_with("gen=") || w.starts_with("from=")) => {
                // A generated ramp (ramp.rs): gen=#base around a colour, from=#a,#b,... through stops.
                let kv: HashMap<&str, &str> = words[2..].iter().filter_map(|w| w.split_once('=')).collect();
                for k in kv.keys() {
                    if !["gen", "from", "steps", "hue", "sat", "spread"].contains(k) {
                        return Err(err(format!("ramp: unknown option '{}' (gen= or from=, steps=, hue=, sat=, spread=)", k)));
                    }
                }
                let n = |k: &str, d: f64| kv.get(k).map_or(Ok(d), |v| v.parse::<f64>().map_err(|_| err(format!("ramp: {} is a number", k))));
                let steps = n("steps", 7.0)?;
                if !(2.0..=16.0).contains(&steps) || steps.fract() != 0.0 {
                    return Err(err("ramp: steps is a whole number from 2 to 16".to_string()));
                }
                let tones = if let Some(b) = kv.get("gen") {
                    let spread = kv.get("spread").map(|v| v.parse::<f64>()).transpose().map_err(|_| err("ramp: spread is a number".to_string()))?;
                    super::ramp::generate(colour(b).map_err(err)?, steps as usize, n("hue", 20.0)?, n("sat", 0.45)?, spread)
                } else {
                    let stops = kv["from"].split(',').map(colour).collect::<Result<Vec<_>, _>>().map_err(err)?;
                    if stops.len() < 2 {
                        return Err(err("ramp: from= takes 2 or more colours, dark to light".to_string()));
                    }
                    super::ramp::between(&stops, steps as usize)
                };
                if kv.contains_key("gen") {
                    let spread = kv.get("spread").and_then(|v| v.parse::<f64>().ok());
                    s.ramp_gen.insert(arg(1)?.to_string(), (steps as usize, n("hue", 20.0)?, n("sat", 0.45)?, spread));
                }
                s.ramps.insert(arg(1)?.to_string(), tones);
            }
            "glow" => {
                // glow #c ...: colours that give light.
                if words.len() < 2 {
                    return Err(err("glow takes one or more colours, #rrggbb".to_string()));
                }
                for w in &words[1..] {
                    s.glow.push(colour(w).map_err(err)?);
                }
            }
            // A version of the character (`template::variants` reads them).
            "variant" => {}
            "palette" => {
                // palette NAME RAMP=#a,#b,... RAMP=gen:#base ...: a colourway, each ramp given in
                // full (as many steps as it has) or regenerated around a new base with its settings.
                let name = arg(1)?.to_string();
                if s.palettes.iter().any(|(n, _)| *n == name) {
                    return Err(err(format!("palette '{}' is defined twice", name)));
                }
                let mut rows = Vec::new();
                for w in &words[2..] {
                    let (ramp, v) = w.split_once('=').ok_or_else(|| err(format!("palette: '{}' is not RAMP=COLOURS or RAMP=gen:#base", w)))?;
                    let old = s.ramps.get(ramp).ok_or_else(|| err(format!("palette {}: no ramp '{}' above this line", name, ramp)))?;
                    let tones = if let Some(b) = v.strip_prefix("gen:") {
                        let (steps, hue, sat, spread) = *s.ramp_gen.get(ramp).ok_or_else(|| err(format!("palette {}: ramp '{}' is not generated (gen=), so give its colours", name, ramp)))?;
                        super::ramp::generate(colour(b).map_err(err)?, steps, hue, sat, spread)
                    } else {
                        v.split(',').map(colour).collect::<Result<Vec<_>, _>>().map_err(err)?
                    };
                    if tones.len() != old.len() {
                        return Err(err(format!("palette {}: ramp '{}' has {} steps, got {}", name, ramp, old.len(), tones.len())));
                    }
                    rows.push((ramp.to_string(), tones));
                }
                s.palettes.push((name, rows));
            }
            "ramp" => {
                let tones = words[2..].iter().map(|w| colour(w)).collect::<Result<Vec<_>, _>>().map_err(err)?;
                if tones.len() < 2 {
                    return Err(err("a ramp has at least 2 tones".to_string()));
                }
                s.ramps.insert(arg(1)?.to_string(), tones);
            }
            "region" => {
                let ch = one_char(arg(1)?).map_err(err)?;
                if !here.insert(ch) {
                    return Err(err(format!("region '{}' is defined twice in this file", ch)));
                }
                let what = arg(2)?;
                let r = if what.starts_with('#') {
                    Region::Flat(colour(what).map_err(err)?)
                } else if let Some(t) = words.get(3).and_then(|w| w.strip_prefix("tone=")) {
                    Region::Tone(what.to_string(), t.parse().map_err(|_| err("tone is a step number".to_string()))?)
                } else {
                    Region::Ramp(what.to_string())
                };
                s.regions.insert(ch, r);
            }
            "mark" => {
                let (x0, y0) = xy(arg(1)?).map_err(err)?;
                let (x1, y1) = xy(arg(2)?).map_err(err)?;
                s.marks.push(Mark { x0, y0, x1, y1, ch: one_char(arg(3)?).map_err(err)? });
            }
            "glint" => {
                let (x, y) = xy(arg(1)?).map_err(err)?;
                let on = words.get(2).and_then(|w| w.strip_prefix("on=")).map(|v| v.to_string());
                s.glints.push(Glint { x, y, on });
            }
            "lamp" => {
                let (x, y) = arg(1)?.split_once(',').ok_or_else(|| err("lamp X,Y r=R #colour".to_string()))?;
                let (x, y) = (num(x).map_err(err)?, num(y).map_err(err)?);
                let r = num(arg(2)?.strip_prefix("r=").ok_or_else(|| err("lamp X,Y r=R #colour".to_string()))?).map_err(err)?;
                s.lamp = Some(Lamp { x, y, r, c: colour(arg(3)?).map_err(err)? });
            }
            "flicker" => {
                s.flicker.insert(one_char(arg(1)?).map_err(err)?, colour(arg(2)?).map_err(err)?);
            }
            "spark" => {
                let f: usize = arg(1)?.parse().ok().filter(|&f: &usize| f < 2).ok_or_else(|| err("spark 0|1 X,Y".to_string()))?;
                s.sparks[f].push(xy(arg(2)?).map_err(err)?);
            }
            "sparks-need" => s.spark_need = Some(one_char(arg(1)?).map_err(err)?),
            "sheet" => {
                // The value is read from the raw line: it is JSON, which may hold ` # `.
                let key = arg(1)?.to_string();
                let rest = raw.trim().strip_prefix("sheet").unwrap_or("").trim_start();
                let value = rest.strip_prefix(key.as_str()).unwrap_or("").trim();
                s.sheet.push((key, if value.is_empty() { None } else { Some(value.to_string()) }));
            }
            "game" => {
                // game hit=JOINT,... hurt=JOINT,... points=NAME,... hull=N ticks=HZ
                let mut g = s.game.take().unwrap_or_default();
                let list = |w: &str| w.split(',').filter(|c| !c.is_empty()).map(|c| c.to_string()).collect::<Vec<_>>();
                for w in &words[1..] {
                    match w.split_once('=') {
                        Some(("hit", v)) => g.hit = list(v),
                        Some(("hurt", v)) => g.hurt = list(v),
                        Some(("points", v)) => g.points = list(v),
                        Some(("hull", v)) => g.hull = Some(v.parse().ok().filter(|n| (3..=32).contains(n)).ok_or_else(|| err("game hull=N: N is 3 to 32 corners".to_string()))?),
                        Some(("ticks", v)) => g.ticks = Some(v.parse().ok().filter(|n: &f64| (10.0..=500.0).contains(n)).ok_or_else(|| err("game ticks=HZ: the game's ticks a second, 10 to 500".to_string()))?),
                        _ => return Err(err(format!("game: '{}': the settings are hit=JOINT,... hurt=JOINT,... points=NAME,... hull=N ticks=HZ", w))),
                    }
                }
                s.game = Some(g);
            }
            "require" => {
                // require clips A,B,... | require event NAME in A,B,... | require colours N
                let list = |w: &str| w.split(',').filter(|c| !c.is_empty()).map(|c| c.to_string()).collect::<Vec<_>>();
                match &words[1..] {
                    ["clips", names] => s.requires.push((list(names), None)),
                    ["event", name, "in", names] => s.requires.push((list(names), Some(name.to_string()))),
                    ["colours", n] => s.colours = Some(n.parse().ok().filter(|n| (2..=256).contains(n)).ok_or_else(|| err("require colours N: N is 2 to 256".to_string()))?),
                    _ => return Err(err("require clips A,B,... or require event NAME in A,B,... or require colours N".to_string())),
                }
            }
            "lint" => {
                // lint allow RULE TARGET because REASON...
                let why = words.iter().position(|w| *w == "because");
                match (words.get(1).copied(), words.get(2), words.get(3), why) {
                    (Some("allow"), Some(rule), Some(target), Some(k)) if k == 4 && words.len() > 5 => {
                        if !["hue", "motion", "props", "effect", "tile"].contains(rule) {
                            return Err(err(format!("lint allow: the rules that take a reason are hue (a ramp), motion, props and effect (a clip) and tile (a drawing), got '{}'", rule)));
                        }
                        s.lint_allow.push((rule.to_string(), target.to_string(), words[5..].join(" ")));
                    }
                    _ => return Err(err("lint allow hue RAMP because REASON, or lint allow motion|props|effect CLIP because REASON, or lint allow tile DRAWING because REASON".to_string())),
                }
            }
            "rows" => block = Some(Block::Rows),
            "view" => block = Some(Block::View(arg(1)?.to_string())),
            "pic" => {
                let mut keys = HashMap::new();
                for w in &words[2..] {
                    let (k, v) = w.split_once('=').ok_or_else(|| err(format!("pic: expected CHAR=COLOUR, got '{}'", w)))?;
                    keys.insert(one_char(k).map_err(err)?, colour_ref(v, s).map_err(err)?);
                }
                block = Some(Block::Pic(arg(1)?.to_string(), keys));
            }
            "angle" => {
                // angle BONE DEG at=X,Y KEY=COLOUR ...
                let deg = num(arg(2)?).map_err(err)?;
                let mut at = None;
                let mut keys = HashMap::new();
                for w in &words[3..] {
                    let (k, v) = w.split_once('=').ok_or_else(|| err(format!("angle: expected at=X,Y or CHAR=COLOUR, got '{}'", w)))?;
                    if k == "at" {
                        at = Some(xy(v).map_err(err)?);
                    } else {
                        keys.insert(one_char(k).map_err(err)?, colour_ref(v, s).map_err(err)?);
                    }
                }
                let at = at.ok_or_else(|| err("angle BONE DEG at=X,Y KEY=COLOUR ...: at= is required".to_string()))?;
                block = Some(Block::Angle(arg(1)?.to_string(), deg, at, keys, None));
            }
            "pose" => {
                // pose BONE NAME angle=DEG at=X,Y KEY=COLOUR ...: a drawn pose of a sheet bone.
                let usage = "pose BONE NAME angle=DEG at=X,Y KEY=COLOUR ... (rows) end";
                let name = arg(2)?.to_string();
                if name.contains('=') {
                    return Err(err(usage.to_string()));
                }
                let (mut at, mut deg) = (None, None);
                let mut keys = HashMap::new();
                for w in &words[3..] {
                    let (k, v) = w.split_once('=').ok_or_else(|| err(format!("pose: expected angle=, at= or CHAR=COLOUR, got '{}'", w)))?;
                    match k {
                        "at" => at = Some(xy(v).map_err(err)?),
                        "angle" => deg = Some(num(v).map_err(err)?),
                        _ => {
                            keys.insert(one_char(k).map_err(err)?, colour_ref(v, s).map_err(err)?);
                        }
                    }
                }
                let (Some(at), Some(deg)) = (at, deg) else { return Err(err(format!("{}: angle= and at= are required", usage))) };
                block = Some(Block::Angle(arg(1)?.to_string(), deg, at, keys, Some(name)));
            }
            "group" => {
                let (bare, kv) = split_words(&words[2..]);
                if !bare.is_empty() {
                    return Err(err(format!("group: unexpected '{}'", bare[0])));
                }
                s.groups.insert(arg(1)?.to_string(), sel(&[], &kv, &[]).map_err(err)?);
            }
            "bone" => {
                let b = bone(s, &words[1..]).map_err(err)?;
                match s.bones.iter().position(|o| o.name == b.name) {
                    Some(i) => s.bones[i] = b,
                    None => s.bones.push(b),
                }
            }
            "model" => model = Some(crate::model::Model::open(&words[1..], s.w, s.h).map_err(err)?),
            "piece" => {
                let (bare, kv) = split_words(&words[2..]);
                s.pieces.insert(arg(1)?.to_string(), piece(&bare, &kv).map_err(err)?);
            }
            "seam" => {
                // seam A B [ms=80] [tween=3] [ease=E]: a clip `A>B` of the in-betweens from A's
                // last pose to B's first, for a game to play when it cuts from one to the other.
                let (bare, kv) = split_words(&words[1..]);
                for k in kv.keys() {
                    if !["ms", "tween", "ease"].contains(k) {
                        return Err(err(format!("seam: unknown setting '{}' (has: ms, tween, ease)", k)));
                    }
                }
                let [a, b] = bare[..] else { return Err(err("seam FROM TO [ms=80] [tween=3] [ease=in-out]".to_string())) };
                let find = |n: &str| s.clips.iter().find(|c| c.name == n).ok_or_else(|| err(format!("seam: no clip '{}' above this line", n)));
                let (ca, cb) = (find(a)?, find(b)?);
                let ms: f64 = kv.get("ms").map_or(Ok(80.0), |v| v.parse().map_err(|_| err("seam: ms= is a number".to_string())))?;
                let n: usize = kv.get("tween").map_or(Ok(3), |v| v.parse().map_err(|_| err("seam: tween= is a whole number".to_string())))?;
                if !(1..=24).contains(&n) || !(1.0..=2000.0).contains(&ms) {
                    return Err(err("seam: tween= is 1 to 24, ms= 1 to 2000".to_string()));
                }
                let (Some(la), Some(fb)) = (ca.frames.last(), cb.frames.first()) else { return Err(err("seam: a clip with no frames".to_string())) };
                if la.stance.is_none() || fb.stance.is_none() {
                    return Err(err("seam: both clips are a model's (`stance` frames)".to_string()));
                }
                // Each pose as the stance it was going to; nothing happens on these frames.
                let key = |f: &ClipFrame| {
                    let mut f = f.clone();
                    if let Some(p) = f.stance.as_mut() {
                        (p.from, p.e, p.around) = (p.to, 1.0, None);
                        p.trail.clear();
                    }
                    (f.hitstop, f.shake, f.afterimage, f.settle, f.kind) = (0.0, 0, None, None, None);
                    f.events.clear();
                    f.tween = 0;
                    f
                };
                let mut end = key(fb);
                (end.tween, end.ms) = (n + 1, ms / n as f64);
                end.ease = match kv.get("ease") {
                    None | Some(&"in-out") => Some(Ease::InOut),
                    Some(&"linear") => Some(Ease::Linear),
                    Some(&"in") => Some(Ease::In),
                    Some(&"out") => Some(Ease::Out),
                    Some(e) => return Err(err(format!("seam: ease is linear, in, out or in-out, got '{}'", e))),
                };
                let mut c = Clip { name: format!("{}>{}", a, b), frames: vec![key(la), end], looped: false, from: None, breathe: None, weight: None, ..cb.clone() };
                anim::finish(&mut c, &s.bones);
                // The poses of A and B themselves are theirs: only what lies between is kept.
                let k = c.frames.len();
                c.frames = c.frames.drain(..).skip(1).take(k.saturating_sub(2)).collect();
                s.clips.retain(|x| x.name != c.name);
                s.clips.push(c);
            }
            "clip" => {
                let (bare, kv) = split_words(&words[2..]);
                let mut c = Clip { name: arg(1)?.to_string(), ..Clip::default() };
                for k in kv.keys() {
                    if !["canvas", "at", "room", "dirs", "overlap", "weight", "from", "breathe"].contains(k) {
                        return Err(err(format!("clip: unknown setting '{}' (has: canvas, at, room, dirs, overlap, weight, from, breathe)", k)));
                    }
                }
                if let Some(v) = kv.get("breathe") {
                    let m = s.model.as_ref().ok_or_else(|| err("breathe= lifts a model's joint: this file has none above the clip".to_string()))?;
                    let mut w = v.split(',');
                    let j = m.joint(w.next().unwrap_or("")).map_err(err)?;
                    let num = |t: Option<&str>, d: f64| t.map_or(Ok(d), |t| t.parse::<f64>().map_err(|_| err("breathe is JOINT[,MS[,PX]]: a joint, how long a breath lasts and how high it lifts".to_string())));
                    let (ms, px) = (num(w.next(), 2200.0)?, num(w.next(), 1.0)?);
                    if !(200.0..=10000.0).contains(&ms) || !(0.0..=8.0).contains(&px) {
                        return Err(err("breathe: a breath lasts 200 to 10000 ms and lifts 0 to 8 px".to_string()));
                    }
                    c.breathe = Some((j, ms, px));
                }
                if let Some(v) = kv.get("from") {
                    let m = s.model.as_ref().ok_or_else(|| err("from= names a model's stance: this file has none above the clip".to_string()))?;
                    c.from = Some(m.stance(v).map_err(err)?);
                }
                if let Some(v) = kv.get("weight") {
                    let w = anim::Weight::named(v).ok_or_else(|| err("weight is light, medium or heavy".to_string()))?;
                    c.weight = Some(w);
                    if s.model.is_some() && !kv.contains_key("overlap") {
                        c.overlap = w.overlap() / 100.0;
                    }
                }
                if let Some(v) = kv.get("overlap") {
                    if s.model.is_none() {
                        return Err(err("overlap= staggers a model's joints: this file has none above the clip".to_string()));
                    }
                    let n: f64 = v.parse().ok().filter(|n: &f64| (0.0..=60.0).contains(n)).ok_or_else(|| err("overlap is a percent, 0 to 60 (15 to 25 reads as weight)".to_string()))?;
                    c.overlap = n / 100.0;
                }
                if let Some(v) = kv.get("dirs") {
                    if s.model.is_none() {
                        return Err(err("dirs= turns a model: this file has none above the clip".to_string()));
                    }
                    c.dirs = crate::model::ways(v).map_err(err)?;
                }
                if let Some(v) = kv.get("room") {
                    let p: Vec<i32> = v.split(',').map(|n| n.parse::<i32>()).collect::<Result<_, _>>().map_err(|_| err("room is N or L,T,R,B".to_string()))?;
                    c.room = match p[..] {
                        [n] if n >= 0 => (n, n, n, n),
                        [l, t, r, b] if l >= 0 && t >= 0 && r >= 0 && b >= 0 => (l, t, r, b),
                        _ => return Err(err("room is N or L,T,R,B (not negative)".to_string())),
                    };
                }
                if let Some(v) = kv.get("canvas") {
                    let (w, h) = v.split_once('x').ok_or_else(|| err("canvas is WxH".to_string()))?;
                    c.canvas = Some((w.parse().map_err(|_| err("canvas is WxH".to_string()))?, h.parse().map_err(|_| err("canvas is WxH".to_string()))?));
                }
                if let Some(v) = kv.get("at") {
                    c.origin = xy(v).map_err(err)?;
                }
                for b in bare {
                    match b {
                        "loop" => c.looped = true,
                        "floor" => c.floor = true,
                        "steps" if s.model.is_some() => c.steps = true,
                        "steps" => return Err(err("steps lifts a model's feet: this file has none above the clip".to_string())),
                        _ => return Err(err(format!("clip: unknown flag '{}' (loop, floor, steps)", b))),
                    }
                }
                clip = Some(c);
            }
            w => return Err(err(format!("unknown line '{}'", w))),
        }
    }
    if block.is_some() {
        return Err("a rows, view or pic block has no `end`".to_string());
    }
    if model.is_some() {
        return Err("a model has no `end`".to_string());
    }
    if clip.is_some() {
        return Err("a clip has no `end`".to_string());
    }
    Ok(())
}

enum Block {
    Rows,
    View(String),
    Pic(String, HashMap<char, Rgb>),
    /// An approved angle of a bone's sheet: bone, degrees, top-left cell, the chars' colours; with
    /// a name, a drawn pose (`pose` block) at that angle.
    Angle(String, f64, (i32, i32), HashMap<char, Rgb>, Option<String>),
}

/// A line's words split into bare words and `key=value` settings.
fn split_words<'a>(words: &[&'a str]) -> (Vec<&'a str>, HashMap<&'a str, &'a str>) {
    let mut bare = Vec::new();
    let mut kv = HashMap::new();
    for w in words {
        match w.split_once('=') {
            Some((k, v)) => {
                kv.insert(k, v);
            }
            None => bare.push(*w),
        }
    }
    (bare, kv)
}

/// `A-B` (inclusive) or `A`; A may be negative.
fn range(s: &str) -> Result<(i32, i32), String> {
    let p = |v: &str| v.parse::<i32>().map_err(|_| format!("expected a range A-B, got '{}'", s));
    match s.get(1..).and_then(|t| t.find('-')).map(|i| i + 1) {
        Some(i) => Ok((p(&s[..i])?, p(&s[i + 1..])?)),
        None => {
            let v = p(s)?;
            Ok((v, v))
        }
    }
}

/// A colour: `#rrggbb`, or `RAMP:STEP`, a step of one of the sprite's ramps (defined above it).
fn colour_ref(v: &str, s: &Sprite) -> Result<Rgb, String> {
    if v.starts_with('#') {
        return colour(v);
    }
    let (r, k) = v.split_once(':').ok_or_else(|| format!("expected a colour #rrggbb or RAMP:STEP, got '{}'", v))?;
    let ramp = s.ramps.get(r).ok_or_else(|| format!("no ramp '{}' (define ramps above their use)", r))?;
    let k: usize = k.parse().map_err(|_| format!("{}: the step is a whole number", v))?;
    ramp.get(k).copied().ok_or_else(|| format!("{}: ramp '{}' has {} steps", v, r, ramp.len()))
}

/// A selection from a group name (`bare`) and `chars=`, `not=`, `rows=`, `cols=`; `allowed` lists
/// the other settings the line itself reads.
fn sel(bare: &[&str], kv: &HashMap<&str, &str>, allowed: &[&str]) -> Result<Sel, String> {
    for k in kv.keys() {
        if !["chars", "not", "rows", "cols"].contains(k) && !allowed.contains(k) {
            return Err(format!("unknown setting '{}'", k));
        }
    }
    if bare.len() > 1 {
        return Err(format!("one group name at most, got '{}'", bare.join(" ")));
    }
    Ok(Sel {
        group: bare.first().map(|g| g.to_string()),
        chars: kv.get("chars").map(|v| v.to_string()),
        not: kv.get("not").map(|v| v.to_string()),
        rows: kv.get("rows").map(|v| range(v)).transpose()?,
        cols: kv.get("cols").map(|v| range(v)).transpose()?,
    })
}

fn fill(v: Option<&&str>) -> Result<Fill, String> {
    Ok(match v.copied() {
        None | Some("none") => Fill::None,
        Some("below") => Fill::Below,
        Some("side") => Fill::Side,
        Some(c) => Fill::With(one_char(c).map_err(|_| format!("fill is none, below, side or one region char, got '{}'", c))?),
    })
}

fn fxy(s: &str) -> Result<(f64, f64), String> {
    let (a, b) = s.split_once(',').ok_or_else(|| format!("expected X,Y, got '{}'", s))?;
    Ok((num(a)?, num(b)?))
}

/// Where a group follower attaches on the main drawing: the follower cell nearest to its parent's
/// cells (or nearest to the parent bone's pivot when the parent has no matched cells, else the
/// follower's centroid). Lets a group follower track a turning parent bone or `turn` operation.
fn follow_anchor(s: &Sprite, sel: &Sel, to: &str) -> Option<(f64, f64)> {
    if to == "body" {
        return None;
    }
    let g = s.grid(None).ok()?;
    let mut f_pts = Vec::new();
    for (i, &ch) in g.cells.iter().enumerate() {
        let (x, y) = ((i % g.w) as i32, (i / g.w) as i32);
        if ch != super::grid::EMPTY && anim::matches(s, sel, x, y, ch, 0) {
            f_pts.push((x as f64 + 0.5, y as f64 + 0.5));
        }
    }
    if f_pts.is_empty() {
        return None;
    }
    let p_sel = s.bones.iter().find(|b| b.name == to).map(|b| b.sel.clone()).or_else(|| s.groups.get(to).cloned());
    let mut p_pts = Vec::new();
    if let Some(ps) = p_sel {
        for (i, &ch) in g.cells.iter().enumerate() {
            let (x, y) = ((i % g.w) as i32, (i / g.w) as i32);
            if ch != super::grid::EMPTY && anim::matches(s, &ps, x, y, ch, 0) {
                p_pts.push((x as f64 + 0.5, y as f64 + 0.5));
            }
        }
    }
    if !p_pts.is_empty() {
        return f_pts
            .into_iter()
            .min_by(|a, b| {
                let da = p_pts.iter().map(|p| (a.0 - p.0).powi(2) + (a.1 - p.1).powi(2)).fold(f64::INFINITY, f64::min);
                let db = p_pts.iter().map(|p| (b.0 - p.0).powi(2) + (b.1 - p.1).powi(2)).fold(f64::INFINITY, f64::min);
                da.total_cmp(&db)
            });
    }
    if let Some(b) = s.bones.iter().find(|b| b.name == to) {
        return f_pts
            .into_iter()
            .min_by(|a, c| ((a.0 - b.pivot.0).powi(2) + (a.1 - b.pivot.1).powi(2)).total_cmp(&((c.0 - b.pivot.0).powi(2) + (c.1 - b.pivot.1).powi(2))));
    }
    let n = f_pts.len() as f64;
    let sum = f_pts.into_iter().fold((0.0, 0.0), |a, p| (a.0 + p.0, a.1 + p.1));
    Some((sum.0 / n, sum.1 / n))
}

fn piece(bare: &[&str], kv: &HashMap<&str, &str>) -> Result<PieceDef, String> {
    if let Some(w) = bare.iter().find(|w| **w != "smooth") {
        return Err(format!("piece: unexpected '{}' (the only bare word is smooth)", w));
    }
    for k in kv.keys() {
        if !["chars", "rows", "cols", "pivot", "angle", "fill"].contains(k) {
            return Err(format!("piece: unknown setting '{}' (chars, rows, cols, pivot, angle, fill)", k));
        }
    }
    let fill = match kv.get("fill") {
        None => None,
        Some(v) => {
            let p: Vec<&str> = v.split(',').collect();
            if p.len() != 3 {
                return Err("piece fill is X,Y0-Y1,CHAR".to_string());
            }
            let x = p[0].parse().map_err(|_| "piece fill is X,Y0-Y1,CHAR".to_string())?;
            let (y0, y1) = range(p[1])?;
            Some((x, y0, y1, one_char(p[2])?))
        }
    };
    Ok(PieceDef {
        chars: kv.get("chars").ok_or("piece: chars= is required")?.to_string(),
        rows: kv.get("rows").map(|v| range(v)).transpose()?,
        cols: kv.get("cols").map(|v| range(v)).transpose()?,
        pivot: fxy(kv.get("pivot").ok_or("piece: pivot=X,Y is required")?)?,
        angle: kv.get("angle").map_or(Ok(0.0), |v| num(v))?,
        fill,
        smooth: !bare.is_empty(),
    })
}

/// A `bone NAME SEL pivot=X,Y [parent=BONE] [tip=X,Y] [fill=F] [behind] [steady] [planted] [visible=F] [method=M] [angles=N]` line.
fn bone(s: &Sprite, words: &[&str]) -> Result<Bone, String> {
    let name = words.first().ok_or("bone: missing name")?.to_string();
    let (bare, kv) = split_words(&words[1..]);
    let behind = bare.contains(&"behind");
    let steady = bare.contains(&"steady");
    let planted = bare.contains(&"planted");
    if planted && (!kv.contains_key("parent") || kv.contains_key("angles")) {
        return Err(format!("bone {}: planted goes with parent=BONE (its top follows it) and without angles=", name));
    }
    let bare: Vec<&str> = bare.into_iter().filter(|w| !["behind", "steady", "planted"].contains(w)).collect();
    let sel = sel(&bare, &kv, &["pivot", "parent", "tip", "fill", "method", "visible", "angles", "light", "limit", "from"]).map_err(|e| format!("bone {}: {}", name, e))?;
    let view = kv.get("from").map(|v| v.to_string());
    if view.is_some() && !kv.contains_key("angles") {
        return Err(format!("bone {}: from=VIEW goes with angles=N (its sheet is made from that view)", name));
    }
    let light = match kv.get("light").copied() {
        None | Some("turn") => false,
        Some("key") => true,
        Some(v) => return Err(format!("bone {}: light is key (lit side kept toward the light) or turn, got '{}'", name, v)),
    };
    if light && !kv.contains_key("angles") {
        return Err(format!("bone {}: light=key goes with angles=N (it relights the sheet's entries)", name));
    }
    let limit = match kv.get("limit") {
        None => None,
        Some(v) => {
            let e = || format!("bone {}: limit is A0,A1 (degrees from its parent, A0 up to A1), got '{}'", name, v);
            let (a, b) = v.split_once(',').ok_or_else(e)?;
            let (a, b) = (num(a).map_err(|_| e())?, num(b).map_err(|_| e())?);
            if a > b {
                return Err(e());
            }
            Some((a, b))
        }
    };
    let angles = match kv.get("angles") {
        None => 0,
        Some(v) => v.parse::<usize>().ok().filter(|n| (4..=64).contains(n)).ok_or_else(|| format!("bone {}: angles is a whole number from 4 to 64 (16 or 32), got '{}'", name, v))?,
    };
    if let Some(g) = &sel.group {
        if !s.groups.contains_key(g) {
            return Err(format!("bone {}: no group '{}' (define it above the bone)", name, g));
        }
    }
    let pivot = fxy(kv.get("pivot").ok_or_else(|| format!("bone {}: pivot=X,Y is required", name))?)?;
    let visible = match kv.get("visible") {
        None => None,
        Some(v) => Some(num(v).ok().filter(|f| (0.0..=1.0).contains(f)).ok_or_else(|| format!("bone {}: visible is a share from 0 to 1, got '{}'", name, v))?),
    };
    let parent = match kv.get("parent") {
        None => None,
        Some(p) => Some(s.bones.iter().position(|b| b.name == *p && b.name != name).ok_or_else(|| format!("bone {}: no bone '{}' above it (a parent is defined first)", name, p))?),
    };
    let tip = match kv.get("tip") {
        Some(v) => fxy(v)?,
        None => {
            // The owned cell centre farthest from the pivot, in the main drawing.
            let g = s.grid(None).map_err(|e| format!("bone {}: {}", name, e))?;
            let mut best: Option<((f64, f64), f64)> = None;
            for i in 0..g.cells.len() {
                let (x, y) = ((i % g.w) as i32, (i / g.w) as i32);
                if anim::matches(s, &sel, x, y, g.cells[i], 0) {
                    let c = (x as f64 + 0.5, y as f64 + 0.5);
                    let d = (c.0 - pivot.0).hypot(c.1 - pivot.1);
                    if best.map_or(true, |b| d > b.1 + 1e-9) {
                        best = Some((c, d));
                    }
                }
            }
            best.ok_or_else(|| format!("bone {}: its selection takes no cell of the drawing (draw it above the bone, or give tip=X,Y)", name))?.0
        }
    };
    Ok(Bone {
        name,
        sel,
        pivot,
        parent,
        tip,
        fill: fill(kv.get("fill"))?,
        behind,
        steady,
        planted,
        visible,
        method: kv.get("method").map_or(Ok(Method::default()), |m| Method::parse(m))?,
        angles,
        light,
        limit,
        view,
    })
}

/// A bone named on a clip line, by its index.
fn bone_index(s: &Sprite, what: &str, name: Option<&&str>) -> Result<usize, String> {
    let name = name.ok_or_else(|| format!("{}: missing bone name", what))?;
    s.bones.iter().position(|b| b.name == *name).ok_or_else(|| {
        let names: Vec<&str> = s.bones.iter().map(|b| b.name.as_str()).collect();
        format!("{}: no bone '{}' (has: {}; define bones above the clip)", what, name, names.join(", "))
    })
}

/// `smear=C [depth=D]` on a turn, pose or reach line.
fn smear(what: &str, kv: &HashMap<&str, &str>) -> Result<Option<Smear>, String> {
    if kv.contains_key("depth") && !kv.contains_key("smear") {
        return Err(format!("{}: depth= goes with smear=", what));
    }
    kv.get("smear").map(|v| Ok(Smear { ch: one_char(v)?, depth: kv.get("depth").map_or(Ok(0.5), |d| num(d))?, from: 0.0 })).transpose()
}

/// One line inside a `clip` block.
fn clip_line(s: &Sprite, c: &mut Clip, line: &str) -> Result<(), String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    if words[0] == "frame" {
        // frame [KIND] [MS] [settings]: a kind gives a default time.
        let mut i = 1;
        let kind = words.get(1).and_then(|w| anim::Kind::parse(w));
        if kind.is_some() {
            i += 1;
        }
        let ms = match words.get(i).filter(|w| !w.contains('=')) {
            Some(w) => {
                i += 1;
                num(w)?
            }
            None => kind.map(|k| k.ms(c.weight)).ok_or("frame MS: missing duration (or a kind: anticipation, hold, contact, impact, recovery, squash, stretch)")?,
        };
        let (bare, kv) = split_words(&words[i..]);
        if let Some(b) = bare.first() {
            return Err(format!("frame: unexpected '{}'", b));
        }
        const KNOWN: [&str; 8] = ["tween", "ease", "tension", "hitstop", "shake", "event", "from", "settle"];
        if let Some(k) = kv.keys().find(|k| !KNOWN.contains(k)) {
            return Err(format!("frame: unknown setting '{}' ({})", k, KNOWN.join(", ")));
        }
        let tween = kv.get("tween").map_or(Ok(1), |v| v.parse::<usize>().ok().filter(|&n| n >= 1).ok_or("tween is a whole number of frames, at least 1"))?;
        let ease = match kv.get("ease").copied() {
            None => None,
            Some("linear") => Some(Ease::Linear),
            Some("in") => Some(Ease::In),
            Some("out") => Some(Ease::Out),
            Some("in-out") => Some(Ease::InOut),
            Some("hold") => Some(Ease::Hold),
            Some("spline") => Some(Ease::Spline),
            Some("back") => Some(Ease::Back),
            Some(e) => return Err(format!("ease is linear, in, out, in-out, hold, spline or back, got '{}'", e)),
        };
        let tension = match kv.get("tension") {
            None => 0.0,
            Some(v) => {
                if ease != Some(Ease::Spline) {
                    return Err("frame: tension= goes with ease=spline".to_string());
                }
                num(v).ok().filter(|t| (0.0..=1.0).contains(t)).ok_or("frame: tension is from 0 (Catmull-Rom) to 1 (straight)")?
            }
        };
        // `frame impact`: the clip's weight gives the hit-stop and shake it does not.
        let blow = (kind == Some(anim::Kind::Impact)).then(|| c.weight.unwrap_or(anim::Weight::Medium));
        let hitstop = kv.get("hitstop").map_or(Ok(blow.map_or(0.0, |w| w.hitstop())), |v| num(v).ok().filter(|m| *m >= 0.0).ok_or("frame: hitstop is a time in ms"))?;
        let settle = kv.get("settle").map(|v| num(v).ok().filter(|m| *m >= 0.0).ok_or("frame: settle is a time in ms (both settling frames)")).transpose()?;
        let shake = kv.get("shake").map_or(Ok(blow.map_or(0, |w| w.shake())), |v| v.parse::<i32>().map_err(|_| "frame: shake is whole pixels"))?;
        if kv.contains_key("shake") && hitstop == 0.0 {
            return Err("frame: shake= goes with hitstop=".to_string());
        }
        let events: Vec<String> = kv.get("event").map_or(Vec::new(), |v| v.split(',').map(|e| e.to_string()).collect());
        if events.iter().any(|e| e.is_empty() || !e.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')) {
            return Err("frame: event=NAME[,NAME]: letters, digits, - and _".to_string());
        }
        let mut f = ClipFrame { ms, tween, ease, tension, kind, hitstop, settle, shake, events, ..ClipFrame::default() };
        match kv.get("from").copied() {
            None => {}
            Some("previous") => {
                // An edit of the frame before: its operations, shift, view, colours and lamp; the
                // lines that follow change only what they name.
                let p = c.frames.last().ok_or("frame from=previous: there is no frame before")?;
                f.view = p.view.clone();
                f.stance = p.stance.clone();
                f.ops = p.ops.clone();
                f.shift = p.shift;
                f.recolor = p.recolor.clone();
                f.lamp = p.lamp.clone();
                f.inherited = f.ops.len();
            }
            Some(v) => return Err(format!("frame: from is previous, got '{}'", v)),
        }
        c.frames.push(f);
        return Ok(());
    }
    if words[0] == "follow" {
        let (bare, kv) = split_words(&words[1..]);
        let to = kv.get("to").ok_or("follow: to=GROUP, to=BONE or to=body is required")?.to_string();
        if to != "body" && !s.groups.contains_key(&to) && !s.bones.iter().any(|b| b.name == to) {
            return Err(format!("follow: no group or bone '{}' (define it above the clip, or use to=body)", to));
        }
        let lag = kv.get("lag").map_or(Ok(1), |v| v.parse::<usize>().map_err(|_| "follow: lag is a whole number of frames"))?;
        let drag = kv.get("drag").map_or(Ok(0.0), |v| num(v))?;
        if !(0.0..1.0).contains(&drag) {
            return Err("follow: drag is from 0 up to (not including) 1".to_string());
        }
        let spring = match kv.get("f") {
            None => {
                if let Some(k) = ["z", "r", "slack"].iter().find(|k| kv.contains_key(*k)) {
                    return Err(format!("follow: {}= goes with f= (a spring)", k));
                }
                None
            }
            Some(f) => {
                if kv.contains_key("lag") || kv.contains_key("drag") {
                    return Err("follow: a spring (f=) has no lag= or drag=: it lags in ms by itself".to_string());
                }
                let f = num(f).ok().filter(|f| *f > 0.0).ok_or("follow: f is a frequency in Hz, over 0")?;
                let z = kv.get("z").map_or(Ok(0.5), |v| num(v).ok().filter(|z| *z >= 0.0).ok_or("follow: z is a damping, 0 or more"))?;
                let r = kv.get("r").map_or(Ok(0.0), |v| num(v))?;
                Some(anim::Spring { f, z, r })
            }
        };
        let slack = kv.get("slack").map_or(Ok(3.0), |v| num(v).ok().filter(|v| *v >= 0.0).ok_or("follow: slack is pixels, 0 or more"))?;
        let behind = bare.contains(&"behind");
        let bare: Vec<&str> = bare.into_iter().filter(|w| *w != "behind").collect();
        let f_sel = sel(&bare, &kv, &["to", "lag", "drag", "fill", "f", "z", "r", "slack"])?;
        let anchor = follow_anchor(s, &f_sel, &to);
        c.follows.push(Follow { sel: f_sel, to, lag, drag, fill: fill(kv.get("fill"))?, behind, spring, slack, anchor });
        return Ok(());
    }
    let before_yaw = c.frames.iter().rev().find_map(|f| f.stance.as_ref().map(|p| p.yaw)).unwrap_or(0.0);
    let f = c.frames.last_mut().ok_or_else(|| format!("'{}' before the clip's first `frame MS`", words[0]))?;
    let (bare, kv) = split_words(&words[1..]);
    let arg = |i: usize| words.get(i).copied().ok_or_else(|| format!("{}: missing value", words[0]));
    match words[0] {
        "view" => f.view = Some(arg(1)?.to_string()),
        "stance" => {
            // stance NAME [yaw=DEG] [trail=JOINT,...]: the model in that stance; the yaw is the
            // frame before's unless given.
            let m = s.model.as_ref().ok_or("stance: this file has no model block above the clip")?;
            let i = m.stance(arg(1)?)?;
            let (bare, kv) = split_words(&words[2..]);
            if let Some(w) = bare.first().or_else(|| kv.keys().find(|k| !["yaw", "trail"].contains(*k))) {
                return Err(format!("stance: unexpected '{}' (yaw=, trail=)", w));
            }
            let yaw = match kv.get("yaw") {
                Some(v) => num(v)?,
                None => before_yaw,
            };
            let trail = kv.get("trail").map_or(Ok(Vec::new()), |v| v.split(',').map(|j| m.joint(j)).collect::<Result<_, _>>())?;
            c.home.get_or_insert(yaw);
            f.stance = Some(crate::model::Posed { from: i, to: i, e: 1.0, yaw, trail, around: None });
        }
        "move" => {
            let (dx, dy) = xy(kv.get("by").ok_or("move: by=DX,DY is required")?)?;
            let behind = bare.contains(&"behind");
            let bare: Vec<&str> = bare.into_iter().filter(|w| *w != "behind").collect();
            put(f, Op::Move { sel: sel(&bare, &kv, &["by", "fill"])?, dx, dy, fill: fill(kv.get("fill"))?, behind });
        }
        "cut" => put(f, Op::Cut { sel: sel(&bare, &kv, &["fill"])?, fill: fill(kv.get("fill"))? }),
        "turn" => {
            let about = fxy(kv.get("about").ok_or("turn: about=X,Y is required")?)?;
            let angle = num(kv.get("angle").ok_or("turn: angle=DEGREES is required")?)?;
            let smear = smear("turn", &kv)?;
            let behind = bare.contains(&"behind");
            let bare: Vec<&str> = bare.into_iter().filter(|w| *w != "behind").collect();
            let method = kv.get("method").map_or(Ok(Method::default()), |m| Method::parse(m))?;
            put(f, Op::Turn { sel: sel(&bare, &kv, &["about", "angle", "fill", "smear", "depth", "method"])?, about, angle, fill: fill(kv.get("fill"))?, smear, behind, method });
        }
        "pose" | "reach" => {
            let what = words[0];
            let bone = bone_index(s, what, bare.first())?;
            let behind = bare.contains(&"behind");
            if let Some(b) = bare.iter().skip(1).find(|w| **w != "behind") {
                return Err(format!("{}: unexpected '{}'", what, b));
            }
            let allowed: &[&str] = if what == "pose" { &["angle", "by", "smear", "depth", "use"] } else { &["to", "bend", "smear", "depth", "use"] };
            if let Some(k) = kv.keys().find(|k| !allowed.contains(k)) {
                return Err(format!("{}: unknown setting '{}' (has: {})", what, k, allowed.join(", ")));
            }
            let smear = smear(what, &kv)?;
            if let Some(u) = kv.get("use") {
                f.force.retain(|p| p.0 != bone);
                f.force.push((bone, u.to_string()));
            }
            if what == "pose" {
                if !kv.contains_key("angle") && !kv.contains_key("by") && smear.is_none() && !behind && !kv.contains_key("use") {
                    return Err("pose: angle=DEGREES, by=DX,DY, smear=C, use=NAME or behind is required".to_string());
                }
                let angle = kv.get("angle").map_or(Ok(0.0), |v| num(v))?;
                let by = kv.get("by").map_or(Ok((0, 0)), |v| xy(v))?;
                put(f, Op::Pose { bone, angle, by, smear, behind });
            } else {
                let to_v = kv.get("to").ok_or("reach: to=X,Y or to=BONE is required")?;
                let (to, onto) = match fxy(to_v) {
                    Ok(p) => (p, None),
                    Err(_) => ((0.0, 0.0), Some(bone_index(s, "reach to", Some(to_v))?)),
                };
                let bend = match kv.get("bend").copied() {
                    None => None,
                    Some("+") => Some(1),
                    Some("-") => Some(-1),
                    Some(b) => return Err(format!("reach: bend is + or -, got '{}'", b)),
                };
                put(f, Op::Reach { bone, to, onto, bend, smear, behind });
            }
        }
        "set" => {
            let to = kv.get("to").ok_or("set: to=CHAR is required")?;
            let to = if *to == "." { super::grid::EMPTY } else { one_char(to)? };
            put(f, Op::Set { sel: sel(&bare, &kv, &["to"])?, to });
        }
        "shift" => f.shift = xy(arg(1)?)?,
        "afterimage" => {
            // afterimage N COLOUR: the N frames before, as fading copies behind this one.
            let n = arg(1)?.parse::<usize>().ok().filter(|n| (1..=8).contains(n)).ok_or("afterimage N COLOUR: N is 1 to 8 frames")?;
            f.afterimage = Some(anim::Afterimage { n, c: colour_ref(arg(2)?, s)? });
        }
        "recolor" => f.recolor.push((one_char(arg(1)?)?, colour_ref(arg(2)?, s)?)),
        "lamp" => {
            if arg(1)? == "none" {
                f.lamp = Some(None);
            } else {
                let (x, y) = fxy(arg(1)?)?;
                let r = num(kv.get("r").ok_or("lamp X,Y r=R COLOUR")?)?;
                f.lamp = Some(Some(Lamp { x, y, r, c: colour_ref(arg(3)?, s)? }));
            }
        }
        "dissolve" => {
            let edge = kv.get("edge").map(|v| colour_ref(v, s)).transpose()?;
            f.dissolve = Some((num(arg(1)?)?, edge));
        }
        "under" | "back" | "over" | "fx" => {
            // on=JOINT|ground [rest=X,Y,Z]: placed on the model; its points are pixels from there.
            let rest: Vec<&str> = words[1..].iter().copied().filter(|w| !w.starts_with("on=") && !w.starts_with("rest=")).collect();
            let pin = match (kv.get("on"), kv.get("rest")) {
                (None, None) => None,
                (None, Some(_)) => return Err("rest= goes with on=JOINT".to_string()),
                (Some(j), r) => {
                    let m = s.model.as_ref().ok_or("on= places an item on a model: this file has none above the clip")?;
                    let joint = if *j == "ground" { None } else { Some(m.joint(j)?) };
                    let at = match r {
                        Some(r) => {
                            let v: Vec<f64> = r.split(',').map(num).collect::<Result<_, _>>()?;
                            <[f64; 3]>::try_from(v).map_err(|_| "rest is X,Y,Z, a point of the model as at rest".to_string())?
                        }
                        None => joint.map_or([0.0; 3], |j| m.joints[j].at),
                    };
                    Some((joint, at))
                }
            };
            let mut rest = rest;
            if pin.is_some() && !rest.iter().any(|w| w.contains(',') && !w.contains('=')) {
                rest.push("0,0");
            }
            let it = item(s, &rest)?;
            let list = match words[0] {
                "under" => &mut f.under,
                "back" => &mut f.back,
                "over" => &mut f.over,
                _ => &mut f.fx,
            };
            list.push(it);
            let i = list.len() - 1;
            if let Some((joint, at)) = pin {
                if f.stance.is_none() {
                    return Err("on= goes below the frame's `stance`".to_string());
                }
                f.pins.push(crate::model::Pin { list: words[0].to_string(), i, joint, at });
            }
        }
        w => return Err(format!("unknown clip line '{}' (frame, follow, view, move, cut, set, turn, pose, reach, shift, afterimage, recolor, lamp, dissolve, under, back, over, fx)", w)),
    }
    Ok(())
}

/// Adds an operation to a frame; in a frame edited from the one before (`from=previous`), it
/// replaces the inherited operation on the same part (the same selection, or the same bone's pose
/// or reach) instead.
fn put(f: &mut ClipFrame, op: Op) {
    let bone = |o: &Op| match o {
        Op::Pose { bone, .. } | Op::Reach { bone, .. } => Some(*bone),
        _ => None,
    };
    let target = |o: &Op| match (o, &op) {
        (Op::Move { sel: a, .. } | Op::Cut { sel: a, .. } | Op::Set { sel: a, .. } | Op::Turn { sel: a, .. }, Op::Move { sel: b, .. } | Op::Cut { sel: b, .. } | Op::Set { sel: b, .. } | Op::Turn { sel: b, .. }) => a == b,
        _ => bone(o).is_some() && bone(o) == bone(&op),
    };
    match (0..f.inherited.min(f.ops.len())).find(|&j| target(&f.ops[j])) {
        Some(j) => f.ops[j] = op,
        None => f.ops.push(op),
    }
}

/// A drawn item: its kind, then points `X,Y`, colours (`#rrggbb`, `RAMP:STEP`), names, settings.
fn item(s: &Sprite, words: &[&str]) -> Result<Item, String> {
    let kind = *words.first().ok_or("missing item kind")?;
    let mut pts = Vec::new();
    let mut cols = Vec::new();
    let mut names = Vec::new();
    let mut kv = HashMap::new();
    for w in &words[1..] {
        if let Some((k, v)) = w.split_once('=') {
            kv.insert(k, v);
        } else if w.starts_with('#') || w.contains(':') {
            cols.push(colour_ref(w, s)?);
        } else if w.contains(',') {
            pts.push(fxy(w)?);
        } else {
            names.push(*w);
        }
    }
    let known = |keys: &[&str]| -> Result<(), String> {
        match kv.keys().find(|k| !keys.contains(k)) {
            Some(k) => Err(format!("{}: unknown setting '{}'", kind, k)),
            None => Ok(()),
        }
    };
    let pt = |i: usize| pts.get(i).copied().ok_or_else(|| format!("{}: expected {} point(s) X,Y", kind, i + 1));
    let col = |i: usize| cols.get(i).copied().ok_or_else(|| format!("{}: expected a colour", kind));
    let n = |k: &str, d: Option<f64>| -> Result<f64, String> {
        match kv.get(k) {
            Some(v) => num(v),
            None => d.ok_or_else(|| format!("{}: {}= is required", kind, k)),
        }
    };
    let opt_col = |k: &str| kv.get(k).map(|v| colour_ref(v, s)).transpose();
    let name = || names.first().map(|v| v.to_string()).ok_or_else(|| format!("{}: expected a name", kind));
    let lanes = |k: &str| -> Result<Vec<Lane>, String> {
        match kv.get(k) {
            None => Ok(Vec::new()),
            Some(v) => v
                .split(',')
                .map(|l| match l.split_once('/') {
                    Some((a, b)) => Ok(Lane { c: colour_ref(a, s)?, even: Some(colour_ref(b, s)?) }),
                    None => Ok(Lane { c: colour_ref(l, s)?, even: None }),
                })
                .collect(),
        }
    };
    Ok(match kind {
        "dots" => {
            known(&[])?;
            Item::Dots { c: col(0)?, pts: pts.clone() }
        }
        "line" => {
            known(&["beside", "offset", "every"])?;
            Item::Line { a: pt(0)?, b: pt(1)?, c: col(0)?, beside: opt_col("beside")?, offset: n("offset", Some(0.0))? as i32, every: n("every", Some(1.0))? as usize }
        }
        "strip" => {
            known(&["width", "lanes", "lanes2"])?;
            let l = lanes("lanes")?;
            if l.is_empty() {
                return Err("strip: lanes= is required".to_string());
            }
            Item::Strip { a: pt(0)?, b: pt(1)?, width: n("width", None)?, lanes: l, lanes2: lanes("lanes2")? }
        }
        "pic" => {
            known(&[])?;
            let nm = name()?;
            if !s.pics.contains_key(&nm) {
                return Err(format!("pic: no picture '{}' (define it above its use)", nm));
            }
            let (x, y) = pt(0)?;
            Item::Pic { name: nm, x, y }
        }
        "piece" => {
            known(&["angle"])?;
            let nm = name()?;
            if !s.pieces.contains_key(&nm) {
                return Err(format!("piece: no piece '{}' (define it above its use)", nm));
            }
            let (x, y) = pt(0)?;
            Item::Piece { name: nm, x, y, angle: n("angle", Some(0.0))? }
        }
        "held" => {
            known(&["angle"])?;
            let nm = name()?;
            if !s.bones.iter().any(|b| b.name == nm && b.angles > 0) {
                return Err(format!("held: no bone '{}' with angles= (define it above its use)", nm));
            }
            let (x, y) = pt(0)?;
            Item::Held { bone: nm, x, y, angle: n("angle", Some(0.0))? }
        }
        "disc" => {
            known(&["r", "pad", "colours", "stops"])?;
            let (x, y) = pt(0)?;
            let colours = kv.get("colours").ok_or("disc: colours= is required")?.split(',').map(|v| colour_ref(v, s)).collect::<Result<Vec<_>, _>>()?;
            let stops = match kv.get("stops") {
                None => Vec::new(),
                Some(v) => v.split(',').map(num).collect::<Result<Vec<_>, _>>()?,
            };
            Item::Disc { x, y, r: n("r", None)?, pad: n("pad", Some(0.0))?, colours, stops }
        }
        "arc" => {
            known(&["r", "from", "to", "width", "inner"])?;
            let (x, y) = pt(0)?;
            let c = col(0)?;
            Item::Arc { x, y, r: n("r", None)?, from: n("from", None)?, to: n("to", None)?, c, width: n("width", Some(1.0))?, inner: opt_col("inner")?.unwrap_or(c) }
        }
        "ring" => {
            known(&["r"])?;
            let (x, y) = pt(0)?;
            let r = kv.get("r").ok_or("ring: r=R or r=RX,RY is required")?;
            let (rx, ry) = if r.contains(',') { fxy(r)? } else { (num(r)?, num(r)?) };
            Item::Ring { x, y, rx, ry, c: col(0)?, dotted: names.contains(&"dotted") }
        }
        "burst" => {
            known(&["r", "tip", "core"])?;
            let (x, y) = pt(0)?;
            let c = col(0)?;
            Item::Burst { x, y, r: n("r", None)?, c, tip: opt_col("tip")?.unwrap_or(c), core: opt_col("core")?.unwrap_or(c) }
        }
        "puff" => {
            known(&["r", "inner"])?;
            let (x, y) = pt(0)?;
            let c = col(0)?;
            Item::Puff { x, y, r: n("r", None)?, c, inner: opt_col("inner")?.unwrap_or(c) }
        }
        "pillar" => {
            known(&["edge"])?;
            let ((x0, y0), (x1, y1)) = (pt(0)?, pt(1)?);
            let core = col(0)?;
            Item::Pillar { x0, y0, x1, y1, core, edge: opt_col("edge")?.unwrap_or(core) }
        }
        k => return Err(format!("unknown item '{}' (dots, line, strip, pic, piece, disc, arc, ring, burst, puff, pillar)", k)),
    })
}

/// A frame as text: its colours, one letter each in order of first use, then its rows.
/// Byte-identical text means pixel-identical frames.
pub fn pixel_text(f: &Frame) -> String {
    const KEYS: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!$%&()*+,-/:;<=>?@[]^_{|}~";
    let mut key: Vec<(Rgb, char)> = Vec::new();
    let mut rows = String::new();
    for y in 0..f.h {
        for x in 0..f.w {
            rows.push(match f.px[y * f.w + x] {
                None => '.',
                Some(c) => match key.iter().find(|k| k.0 == c) {
                    Some(k) => k.1,
                    None => {
                        let k = KEYS.chars().nth(key.len()).unwrap_or('?');
                        key.push((c, k));
                        k
                    }
                },
            });
        }
        rows.push('\n');
    }
    let mut out = format!("size {}x{}\n", f.w, f.h);
    for (c, k) in &key {
        out.push_str(&format!("color {} {}\n", k, hex_of(*c)));
    }
    out.push_str("rows\n");
    out.push_str(&rows);
    out.push_str("end\n");
    out
}

/// A clip's frames as text: a header, then each frame's duration and pixel text.
pub fn clip_text(name: &str, frames: &[(f64, Frame)]) -> String {
    let mut out = format!("clip {} frames={}\n", name, frames.len());
    for (i, (ms, f)) in frames.iter().enumerate() {
        out.push_str(&format!("frame {} ms={}\n", i, ms));
        out.push_str(&pixel_text(f));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_line_says_what_a_scene_reads() {
        let none = |_: &str| Err("no files".to_string());
        let read = |line: &str| super::parse_only(&format!("sprite s 4x4\nregion a #808080\n{}\nrows\n....\n.aa.\n.aa.\n....\nend\n", line), &none, &[], None, None);
        let g = read("game hit=hand.R hurt=head,chest points=tip hull=6 ticks=60").unwrap().game.unwrap();
        assert_eq!(g, crate::sprite::Game { hit: vec!["hand.R".into()], hurt: vec!["head".into(), "chest".into()], points: vec!["tip".into()], hull: Some(6), ticks: Some(60.0) });
        assert!(read("sprite s 4x4").unwrap().game.is_none(), "no game line, no game");
        assert!(read("game hull=2").is_err() && read("game ticks=5").is_err() && read("game hits=a").is_err());
    }

    #[test]
    fn only_the_asked_clips_of_a_model_are_drawn() {
        let text = "sprite s 12x12\nramp r #101010 #808080\nmodel\n  joint hips 0,4,0\n  solid hips r ball 0,4,0 r=3\n  stance a\n  stance b\n  move hips 0,2,0\n  show main\nend\nclip one\nframe 50\n  stance a\nend\nclip two\nframe 50\n  stance b\nend\n";
        let none = |_: &str| Err("no files".to_string());
        let names = |only: &[&str]| -> Vec<String> {
            let only: Vec<String> = only.iter().map(|n| n.to_string()).collect();
            super::parse_only(text, &none, &[], None, Some(&only)).unwrap().clips.iter().map(|c| c.name.clone()).collect()
        };
        assert_eq!(names(&["two"]), ["two"]);
        assert_eq!(names(&["two", "three"]), ["one", "two"]);
    }

    #[test]
    fn a_piece_takes_smooth_and_no_other_bare_word() {
        let parse = |line: &str| {
            let words: Vec<&str> = line.split(' ').collect();
            let (bare, kv) = split_words(&words);
            piece(&bare, &kv)
        };
        assert!(!parse("chars=s pivot=1,2").unwrap().smooth);
        assert!(parse("chars=s pivot=1,2 smooth").unwrap().smooth);
        assert!(parse("chars=s pivot=1,2 smoth").is_err());
    }

    #[test]
    fn an_approved_angle_block_replaces_its_entry_and_frames_draw_it() {
        let text = "sprite t 9x9\nregion s #808080\nrows\n.\n.\n.\n.\n4. s\n4. s\n4. s\n4. s\nend\n\
            bone b chars=s pivot=4.5,4.5 angles=4\n\
            angle b 90 at=1,4 a=#808080\naaa\nend\n\
            clip c\nframe 100\n  pose b angle=90\nframe 100\n  pose b angle=100\nend\n";
        let s = parse(text, &|_: &str| Err("none".to_string())).expect("parses");
        let sh = &s.sheets[&0];
        assert!(sh.approved[1] && !sh.approved[2]);
        assert_eq!(sh.entries[1], vec![(1, 4, [128, 128, 128]), (2, 4, [128, 128, 128]), (3, 4, [128, 128, 128])]);
        // Both frames take entry 1 (100 degrees is within 0.6 of a step of 90).
        assert_eq!(s.clips[0].frames.iter().map(|f| f.snap.clone()).collect::<Vec<_>>(), vec![vec![(0, 1)], vec![(0, 1)]]);
        let g = anim::pose(&s, &s.clips[0].frames[1], (0, 0, 0, 0)).expect("poses");
        let row: String = g.cells[4 * 9..5 * 9].iter().map(|&c| if c == '.' { '.' } else { 'x' }).collect();
        assert_eq!(row, ".xxx.....");
        // An angle that is not one of the sheet's is refused.
        let bad = text.replace("angle b 90", "angle b 80");
        assert!(parse(&bad, &|_: &str| Err("none".to_string())).is_err());
    }

    #[test]
    fn comments_keep_colours() {
        assert_eq!(strip_comment("region y #ffb347   # the eye"), "region y #ffb347  ");
        assert_eq!(strip_comment("# a note"), "");
        assert_eq!(strip_comment("#ffb347"), "#ffb347");
    }

    #[test]
    fn pasted_rows_read_as_written() {
        assert_eq!(block_rows("\"\", \"12. 4h\", \"10. 8h\","), vec!["", "12. 4h", "10. 8h"]);
        assert_eq!(block_rows("8. 5h k"), vec!["8. 5h k"]);
    }

    #[test]
    fn a_small_sprite_renders() {
        let text = "sprite dot 5x4\nink #000000\npass shade\npass outline mode=full\nramp r #100000 #200000 #300000 #400000\nregion a r\nrows\n.\n. 3a\n. 3a\nend\n";
        let s = parse(text, &|_| Err("no files".to_string())).unwrap();
        let t = pixel_text(&s.render(None, false).unwrap());
        assert!(t.starts_with("size 5x4\ncolor a #000000\n"), "{}", t);
        assert!(t.contains("rows\n.aaa.\n"), "{}", t);
    }

    #[test]
    fn a_glow_colour_stays_lit_at_night() {
        let text = "sprite g 2x1\nregion a #406080\nregion b #6fe8ff\nglow #6fe8ff\nrows\nab\nend\n";
        let s = parse(text, &|_| Err("no files".to_string())).unwrap();
        let f = s.render(None, false).unwrap();
        let cx = super::super::lint::Ctx::of(&s);
        let night = super::super::light::relight(&f, &cx, &super::super::light::Light::preset("night").unwrap());
        assert_eq!(night.px[1], Some([0x6f, 0xe8, 0xff]));
        assert_ne!(night.px[0], f.px[0]);
    }

    #[test]
    fn a_palette_recolours_its_ramps_and_keeps_the_rest() {
        let text = "sprite p 3x1\nramp r #100000 #200000\nramp g gen=#406040 steps=3\nregion a r tone=1\nregion b g tone=0\nregion c #0000ff\n\
            palette blue r=#000010,#000020 g=gen:#404080\nrows\nabc\nend\n";
        let load = |_: &str| Err("no files".to_string());
        let plain = parse(text, &load).unwrap().render(None, false).unwrap();
        let blue = parse_in(text, &load, &[], Some("blue")).unwrap().render(None, false).unwrap();
        assert_eq!(plain.px[0], Some([0x20, 0, 0]));
        assert_eq!(blue.px[0], Some([0, 0, 0x20]));
        assert_ne!(plain.px[1], blue.px[1]);
        assert_eq!(blue.px[2], Some([0, 0, 0xff]));
        let e = parse_in(text, &load, &[], Some("red")).unwrap_err();
        assert!(e.contains("no palette 'red'") && e.contains("blue"), "{}", e);
    }

    #[test]
    fn a_palette_row_must_match_its_ramps_length() {
        let text = "sprite p 1x1\nramp r #100000 #200000\nregion a r\npalette x r=#000010\nrows\na\nend\n";
        let e = parse(text, &|_| Err("no files".to_string())).unwrap_err();
        assert!(e.contains("has 2 steps, got 1"), "{}", e);
    }

    #[test]
    fn aa_softens_a_stair_elbow_with_a_ramp_step() {
        let text = "sprite st 6x5\nink #000000\nregion a #000000\nramp r #202020 #606060 #a0a0a0\nregion b r tone=2\n\
            pass outline mode=full\npass aa mix=0.5\nrows\n.\n3. 2b\n. 4b\n. 4b\n.\nend\n";
        let s = parse(text, &|_| Err("no files".to_string())).unwrap();
        let f = s.render(None, false).unwrap();
        // (2,1) is the stair's elbow: the drawing right of it and under it, nothing left or above.
        assert_eq!(f.px[1 * f.w + 2], Some([0x60, 0x60, 0x60]));
        // A straight run of the line stays ink.
        assert_eq!(f.px[0 * f.w + 3], Some([0, 0, 0]));
    }

    #[test]
    fn a_clip_poses_shifts_and_draws() {
        let text = "sprite dot 4x3\nink #000000\nregion a #ff0000\nregion b #00ff00\nramp g #101010 #202020\n\
pic hand x=g:1\nx\nend\ngroup top rows=0-0\nrows\n. a\n. b\nend\n\
clip wave canvas=6x4 at=1,1 loop\nframe 100\n  move top by=1,0\nframe 50\n  set chars=b to=a\n  shift 0,-1\n  over pic hand 0,0\nend\n";
        let s = parse(text, &|_| Err("no files".to_string())).unwrap();
        let f = super::super::anim::render_clip(&s, "wave").unwrap();
        assert_eq!(f.len(), 2);
        let t = clip_text("wave", &f);
        // Frame 0: the top cell moved right, nothing filled behind it.
        assert!(t.contains("frame 0 ms=100\nsize 6x4\ncolor a #ff0000\ncolor b #00ff00\nrows\n......\n...a..\n..b...\n......\nend\n"), "{}", t);
        // Frame 1: both cells red, shifted up a row; the hand at (0, 0) moves with the shift and is
        // outlined in ink where it meets nothing.
        assert!(t.contains("frame 1 ms=50\nsize 6x4\ncolor a #000000\ncolor b #202020\ncolor c #ff0000\nrows\nabc...\n.ac...\n......\n......\nend\n"), "{}", t);
    }

    #[test]
    fn a_clip_turns_tweens_and_makes_room() {
        // A 3-cell bar standing up from a pivot at its bottom cell, turned a quarter right over two
        // tweened frames, with a cell of room on the right so the turned bar fits.
        let text = "sprite bar 2x3\nregion s #ffffff\nregion z #888888\nrows\ns\ns\ns\nend\ngroup bar chars=s\n\
clip swing room=0,0,2,0\nframe 100\nframe 60 tween=2 ease=out\n  turn bar about=0.5,2.5 angle=90 smear=z\nend\n";
        let s = parse(text, &|_| Err("no files".to_string())).unwrap();
        assert_eq!(s.clips[0].frames.len(), 3);
        let f = super::super::anim::render_clip(&s, "swing").unwrap();
        let rows = |k: usize| f[k].1.px.chunks(f[k].1.w).map(|r| r.iter().map(|p| match p { None => '.', Some(c) if c[0] == 255 => 's', Some(_) => 'z' }).collect::<String>()).collect::<Vec<_>>().join("/");
        assert_eq!(rows(0), "s./s./s.");
        // The canvas is the sprite's size: the bar turned flat runs off its right edge into the room.
        assert_eq!(rows(2), "../../ss");
        // The in-between (ease out: 67.5 degrees) shows the smear over the arc swept so far.
        assert_eq!(rows(1), "zz/.z/ss");
        // Unknown settings are refused.
        assert!(parse("sprite a 1x1\nclip c\nframe 1 tween=0\nend\n", &|_| Err(String::new())).is_err());
        assert!(parse("sprite a 1x1\nclip c\nframe 1 ease=bounce\nend\n", &|_| Err(String::new())).is_err());
        assert!(parse("sprite a 1x1\nclip c\nfollow chars=a to=nothing\nframe 1\nend\n", &|_| Err(String::new())).is_err());
    }
}
