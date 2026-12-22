// The live page (`doug live`): what the browser asks and is told, a character as the page draws it,
// and the notes a person leaves on a pixel for the agent. Computes only: `cli/live.rs` holds the
// files, the socket and the clock.

use crate::adapt::json::{self, Json};
use crate::board::{board, Cell, Strip};
use crate::review;
use crate::sprite::lint::{Ctx, Grade};
use crate::sprite::{anim, Frame, Sprite};

pub const HTML: &str = include_str!("live/page.html");
pub const CSS: &str = include_str!("live/page.css");
pub const JS: &str = include_str!("live/page.js");

/// The most a request's head and body may hold.
const HEAD: usize = 16 * 1024;
const BODY: usize = 64 * 1024;

/// Pictures side by side in a strip's sheet.
const COLS: usize = 16;

pub fn obj(kv: Vec<(&str, Json)>) -> Json {
    Json::Obj(kv.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

pub fn text(s: &str) -> Json {
    Json::Str(s.to_string())
}

pub fn num(n: usize) -> Json {
    Json::Num(n as f64)
}

/// One request of the browser.
#[derive(Debug, Default, PartialEq)]
pub struct Ask {
    pub method: String,
    pub path: String,
    query: Vec<(String, String)>,
    pub host: String,
    pub token: String,
    pub body: String,
}

impl Ask {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.query.iter().find(|q| q.0 == key).map(|q| q.1.as_str())
    }
}

/// `a%20b+c` as `a b c`.
fn plain(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |k: usize| b.get(k).and_then(|c| (*c as char).to_digit(16));
        match (b[i], hex(i + 1), hex(i + 2)) {
            (b'%', Some(h), Some(l)) => {
                out.push((h * 16 + l) as u8);
                i += 2;
            }
            (b'+', ..) => out.push(b' '),
            (c, ..) => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Reads one HTTP request; None when it is not one, or is too big.
pub fn read_ask(r: &mut impl std::io::BufRead) -> Option<Ask> {
    use std::io::{BufRead, Read};
    let mut head = r.by_ref().take(HEAD as u64);
    let mut line = String::new();
    head.read_line(&mut line).ok()?;
    let mut w = line.split_whitespace();
    let (method, target) = (w.next()?.to_string(), w.next()?.to_string());
    let (path, query) = target.split_once('?').unwrap_or((&target, ""));
    let query = query.split('&').filter(|q| !q.is_empty()).map(|q| q.split_once('=').unwrap_or((q, ""))).map(|(k, v)| (plain(k), plain(v))).collect();
    let mut ask = Ask { method, path: plain(path), query, ..Ask::default() };
    let mut long = 0;
    loop {
        line.clear();
        if head.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let l = line.trim_end();
        if l.is_empty() {
            break;
        }
        let Some((k, v)) = l.split_once(':') else { continue };
        match k.to_ascii_lowercase().as_str() {
            "host" => ask.host = v.trim().to_string(),
            "x-doug" => ask.token = v.trim().to_string(),
            "content-length" => long = v.trim().parse().ok().filter(|n| *n <= BODY)?,
            _ => {}
        }
    }
    let mut body = vec![0; long];
    r.read_exact(&mut body).ok()?;
    ask.body = String::from_utf8(body).ok()?;
    Some(ask)
}

/// Whether the page itself asks: another site's page reaches this port under its own host name.
pub fn from_here(ask: &Ask, port: u16) -> bool {
    ["127.0.0.1", "localhost"].iter().any(|h| ask.host == format!("{}:{}", h, port))
}

/// The head of a reply. `lasting`: the browser may keep it.
pub fn head(status: u16, kind: &str, long: Option<usize>, lasting: bool) -> String {
    let word = match status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        _ => "Error",
    };
    format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\n{}Cache-Control: {}\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'\r\nConnection: close\r\n\r\n",
        status,
        word,
        kind,
        long.map_or(String::new(), |n| format!("Content-Length: {}\r\n", n)),
        if lasting { "private, max-age=86400, immutable" } else { "no-store" },
    )
}

/// One drawing, or one clip, as the page gets it: a sheet of its pictures and each one's time.
fn strip(name: &str, drawing: bool, looped: bool, frames: &[(f64, Frame)], faults: &dyn Fn(usize) -> Json) -> Json {
    let (w, h) = frames.first().map_or((1, 1), |f| (f.1.w, f.1.h));
    let sheet = crate::io::tile(&frames.iter().map(|f| &f.1).collect::<Vec<_>>(), COLS, 0, None);
    obj(vec![
        ("name", text(name)),
        ("drawing", Json::Bool(drawing)),
        ("loop", Json::Bool(looped)),
        ("w", num(w)),
        ("h", num(h)),
        ("cols", num(COLS.min(frames.len()))),
        ("png", Json::Str(format!("data:image/png;base64,{}", crate::mcp::base64(&crate::io::frame_png(&sheet, 1))))),
        ("frames", Json::Arr(frames.iter().enumerate().map(|(i, f)| obj(vec![("ms", Json::Num(f.0)), ("faults", faults(i))])).collect())),
    ])
}

/// A drawing's name in what `review::look` saw; None for a clip's.
fn drawing_name(l: &review::Seen) -> Option<&str> {
    l.clip.is_none().then(|| l.label.trim_start_matches("drawing "))
}

/// A character as the page shows it: every drawing and clip, and what to fix with its places.
pub fn sprite_json(s: &Sprite) -> Result<Json, String> {
    let names = s.clip_names(None);
    let cx = Ctx::of(s);
    let seen = review::look(s, &cx, &names)?;
    let todo = review::todos(s, &cx, &seen, &names)?;
    let faults = |i: usize| {
        let here = todo.iter().flat_map(|t| t.spots.iter().filter(move |p| p.0 == i).map(move |p| (t, &p.1)));
        Json::Arr(here.map(|(t, cells)| {
            let cells = cells.iter().take(400).map(|c| Json::Arr(vec![Json::Num(c.0 as f64), Json::Num(c.1 as f64)])).collect();
            obj(vec![("rule", text(t.rule)), ("grade", text(t.grade.word())), ("cells", Json::Arr(cells))])
        }).collect())
    };
    let mut strips = Vec::new();
    for (i, l) in seen.iter().enumerate() {
        if let (Some(name), Some(f)) = (drawing_name(l).filter(|n| !n.ends_with("(odd)")), &l.frame) {
            strips.push(strip(name, true, false, &[(0.0, f.clone())], &|_| faults(i)));
        }
    }
    for n in &names {
        let first = seen.iter().position(|l| l.clip.as_ref().is_some_and(|c| &c.0 == n && c.1 == Some(0)));
        let looped = s.clips.iter().any(|c| &c.name == n && c.looped);
        strips.push(strip(n, false, looped, &anim::render_clip(s, n)?, &|k| first.map_or(Json::Arr(Vec::new()), |i| faults(i + k))));
    }
    // Where a fault is looked at first: its worst picture.
    let go = |t: &review::Todo| {
        let l = &seen[t.worst.as_ref().map(|w| w.0).or(t.spots.first().map(|p| p.0))?];
        let (name, drawing, k) = match &l.clip {
            Some((c, k)) => (c.as_str(), false, k.unwrap_or(0)),
            None => (drawing_name(l)?.trim_end_matches(" (odd)"), true, 0),
        };
        Some(obj(vec![("strip", text(name)), ("drawing", Json::Bool(drawing)), ("frame", num(k))]))
    };
    let list = |v: &[String]| Json::Arr(v.iter().map(|s| text(s)).collect());
    let fix = todo.iter().map(|t| {
        obj(vec![
            ("rule", text(t.rule)),
            ("grade", text(t.grade.word())),
            ("what", text(t.what())),
            ("where", list(&t.places)),
            // The solids, as the file writes them, are for the agent.
            ("on", list(&t.parts)),
            ("notes", list(&t.notes[..t.notes.len().min(3)])),
            ("fix", text(t.fix(s.model.is_some()))),
            ("go", go(t).unwrap_or(Json::Null)),
        ])
    });
    let worst = todo.iter().map(|t| t.grade).max().unwrap_or(Grade::Ok);
    Ok(obj(vec![
        ("name", text(&s.name)),
        ("size", Json::Arr(vec![num(s.w), num(s.h)])),
        ("result", text(worst.word())),
        ("strips", Json::Arr(strips)),
        ("todo", Json::Arr(fix.collect())),
    ]))
}

/// A scene as the page shows it: one strip.
pub fn scene_json(name: &str, frames: &[(f64, Frame)]) -> Json {
    let (w, h) = frames.first().map_or((1, 1), |f| (f.1.w, f.1.h));
    obj(vec![
        ("name", text(name)),
        ("size", Json::Arr(vec![num(w), num(h)])),
        ("result", text("ok")),
        ("strips", Json::Arr(vec![strip("scene", false, true, frames, &|_| Json::Arr(Vec::new()))])),
        ("todo", Json::Arr(Vec::new())),
    ])
}

/// A picture without the empty space round it.
pub fn trim(f: &Frame) -> Frame {
    let on: Vec<(usize, usize)> = (0..f.px.len()).filter(|&i| f.px[i].is_some()).map(|i| (i % f.w, i / f.w)).collect();
    let (Some(x0), Some(x1), Some(y0), Some(y1)) = (on.iter().map(|c| c.0).min(), on.iter().map(|c| c.0).max(), on.iter().map(|c| c.1).min(), on.iter().map(|c| c.1).max()) else { return f.clone() };
    let px = (y0..=y1).flat_map(|y| (x0..=x1).map(move |x| (x, y))).map(|(x, y)| f.px[y * f.w + x]).collect();
    Frame { w: x1 - x0 + 1, h: y1 - y0 + 1, px }
}

/// What a person wrote about some pixels of a picture, or of several in a row.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Note {
    pub id: usize,
    /// The drawing's or the clip's name.
    pub strip: String,
    pub drawing: bool,
    pub frame: usize,
    /// The last frame it is about: `frame` when it is one.
    pub to: usize,
    /// The pixels, on the picture, as runs: row, first and last column. None: the whole picture.
    pub area: Vec<[i32; 3]>,
    pub text: String,
    /// The version of the file it was written on.
    pub version: Option<usize>,
    /// What was done about it; None while it waits.
    pub answer: Option<String>,
}

/// The runs of an area as JSON gives them; None when they are not runs, or are too many.
pub fn read_area(j: Option<&Json>) -> Option<Vec<[i32; 3]>> {
    let Some(j) = j else { return Some(Vec::new()) };
    let runs = j.as_arr()?.iter().map(|r| {
        let n: Vec<i32> = r.as_arr()?.iter().filter_map(|n| n.as_i64()).filter(|n| (0..10_000).contains(n)).map(|n| n as i32).collect();
        (n.len() == 3 && n[1] <= n[2]).then(|| [n[0], n[1], n[2]])
    }).collect::<Option<Vec<_>>>()?;
    (runs.len() <= 5000 && runs.iter().map(|r| (r[2] - r[1] + 1) as usize).sum::<usize>() <= 1_000_000).then_some(runs)
}

fn cells_of(area: &[[i32; 3]]) -> Vec<(i32, i32)> {
    area.iter().flat_map(|r| (r[1]..=r[2]).map(move |x| (x, r[0]))).collect()
}

/// The notes in a notes.json.
pub fn read_notes(file: &str) -> Result<Vec<Note>, String> {
    let j = json::parse(file)?;
    let whole = |n: &Json, k: &str| n.get(k).and_then(|v| v.as_i64()).filter(|v| (0..1_000_000).contains(v)).map(|v| v as usize);
    j.get("notes").and_then(|v| v.as_arr()).ok_or("no 'notes' list")?.iter().map(|n| {
        let word = |k: &str| n.get(k).and_then(|v| v.as_str()).map(|v| v.to_string());
        Ok(Note {
            id: whole(n, "id").ok_or("a note has no 'id'")?,
            strip: word("strip").ok_or("a note has no 'strip'")?,
            drawing: n.get("drawing").and_then(|v| v.as_bool()).unwrap_or(false),
            frame: whole(n, "frame").unwrap_or(0),
            to: whole(n, "to").unwrap_or(0).max(whole(n, "frame").unwrap_or(0)),
            area: read_area(n.get("area")).ok_or("a note's 'area' is not runs of [row, from, to]")?,
            text: word("text").ok_or("a note has no 'text'")?,
            version: whole(n, "version"),
            answer: word("answer"),
        })
    }).collect()
}

pub fn notes_json(notes: &[Note]) -> Json {
    Json::Arr(notes.iter().map(|n| {
        let mut kv = vec![("id", num(n.id)), ("strip", text(&n.strip)), ("drawing", Json::Bool(n.drawing)), ("frame", num(n.frame))];
        if n.to > n.frame {
            kv.push(("to", num(n.to)));
        }
        if !n.area.is_empty() {
            kv.push(("area", Json::Arr(n.area.iter().map(|r| Json::Arr(r.iter().map(|v| Json::Num(*v as f64)).collect())).collect())));
        }
        kv.push(("text", text(&n.text)));
        kv.extend(n.version.map(|v| ("version", num(v))));
        kv.extend(n.answer.as_ref().map(|a| ("answer", text(a))));
        obj(kv)
    }).collect())
}

/// The notes that wait, as the agent reads them, and their pixels marked on one picture. `s` is
/// None for a scene, or a file that does not read now.
pub fn told(s: Option<&Sprite>, notes: &[Note]) -> (String, Option<Frame>) {
    let mut out = String::new();
    let mut seen: Vec<(String, Frame, Vec<(i32, i32)>)> = Vec::new();
    for n in notes.iter().filter(|n| n.answer.is_none()) {
        let place = if n.drawing { format!("drawing {}", n.strip) } else if n.to > n.frame { format!("clip {} frames {}-{}", n.strip, n.frame, n.to) } else { format!("clip {} frame {}", n.strip, n.frame) };
        let cells = cells_of(&n.area);
        let spot = s.map(|s| review::spot(s, &n.strip, n.drawing, n.frame, &cells));
        let mut more = Vec::new();
        match spot {
            Some(Some(p)) => {
                more.extend(p.on.map(|c| if cells.len() == 1 { format!("pixel {},{} of the drawing", c.0, c.1) } else { format!("{} pixels, from {},{} to {},{} of the drawing", cells.len(), c.0, c.1, c.2, c.3) }));
                if !p.solids.is_empty() {
                    more.push(format!("on {}", p.solids.join("; ")));
                }
                if !p.materials.is_empty() {
                    more.push(format!("material {}", p.materials.join(", ")));
                }
                // Only the area's edge is marked: what is in it stays to see.
                let all: std::collections::HashSet<_> = cells.iter().copied().collect();
                let edge: Vec<_> = cells.iter().copied().filter(|&(x, y)| [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| !all.contains(&(x + d.0, y + d.1)))).collect();
                seen.push((format!("NOTE {} F{}", n.id, n.frame), p.frame, edge.clone()));
                // Of several frames, also the middle one and the last.
                let mut others = vec![(n.frame + n.to) / 2, n.to];
                others.dedup();
                for k in others.into_iter().filter(|k| *k > n.frame) {
                    seen.extend(s.and_then(|s| review::spot(s, &n.strip, n.drawing, k, &[])).map(|p| (format!("NOTE {} F{}", n.id, k), p.frame, edge.clone())));
                }
            }
            Some(None) => more.push("this picture is no longer in the file".to_string()),
            None if cells.is_empty() => {}
            None => {
                let (x, y) = (cells.iter().map(|c| c.0), cells.iter().map(|c| c.1));
                more.push(format!("{} pixels of the picture, from {},{} to {},{}", cells.len(), x.clone().min().unwrap_or(0), y.clone().min().unwrap_or(0), x.max().unwrap_or(0), y.max().unwrap_or(0)));
            }
        }
        let more = if more.is_empty() { String::new() } else { format!(" ({})", more.join(", ")) };
        out.push_str(&format!("note {}, {}{}: {}\n", n.id, place, more, n.text.replace('\n', " ")));
    }
    let cells: Vec<Cell> = seen.iter().take(9).map(|(l, f, m)| Cell { label: l.clone(), frame: f, marks: m.clone() }).collect();
    let pic = (!cells.is_empty()).then(|| board(&[Strip { title: "NOTES OF THE USER".to_string(), cells, still: false }], 1560, 1560, 12));
    (out, pic)
}

/// What a version changed of the one before, in a few words: the clips, else the drawing.
pub fn changed(before: Option<&str>, now: &str) -> String {
    // Each clip's lines, and under "" all the others.
    let parts = |t: &str| {
        let mut out: Vec<(String, String)> = vec![(String::new(), String::new())];
        let mut clip = 0;
        for l in t.lines().map(|l| l.trim_end()).filter(|l| !l.is_empty() && !l.starts_with("# ")) {
            if let (0, Some(name)) = (clip, l.strip_prefix("clip ").and_then(|r| r.split_whitespace().next())) {
                out.push((name.to_string(), String::new()));
                clip = out.len() - 1;
            }
            out[clip].1.push_str(l);
            out[clip].1.push('\n');
            if l == "end" {
                clip = 0;
            }
        }
        out
    };
    let Some(before) = before.map(parts) else { return "first".to_string() };
    let now = parts(now);
    let was = |n: &str| before.iter().find(|p| p.0 == n).map(|p| &p.1);
    let new: Vec<&str> = now.iter().filter(|p| was(&p.0).is_none()).map(|p| p.0.as_str()).collect();
    let other: Vec<&str> = now.iter().filter(|p| !p.0.is_empty() && was(&p.0).is_some_and(|w| *w != p.1)).map(|p| p.0.as_str()).collect();
    let some = |all: &[&str]| if all.len() > 1 { format!("{} +{}", all[0], all.len() - 1) } else { all[0].to_string() };
    if !new.is_empty() {
        format!("new {}", some(&new))
    } else if was("") != Some(&now[0].1) {
        "drawing".to_string()
    } else if !other.is_empty() {
        some(&other)
    } else if before.len() > now.len() {
        "fewer clips".to_string()
    } else {
        "words".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(s: &str) -> Option<Ask> {
        read_ask(&mut std::io::BufReader::new(s.as_bytes()))
    }

    #[test]
    fn reads_a_request() {
        let a = ask("POST /api/note?file=a%20b.char&x=1 HTTP/1.1\r\nHost: 127.0.0.1:4100\r\nX-Doug: t\r\nContent-Length: 4\r\n\r\n{\"a\"").unwrap();
        assert_eq!((a.method.as_str(), a.path.as_str(), a.get("file"), a.get("y")), ("POST", "/api/note", Some("a b.char"), None));
        assert_eq!((a.token.as_str(), a.body.as_str()), ("t", "{\"a\""));
        assert!(from_here(&a, 4100) && !from_here(&a, 4101));
    }

    #[test]
    fn refuses_what_is_not_one() {
        assert_eq!(ask(""), None);
        assert_eq!(ask("GET / HTTP/1.1\r\nHost: a"), None, "cut off");
        assert_eq!(ask("GET / HTTP/1.1\r\nContent-Length: 99999999\r\n\r\n"), None, "too big a body");
        assert_eq!(ask(&format!("GET / HTTP/1.1\r\nA: {}\r\n\r\n", "a".repeat(HEAD))), None, "too big a head");
        let other = ask("GET / HTTP/1.1\r\nHost: evil.example:4100\r\n\r\n").unwrap();
        assert!(!from_here(&other, 4100));
    }

    #[test]
    fn a_version_says_what_it_changed() {
        let sketch = "sprite a 4x4\nrows\n4.\nend\n";
        let idle = format!("{}\nclip idle loop\nframe 100\nend\n", sketch);
        let both = format!("{}clip walk loop\nframe 100\nend\n", idle);
        assert_eq!(changed(None, sketch), "first");
        assert_eq!(changed(Some(sketch), &idle), "new idle");
        assert_eq!(changed(Some(&idle), &both), "new walk");
        assert_eq!(changed(Some(&both), &both.replacen("100", "120", 1)), "idle");
        assert_eq!(changed(Some(&both), &both.replace("100", "120")), "idle +1");
        assert_eq!(changed(Some(&both), &both.replace("4.", ". a 2.")), "drawing");
        assert_eq!(changed(Some(&both), &idle), "fewer clips");
        assert_eq!(changed(Some(&idle), &format!("# hi\n{}", idle)), "words");
    }

    #[test]
    fn notes_come_back_as_written() {
        let all = vec![
            Note { id: 1, strip: "walk".into(), frame: 3, to: 6, area: vec![[4, 5, 9], [5, 5, 5]], text: "a \"b\"\nc".into(), version: Some(2), ..Note::default() },
            Note { id: 2, strip: "main".into(), drawing: true, text: "d".into(), answer: Some("done".into()), ..Note::default() },
        ];
        let file = json::write(&obj(vec![("notes", notes_json(&all))]));
        assert_eq!(read_notes(&file).unwrap(), all);
        assert!(read_notes("{}").is_err());
        for bad in ["[[1,5,4]]", "[[1,2]]", "[[-1,2,3]]", "[1]", "7"] {
            assert_eq!(read_area(Some(&json::parse(bad).unwrap())), None, "{}", bad);
        }
    }

    const DOT: &str = "sprite dot 4x4\nramp r #101010 #404040 #808080 #c0c0c0\nregion a r\nrows\n4.\n. 2a .\n. 2a .\n4.\nend\nclip go canvas=8x6 at=2,1 loop\nframe 100\nframe 100\n  shift 1,0\nend\n";

    #[test]
    fn a_character_has_its_drawings_and_clips() {
        let s = crate::sprite::format::parse(DOT, &|_: &str| Err("none".to_string())).expect("parses");
        let j = sprite_json(&s).unwrap();
        let strips = j.get("strips").unwrap().as_arr().unwrap();
        let of = |i: usize, k: &str| strips[i].get(k).cloned().unwrap();
        assert_eq!((of(0, "name").as_str(), of(0, "drawing").as_bool()), (Some("main"), Some(true)));
        assert_eq!((of(1, "name").as_str(), of(1, "loop").as_bool(), of(1, "w").as_i64()), (Some("go"), Some(true), Some(8)));
        assert_eq!(of(1, "frames").as_arr().unwrap().len(), 2);
    }

    #[test]
    fn trims_to_what_is_drawn() {
        let c = Some([1, 2, 3]);
        let f = Frame { w: 3, h: 3, px: vec![None, None, None, None, c, c, None, None, None] };
        assert_eq!(trim(&f), Frame { w: 2, h: 1, px: vec![c, c] });
        let none = Frame { w: 1, h: 1, px: vec![None] };
        assert_eq!(trim(&none), none);
    }

    #[test]
    fn a_note_says_the_pixel_of_the_drawing() {
        let s = crate::sprite::format::parse(DOT, &|_: &str| Err("none".to_string())).expect("parses");
        let mut n = Note { id: 7, strip: "go".into(), frame: 1, to: 1, area: vec![[2, 4, 4]], text: "too dark".into(), ..Note::default() };
        let (t, pic) = told(Some(&s), &[n.clone()]);
        // The clip's corner is at 2,1 and its second frame is one to the right.
        assert_eq!(t, "note 7, clip go frame 1 (pixel 1,1 of the drawing, material r): too dark\n");
        assert!(pic.is_some());
        n.area = vec![[2, 4, 5], [3, 4, 5]];
        n.frame = 0;
        let (t, pic) = told(Some(&s), &[n.clone()]);
        assert_eq!(t, "note 7, clip go frames 0-1 (4 pixels, from 2,1 to 3,2 of the drawing, material r): too dark\n");
        assert!(pic.is_some());
        n.strip = "gone".into();
        assert!(told(Some(&s), &[n.clone()]).0.contains("no longer"));
        n.answer = Some("lighter".into());
        assert_eq!(told(Some(&s), &[n]), (String::new(), None));
    }
}
