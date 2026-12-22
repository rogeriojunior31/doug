// `doug make`: a sprite drawn and checked at once. The pictures, the GIFs and the report, computed
// here; the command line and the MCP server write or send them.

use crate::board::{board, Cell, Strip};
use crate::review::{self, Todo};
use crate::sprite::lint::{Ctx, Grade};
use crate::sprite::{anim, Frame, Sprite};

pub struct Clip {
    pub name: String,
    pub frames: usize,
    pub ms: f64,
    /// Its GIF; empty when none was asked for.
    pub gif: Vec<u8>,
}

impl Clip {
    /// The GIF's file name.
    pub fn file(&self) -> String {
        format!("{}.gif", self.name.replace(['/', '\\', ':'], "_"))
    }
}

/// The file name of a turned clip's board.
pub fn ways_file(clip: &str) -> String {
    format!("{}-ways.png", clip.replace(['/', '\\', ':'], "_"))
}

pub struct Made {
    name: String,
    size: (usize, usize),
    model: bool,
    /// The main drawing.
    pub main: Frame,
    /// Every view and every clip's pictures.
    pub look: Frame,
    /// The pixels found, marked; None when no check found pixels.
    pub fix: Option<Frame>,
    /// Each clip made with `dirs=`: its name and every way's pictures, a strip a way.
    pub ways: Vec<(String, Frame)>,
    pub clips: Vec<Clip>,
    pub todo: Vec<Todo>,
    pub worst: Grade,
}

/// The longest side of a board, in pixels: what an agent's image reader takes without shrinking it.
const SIDE: usize = 1560;

/// Draws and checks a sprite: the clips named, or all. `gifs`: also each clip's GIF, enlarged
/// `scale` times (by its size when None).
pub fn make(s: &Sprite, only: Option<&[String]>, gifs: bool, scale: Option<usize>) -> Result<Made, String> {
    let names: Vec<String> = s.clip_names(only);
    let cx = Ctx::of(s);
    let seen = review::look(s, &cx, &names)?;
    let todo = review::todos(s, &cx, &seen, &names)?;
    let mut strips = vec![Strip { title: "VIEWS".to_string(), cells: Vec::new(), still: false }];
    for l in seen.iter().filter(|l| l.clip.is_none() && !l.label.ends_with("(odd)")) {
        if let Some(f) = &l.frame {
            strips[0].cells.push(Cell { label: l.label.trim_start_matches("drawing ").to_string(), frame: f, marks: Vec::new() });
        }
    }
    let mut clips = Vec::new();
    // A clip seen from several ways is one strip here, a picture a way, and a board of its own.
    let way = |n: &str| s.clips.iter().find(|c| c.name == n).and_then(|c| c.way.clone());
    let many = |base: &str| names.iter().filter(|n| way(n).is_some_and(|w| w.0 == base)).count() > 1;
    let mut turned: Vec<(String, Vec<Strip>)> = Vec::new();
    for n in &names {
        let way = way(n).filter(|w| many(&w.0));
        let mut cells: Vec<Cell> = Vec::new();
        for l in &seen {
            // A picture held over several frames is shown once, as `1-2`.
            if let (Some((c, Some(k))), Some(f)) = (&l.clip, &l.frame) {
                if c == n {
                    match cells.last_mut().filter(|c| c.frame == f) {
                        Some(c) => c.label = format!("{}-{}", c.label.split('-').next().unwrap_or(""), k),
                        None => cells.push(Cell { label: k.to_string(), frame: f, marks: Vec::new() }),
                    }
                }
            }
        }
        // A long clip shows an even choice of its pictures.
        let (all, most) = (cells.len(), if way.is_some() { 8 } else { 24 });
        if all > most {
            let keep: Vec<usize> = (0..most).map(|i| i * (all - 1) / (most - 1)).collect();
            let mut k = 0;
            cells.retain(|_| {
                k += 1;
                keep.contains(&(k - 1))
            });
        }
        if let Some((base, way)) = way {
            if turned.last().map_or(true, |t| t.0 != base) {
                turned.push((base.clone(), Vec::new()));
                strips.push(Strip { title: base.clone(), cells: Vec::new(), still: false });
            }
            if let (Some(c), Some(strip)) = (cells.get(cells.len() / 2), strips.last_mut()) {
                strip.cells.push(Cell { label: way.clone(), frame: c.frame, marks: Vec::new() });
            }
            if let Some(t) = turned.last_mut() {
                t.1.push(Strip { title: way, cells, still: true });
            }
        } else {
            strips.push(Strip { title: n.clone(), cells, still: true });
        }
        let frames = anim::render_clip(s, n)?;
        let (w, h) = frames.first().map_or((1, 1), |f| (f.1.w, f.1.h));
        let gif = if gifs { crate::io::gif(&frames, scale.unwrap_or((320 / w.max(h).max(1)).clamp(1, 10))) } else { Vec::new() };
        clips.push(Clip { name: n.clone(), frames: frames.len(), ms: frames.iter().map(|f| f.0).sum(), gif });
    }
    let look = board(&strips, SIDE, SIDE, 8);
    let ways = turned.iter().map(|(n, t)| (n.clone(), board(t, SIDE, SIDE, 8))).collect();
    // The pixels found, one picture a rule.
    let marked: Vec<Cell> = todo
        .iter()
        .filter_map(|t| {
            let (i, cells) = t.worst.as_ref().filter(|w| !w.1.is_empty())?;
            let l = &seen[*i];
            let label = format!("{} {}", t.rule, l.label.trim_start_matches("drawing ").trim_start_matches("clip ").replace("frame ", ""));
            Some(Cell { label, frame: l.frame.as_ref()?, marks: cells.clone() })
        })
        .take(6)
        .collect();
    let fix = (!marked.is_empty()).then(|| board(&[Strip { title: "TO FIX".to_string(), cells: marked, still: false }], SIDE, SIDE, 12));
    let worst = todo.iter().map(|t| t.grade).max().unwrap_or(Grade::Ok);
    Ok(Made { name: s.name.clone(), size: (s.w, s.h), model: s.model.is_some(), main: s.render(None, false)?, look, fix, ways, clips, todo, worst })
}

/// Several made sprites' main drawings side by side: a cast. Those of one size share a box, so
/// their sizes compare.
pub fn cast(all: &[(String, Made)]) -> Frame {
    let cells = all.iter().map(|(n, m)| Cell { label: n.clone(), frame: &m.main, marks: Vec::new() }).collect();
    let still = all.windows(2).all(|w| w[0].1.size == w[1].1.size);
    board(&[Strip { title: "CAST".to_string(), cells, still }], SIDE, SIDE, 8)
}

impl Made {
    /// The report to read. `at` gives a written file's path; None when nothing was written.
    pub fn text(&self, at: Option<&dyn Fn(&str) -> String>) -> String {
        let mut out = format!("{} {}x{}: {}\n", self.name, self.size.0, self.size.1, self.worst.word());
        if let Some(at) = at {
            out.push_str(&format!("  look at  {}\n", at("look.png")));
        }
        if !self.clips.is_empty() {
            let each: Vec<String> = self.clips.iter().map(|c| format!("{} ({} frames, {:.0} ms)", c.name, c.frames, c.ms)).collect();
            out.push_str(&format!("  {}: {}\n", if at.is_some() { "a GIF each" } else { "clips" }, each.join(", ")));
            // One whole path, to give to whoever asked for the drawing.
            if let Some(at) = at {
                out.push_str(&format!("  as       {}\n", at(&self.clips[0].file())));
            }
        }
        for (n, _) in &self.ways {
            if let Some(at) = at {
                out.push_str(&format!("  {} from every way  {}\n", n, at(&ways_file(n))));
            }
        }
        if let (Some(at), Some(_)) = (at, &self.fix) {
            out.push_str(&format!("  marked   {}\n", at("fix.png")));
        }
        for (i, t) in self.todo.iter().enumerate() {
            let parts = if t.parts.is_empty() { String::new() } else { format!(" (in {})", t.parts.join(", ")) };
            out.push_str(&format!("{}. {} {}: {}{}\n", i + 1, t.grade.word(), t.rule, t.what(), parts));
            if !t.places.is_empty() {
                out.push_str(&format!("   where: {}\n", t.places.join("; ")));
            }
            if !t.solids.is_empty() {
                out.push_str(&format!("   on: {}\n", t.solids.join("; ")));
            }
            for n in t.notes.iter().take(3) {
                out.push_str(&format!("   found: {}\n", n));
            }
            out.push_str(&format!("   fix: {}\n", t.fix(self.model)));
        }
        if self.worst != Grade::Fail {
            out.push_str(&format!("nothing fails{}\n", if self.todo.is_empty() { "" } else { "; warnings are worth a look, not always a change" }));
        }
        out
    }

    /// The report as one line of JSON.
    pub fn json(&self, file: &str, at: &dyn Fn(&str) -> String) -> String {
        let str = |s: &str| {
            let mut o = String::new();
            crate::adapt::json::put_str(&mut o, s);
            o
        };
        let list = |v: &[String]| format!("[{}]", v.iter().map(|p| str(p)).collect::<Vec<_>>().join(","));
        let todo: Vec<String> = self
            .todo
            .iter()
            .map(|t| {
                format!(
                    "{{\"rule\":{},\"grade\":{},\"what\":{},\"where\":{},\"in\":{},\"on\":{},\"found\":{},\"fix\":{}}}",
                    str(t.rule), str(t.grade.word()), str(t.what()), list(&t.places), list(&t.parts), list(&t.solids), list(&t.notes), str(t.fix(self.model))
                )
            })
            .collect();
        let clips: Vec<String> = self.clips.iter().map(|c| format!("{{\"name\":{},\"frames\":{},\"ms\":{:.0},\"gif\":{}}}", str(&c.name), c.frames, c.ms, str(&at(&c.file())))).collect();
        format!(
            "{{\"file\":{},\"sprite\":{},\"size\":[{},{}],\"result\":{},\"look\":{},\"fix\":{},\"clips\":[{}],\"todo\":[{}]}}",
            str(file), str(&self.name), self.size.0, self.size.1, str(self.worst.word()), str(&at("look.png")),
            if self.fix.is_some() { str(&at("fix.png")) } else { "null".to_string() }, clips.join(","), todo.join(",")
        )
    }
}
