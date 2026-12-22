// `doug live` and `doug notes`: the files, the socket and the clock behind the live page
// (`crate::live`). Beside a character, `out/NAME/versions/` keeps each text it had and
// `out/NAME/notes.json` what the user wrote on its pictures.

use super::*;
use crate::adapt::json::{self, Json};
use crate::live::{self, num, obj, text, Ask, Note};
use std::collections::BTreeMap;
use std::io::Write;
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, SystemTime};

const PORT: u16 = 4177;
const USE: &str = "usage: doug live [DIR|FILE.char|FILE.scene] [--port N] [--no-open]";

/// The most versions kept of one file; the first is always one of them.
const VERSIONS: usize = 300;

fn hold<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// A character's own folder of outputs, beside its file.
fn beside(file: &str) -> PathBuf {
    Path::new(file).parent().unwrap_or(Path::new("")).join("out").join(stem(file))
}

/// Writes a file whole: a reader never sees half of it.
fn put(to: &Path, bytes: &[u8]) -> Result<(), String> {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let named = |e: std::io::Error| format!("{}: {}", to.display(), e);
    if let Some(d) = to.parent() {
        std::fs::create_dir_all(d).map_err(named)?;
    }
    let tmp = to.with_extension(format!("{}-{}.tmp", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    std::fs::write(&tmp, bytes).and_then(|_| std::fs::rename(&tmp, to)).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        named(e)
    })
}

// ---- versions

fn version_path(file: &str, n: usize) -> PathBuf {
    let ext = Path::new(file).extension().map_or("char".into(), |e| e.to_string_lossy().into_owned());
    beside(file).join("versions").join(format!("{:04}.{}", n, ext))
}

/// The versions kept of a file, oldest first: number and when it was written.
fn versions(file: &str) -> Vec<(usize, Option<SystemTime>)> {
    let ext = Path::new(file).extension();
    let all = std::fs::read_dir(beside(file).join("versions")).map_or(Vec::new(), |r| r.flatten().map(|e| e.path()).collect());
    let mut out: Vec<_> = all.iter().filter(|p| p.extension() == ext).filter_map(|p| Some((p.file_stem()?.to_str()?.parse().ok()?, std::fs::metadata(p).and_then(|m| m.modified()).ok()))).collect();
    out.sort_by_key(|v| v.0);
    out
}

/// Keeps a text as the file's newest version, unless it is that already; its number.
fn keep_text(file: &str, now: &str) -> Option<usize> {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = hold(&ONE);
    let all = versions(file);
    let last = all.last().map_or(0, |v| v.0);
    if last > 0 && std::fs::read_to_string(version_path(file, last)).is_ok_and(|t| t == now) {
        return Some(last);
    }
    put(&version_path(file, last + 1), now.as_bytes()).ok()?;
    for v in all.iter().skip(1).take((all.len() + 1).saturating_sub(VERSIONS)) {
        let _ = std::fs::remove_file(version_path(file, v.0));
    }
    Some(last + 1)
}

/// Keeps the file as it is now, when it is there and reads.
pub fn keep(file: &str) -> Option<usize> {
    let now = std::fs::read_to_string(file).ok()?;
    if versions(file).last().is_some_and(|v| std::fs::read_to_string(version_path(file, v.0)).is_ok_and(|t| t == now)) {
        return versions(file).last().map(|v| v.0);
    }
    reads(file, &now).ok()?;
    keep_text(file, &now)
}

fn is_scene(file: &str) -> bool {
    file.ends_with(".scene")
}

/// Reads a text as if it were the file's.
fn sprite_of(file: &str, now: &str) -> Result<crate::sprite::Sprite, String> {
    let dir = Path::new(file).parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let load = |name: &str| std::fs::read_to_string(dir.join(name)).map_err(|e| format!("{}: {}", name, e));
    let plain = Pick::default();
    parse_pick(now, &load, &plain).map_err(|e| explain(now, &load, &plain, e))
}

fn reads(file: &str, now: &str) -> Result<(), String> {
    if is_scene(file) { crate::scene::parse(now).map(|_| ()) } else { sprite_of(file, now).map(|_| ()) }
}

// ---- notes

fn notes_path(file: &str) -> PathBuf {
    let ext = if is_scene(file) { "scene-notes.json" } else { "notes.json" };
    beside(file).join(ext)
}

fn read_notes(file: &str) -> Result<Vec<Note>, String> {
    let p = notes_path(file);
    match std::fs::read_to_string(&p) {
        Ok(t) => live::read_notes(&t).map_err(|e| format!("{}: {}", p.display(), e)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("{}: {}", p.display(), e)),
    }
}

/// Changes a file's notes. The page and the agent's program may both do it at once: a lock file
/// holds the other off, and one left by a program that died is taken after 5 seconds.
fn change_notes<T>(file: &str, change: impl FnOnce(&mut Vec<Note>) -> Result<T, String>) -> Result<T, String> {
    let lock = beside(file).join("notes.lock");
    std::fs::create_dir_all(beside(file)).map_err(|e| format!("{}: {}", beside(file).display(), e))?;
    let mut tries = 0;
    while let Err(e) = std::fs::OpenOptions::new().write(true).create_new(true).open(&lock) {
        let old = std::fs::metadata(&lock).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|t| t > Duration::from_secs(5));
        tries += 1;
        if old {
            let _ = std::fs::remove_file(&lock);
        } else if tries > 300 {
            return Err(format!("{}: {}", lock.display(), e));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let r = read_notes(file).and_then(|mut all| {
        let r = change(&mut all)?;
        put(&notes_path(file), format!("{}\n", json::write(&obj(vec![("notes", live::notes_json(&all))]))).as_bytes())?;
        Ok(r)
    });
    let _ = std::fs::remove_file(&lock);
    r
}

/// The notes that wait for the agent, with a picture; first those in `done` are answered.
pub fn notes(file: &str, done: &[(usize, String)]) -> Result<(String, Option<crate::sprite::Frame>), String> {
    let now = std::fs::read_to_string(file).map_err(|e| format!("{}: {}", file, e))?;
    if !done.is_empty() {
        change_notes(file, |all| {
            for (id, answer) in done {
                all.iter_mut().find(|n| n.id == *id).ok_or_else(|| format!("no note {} on {}", id, file))?.answer = Some(answer.clone());
            }
            Ok(())
        })?;
    }
    let s = if is_scene(file) { None } else { sprite_of(file, &now).ok() };
    let (t, pic) = live::told(s.as_ref(), &read_notes(file)?);
    Ok((if t.is_empty() { format!("no note waits on {}\n", file) } else { t }, pic))
}

/// The notes that wait, for the end of a report; empty when there are none.
pub fn waiting(file: &str) -> String {
    match read_notes(file) {
        Ok(all) if all.iter().any(|n| n.answer.is_none()) => match notes(file, &[]) {
            Ok((t, _)) => format!("the user left notes on the live page; answer each when it is done (doug_notes, or doug notes {} --done N \"what was done\"):\n{}", file, t),
            Err(_) => String::new(),
        },
        _ => String::new(),
    }
}

/// `doug notes FILE [--done N "WHAT"] [-o MARKED.png]`: the notes left on the live page.
pub fn cmd_notes(args: &[String]) -> Result<(), String> {
    const USE: &str = "usage: doug notes FILE.char [--done N \"WHAT WAS DONE\"] [-o MARKED.png]";
    let (mut file, mut out, mut done) = (None, None, Vec::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--done" => done.push((it.next().and_then(|n| n.parse().ok()).ok_or(USE)?, it.next().ok_or(USE)?.clone())),
            "-o" | "--out" => out = Some(it.next().ok_or(USE)?),
            _ if file.is_none() && !a.starts_with('-') => file = Some(a),
            _ => return Err(format!("notes: unknown argument '{}'", a)),
        }
    }
    let (t, pic) = notes(file.ok_or(USE)?, &done)?;
    print!("{}", t);
    if let (Some(out), Some(p)) = (out, pic) {
        std::fs::write(out, crate::io::frame_png(&p, 1)).map_err(|e| format!("{}: {}", out, e))?;
        println!("marked: {}", out);
    }
    Ok(())
}

// ---- the page's server

/// One file of the folder, as last looked at.
struct Known {
    paths: Vec<PathBuf>,
    stamps: Vec<(PathBuf, Option<Stamp>)>,
    text: String,
    rev: u64,
    at: Option<SystemTime>,
}

#[derive(Default)]
struct Room {
    files: BTreeMap<String, Known>,
    /// The file changed last.
    latest: Option<String>,
    /// Counts every change of any file or note.
    rev: u64,
    /// Characters drawn already, by file, revision or version.
    drawn: Vec<(String, Arc<String>)>,
}

struct Live {
    dir: PathBuf,
    port: u16,
    token: String,
    /// A file named on the command line, shown first.
    first: Option<String>,
    room: Mutex<Room>,
    /// Small pictures of old versions are drawn one at a time.
    small: Mutex<BTreeMap<String, Arc<Vec<u8>>>>,
}

fn stamp(p: &Path) -> Option<Stamp> {
    std::fs::metadata(p).ok().map(|m| Stamp { modified: m.modified().ok(), len: m.len() })
}

impl Live {
    fn path(&self, file: &str) -> String {
        self.dir.join(file).to_string_lossy().into_owned()
    }

    /// Looks at the folder once. The first time is only how things stand.
    fn look(&self, first: bool) {
        let names: Vec<String> = our_files(&self.dir).into_iter().filter(|f| !f.starts_with("out/")).collect();
        for f in &names {
            let full = self.path(f);
            let paths = hold(&self.room).files.get(f).map(|k| k.paths.clone()).unwrap_or_else(|| watch_paths(Path::new(&full)));
            let mut now = snapshot(&paths);
            now.push((notes_path(&full), stamp(&notes_path(&full))));
            let before = hold(&self.room).files.get(f).map(|k| (k.stamps.clone(), k.text.clone()));
            if before.as_ref().is_some_and(|b| b.0 == now) {
                continue;
            }
            // A file being written may not read at all: the next look finds it.
            let Ok(text) = std::fs::read_to_string(&full) else { continue };
            let own = before.as_ref().map_or(!first, |b| b.1 != text);
            let drawn_anew = before.as_ref().map_or(true, |b| b.0[..b.0.len() - 1] != now[..now.len() - 1]);
            if own {
                if let Some(b) = before.as_ref().filter(|b| versions(&full).is_empty() && reads(&full, &b.1).is_ok()) {
                    keep_text(&full, &b.1);
                }
            }
            let paths = if drawn_anew { watch_paths(Path::new(&full)) } else { paths };
            let mut stamps = snapshot(&paths);
            stamps.push((notes_path(&full), now.pop().and_then(|n| n.1)));
            {
                let mut r = hold(&self.room);
                r.rev += 1;
                let rev = r.rev;
                let was = r.files.get(f).map_or(0, |k| k.rev);
                let at = std::fs::metadata(&full).and_then(|m| m.modified()).ok();
                r.files.insert(f.clone(), Known { paths, stamps, text: text.clone(), rev: if drawn_anew { rev } else { was }, at });
                if own {
                    r.latest = Some(f.clone());
                }
            }
            if own && reads(&full, &text).is_ok() {
                keep_text(&full, &text);
            }
        }
        let mut r = hold(&self.room);
        let before = r.files.len();
        r.files.retain(|f, _| names.contains(f));
        if r.files.len() != before {
            r.rev += 1;
        }
    }

    /// A character drawn for the page: as it is now, or an old version.
    fn draw(&self, file: &str, version: Option<usize>) -> Result<Arc<String>, String> {
        let full = self.path(file);
        let (now, rev) = {
            let r = hold(&self.room);
            let k = r.files.get(file).ok_or("no such file")?;
            (k.text.clone(), k.rev)
        };
        let key = match version {
            Some(v) => format!("{}\nv{}", file, v),
            None => format!("{}\n{}", file, rev),
        };
        if let Some(d) = hold(&self.room).drawn.iter().find(|d| d.0 == key) {
            return Ok(d.1.clone());
        }
        let now = match version {
            Some(v) => std::fs::read_to_string(version_path(&full, v)).map_err(|_| format!("version {} is no longer kept", v))?,
            None => now,
        };
        let drawn = safely(|| {
            if is_scene(file) {
                let (s, frames) = scene_text_frames(&full, &now)?;
                Ok(live::scene_json(&s.name, &frames))
            } else {
                live::sprite_json(&sprite_of(&full, &now)?)
            }
        })?;
        let drawn = Arc::new(json::write(&drawn));
        let mut r = hold(&self.room);
        r.drawn.push((key, drawn.clone()));
        if r.drawn.len() > 8 {
            r.drawn.remove(0);
        }
        Ok(drawn)
    }

    fn files(&self) -> Json {
        let r = hold(&self.room);
        let ms = |t: Option<SystemTime>| Json::Num(t.and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok()).map_or(0.0, |d| d.as_millis() as f64));
        let all = r.files.iter().map(|(f, k)| obj(vec![("file", text(f)), ("rev", Json::Num(k.rev as f64)), ("at", ms(k.at))]));
        let show = r.latest.clone().or(self.first.clone()).or_else(|| r.files.iter().max_by_key(|f| f.1.at).map(|f| f.0.clone()));
        obj(vec![
            ("dir", text(shown(&self.dir, "").trim_end_matches('/'))),
            ("latest", show.map_or(Json::Null, Json::Str)),
            ("files", Json::Arr(all.collect())),
        ])
    }

    /// The character, its versions and its notes: what the page shows of one file.
    fn state(&self, file: &str, version: Option<usize>) -> Result<String, String> {
        let full = self.path(file);
        let now = hold(&self.room).files.get(file).map(|k| k.text.clone()).ok_or("no such file")?;
        let (drawn, error) = match self.draw(file, version) {
            Ok(d) => (d.to_string(), Json::Null),
            Err(e) => ("null".to_string(), text(&e)),
        };
        let all = versions(&full);
        let texts: Vec<Option<String>> = all.iter().map(|v| std::fs::read_to_string(version_path(&full, v.0)).ok()).collect();
        let what = |i: usize| texts[i].as_ref().map_or(String::new(), |t| live::changed(i.checked_sub(1).and_then(|p| texts[p].as_deref()), t));
        let current = all.last().filter(|v| std::fs::read_to_string(version_path(&full, v.0)).is_ok_and(|t| t == now)).map(|v| v.0);
        let ms = |t: Option<SystemTime>| Json::Num(t.and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok()).map_or(0.0, |d| d.as_millis() as f64));
        let (notes, bad) = match read_notes(&full) {
            Ok(n) => (live::notes_json(&n), Json::Null),
            Err(e) => (Json::Arr(Vec::new()), text(&e)),
        };
        let mut out = json::write(&obj(vec![
            ("file", text(file)),
            ("version", version.map_or(Json::Null, num)),
            ("current", current.map_or(Json::Null, num)),
            ("versions", Json::Arr(all.iter().enumerate().map(|(i, v)| obj(vec![("n", num(v.0)), ("at", ms(v.1)), ("what", text(&what(i)))])).collect())),
            ("notes", notes),
            ("notesError", bad),
            ("error", error),
        ]));
        // The drawing is text already.
        out.pop();
        out.push_str(&format!(",\"drawn\":{}}}", drawn));
        Ok(out)
    }

    fn change(&self, what: &str, j: &Json) -> Result<Json, String> {
        let word = |k: &str| j.get(k).and_then(|v| v.as_str()).map(|v| v.to_string());
        let n = |k: &str| j.get(k).and_then(|v| v.as_i64()).filter(|v| (0..1_000_000).contains(v)).map(|v| v as usize);
        let file = word("file").filter(|f| hold(&self.room).files.contains_key(f)).ok_or("no such file")?;
        let full = self.path(&file);
        match what {
            "note" => {
                let said = word("text").map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).ok_or("the note is empty")?;
                let mut note = Note {
                    strip: word("strip").ok_or("no picture")?,
                    drawing: j.get("drawing").and_then(|v| v.as_bool()).unwrap_or(false),
                    frame: n("frame").unwrap_or(0),
                    to: n("to").unwrap_or(0).max(n("frame").unwrap_or(0)),
                    area: live::read_area(j.get("area")).ok_or("the marked area does not read")?,
                    text: said,
                    version: n("version"),
                    ..Note::default()
                };
                change_notes(&full, |all| {
                    note.id = all.iter().map(|n| n.id).max().unwrap_or(0) + 1;
                    let id = note.id;
                    all.push(note);
                    Ok(obj(vec![("id", num(id))]))
                })
            }
            "forget" => {
                let id = n("id").ok_or("no note")?;
                change_notes(&full, |all| {
                    all.retain(|n| n.id != id);
                    Ok(obj(vec![]))
                })
            }
            "restore" => {
                let v = n("version").ok_or("no version")?;
                let old = std::fs::read_to_string(version_path(&full, v)).map_err(|_| format!("version {} is no longer kept", v))?;
                // What is there now can be gone back to as well.
                let now = std::fs::read_to_string(&full).map_err(|e| format!("{}: {}", file, e))?;
                keep_text(&full, &now).ok_or("the file as it is now could not be kept, so nothing was changed")?;
                put(Path::new(&full), old.as_bytes())?;
                Ok(obj(vec![]))
            }
            _ => Err("no such request".to_string()),
        }
    }

    /// An old version's main drawing, small.
    fn small(&self, file: &str, version: usize) -> Result<Arc<Vec<u8>>, String> {
        if !hold(&self.room).files.contains_key(file) {
            return Err("no such file".to_string());
        }
        let key = format!("{}\n{}", file, version);
        let mut kept = hold(&self.small);
        if let Some(p) = kept.get(&key) {
            return Ok(p.clone());
        }
        let full = self.path(file);
        let old = std::fs::read_to_string(version_path(&full, version)).map_err(|e| e.to_string())?;
        let f = safely(|| if is_scene(file) { scene_text_frames(&full, &old).map(|s| moment(&s.1, 0.0)) } else { sprite_of(&full, &old)?.render(None, false) })?;
        let png = Arc::new(crate::io::frame_png(&live::trim(&f), 1));
        kept.insert(key, png.clone());
        Ok(png)
    }

    fn answer(&self, s: &mut TcpStream) -> std::io::Result<()> {
        s.set_read_timeout(Some(Duration::from_secs(10)))?;
        s.set_write_timeout(Some(Duration::from_secs(10)))?;
        let ask = live::read_ask(&mut std::io::BufReader::new(s.try_clone()?));
        let mut send = |status: u16, kind: &str, body: &[u8], lasting: bool| {
            s.write_all(live::head(status, kind, Some(body.len()), lasting).as_bytes())?;
            s.write_all(body)
        };
        const JSON: &str = "application/json";
        let wrong = |e: &str| json::write(&obj(vec![("error", text(e))])).into_bytes();
        let Some(ask) = ask else { return send(400, JSON, &wrong("not a request"), false) };
        if !live::from_here(&ask, self.port) {
            return send(403, JSON, &wrong("this page is only for this computer"), false);
        }
        let version = || ask.get("version").and_then(|v| v.parse().ok());
        match (ask.method.as_str(), ask.path.as_str()) {
            ("GET", "/") => send(200, "text/html; charset=utf-8", live::HTML.replace("{{token}}", &self.token).as_bytes(), false),
            ("GET", "/page.css") => send(200, "text/css; charset=utf-8", live::CSS.as_bytes(), false),
            ("GET", "/page.js") => send(200, "text/javascript; charset=utf-8", live::JS.as_bytes(), false),
            ("GET", "/api/files") => send(200, JSON, json::write(&self.files()).as_bytes(), false),
            ("GET", "/api/state") => match self.state(ask.get("file").unwrap_or(""), version()) {
                Ok(j) => send(200, JSON, j.as_bytes(), false),
                Err(e) => send(404, JSON, &wrong(&e), false),
            },
            ("GET", "/api/small") => match self.small(ask.get("file").unwrap_or(""), version().unwrap_or(0)) {
                Ok(p) => send(200, "image/png", &p, true),
                Err(e) => send(404, JSON, &wrong(&e), false),
            },
            ("GET", "/api/events") => self.events(s),
            ("POST", p) => self.post(&ask, p, &mut send, &wrong),
            _ => send(404, JSON, &wrong("nothing here"), false),
        }
    }

    fn post(&self, ask: &Ask, path: &str, send: &mut dyn FnMut(u16, &str, &[u8], bool) -> std::io::Result<()>, wrong: &dyn Fn(&str) -> Vec<u8>) -> std::io::Result<()> {
        const JSON: &str = "application/json";
        // Only the page has the token: another site cannot write here.
        if ask.token != self.token {
            return send(403, JSON, &wrong("the page is from an earlier run: reload it"), false);
        }
        let r = json::parse(&ask.body).and_then(|j| self.change(path.trim_start_matches("/api/"), &j));
        match r {
            Ok(j) => send(200, JSON, json::write(&j).as_bytes(), false),
            Err(e) => send(400, JSON, &wrong(&e), false),
        }
    }

    /// Tells the page of every change, until it goes away.
    fn events(&self, s: &mut TcpStream) -> std::io::Result<()> {
        s.write_all(live::head(200, "text/event-stream", None, false).as_bytes())?;
        let (mut told, mut quiet) = (None, 0);
        loop {
            let rev = hold(&self.room).rev;
            quiet += 1;
            if told != Some(rev) {
                told = Some(rev);
                quiet = 0;
                s.write_all(format!("data: {}\n\n", rev).as_bytes())?;
            } else if quiet > 50 {
                // A page that is gone is found by writing to it.
                quiet = 0;
                s.write_all(b": here\n\n")?;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

/// A drawing's work, with a fault in doug itself as an error.
fn safely<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|_| Err("doug stopped on this file: a fault in doug itself".to_string()))
}

/// Nobody else can guess it; from the system's own random numbers.
fn token() -> String {
    use std::hash::{BuildHasher, Hasher};
    (0..4).map(|_| format!("{:016x}", std::collections::hash_map::RandomState::new().build_hasher().finish())).collect()
}

/// Starts the page's server on threads of its own; its address.
fn start(dir: PathBuf, first: Option<String>, port: Option<u16>) -> Result<String, String> {
    // Two runs are two pages: the next free port.
    let ports = port.map_or(PORT..PORT + 20, |p| p..p + 1);
    let mut why = String::new();
    let l = ports.clone().find_map(|p| TcpListener::bind((Ipv4Addr::LOCALHOST, p)).map_err(|e| why = e.to_string()).ok()).ok_or_else(|| format!("port {}: {}", ports.start, why))?;
    let port = l.local_addr().map_err(|e| e.to_string())?.port();
    let live = Arc::new(Live { dir, port, token: token(), first, room: Mutex::default(), small: Mutex::default() });
    live.look(true);
    let eye = live.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(250));
        let _ = safely(|| Ok(eye.look(false)));
    });
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            let live = live.clone();
            std::thread::spawn(move || {
                let mut s = s;
                let _ = live.answer(&mut s);
            });
        }
    });
    Ok(format!("http://127.0.0.1:{}/", port))
}

/// Opens an address in the user's browser; quietly nothing where there is none.
fn browse(url: &str) {
    let (exe, args): (&str, &[&str]) = if cfg!(windows) { ("rundll32", &["url.dll,FileProtocolHandler"]) } else if cfg!(target_os = "macos") { ("open", &[]) } else { ("xdg-open", &[]) };
    use std::process::Stdio;
    let _ = std::process::Command::new(exe).args(args).arg(url).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
}

/// The page of this program's folder, started once (`doug_live`).
pub fn open_page(open: bool) -> Result<String, String> {
    static URL: OnceLock<Mutex<Option<String>>> = OnceLock::new();
    let mut url = hold(URL.get_or_init(Mutex::default));
    if url.is_none() {
        let here = std::env::current_dir().map_err(|e| e.to_string())?;
        *url = Some(start(here, None, None)?);
    }
    let u = url.clone().unwrap_or_default();
    if open {
        browse(&u);
    }
    Ok(format!("The live page: {}{} It follows the file you change, and closes with this session. The user's notes on it come with doug_make and doug_notes.", u, if open { " (opened in the user's browser)." } else { "." }))
}

/// `doug live [DIR|FILE] [--port N] [--no-open]`: serves the page until stopped.
pub fn cmd_live(args: &[String]) -> Result<(), String> {
    let (mut at, mut port, mut open) = (None, None, true);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--port" => port = Some(it.next().and_then(|p| p.parse().ok()).filter(|p: &u16| *p > 0 && *p < u16::MAX).ok_or("--port needs a number from 1 to 65534")?),
            "--no-open" => open = false,
            _ if at.is_none() && !a.starts_with('-') => at = Some(PathBuf::from(a)),
            _ => return Err(USE.to_string()),
        }
    }
    let at = at.unwrap_or_else(|| PathBuf::from("."));
    let whole = std::path::absolute(&at).map_err(|e| format!("{}: {}", at.display(), e))?;
    let (dir, first) = if whole.is_dir() {
        (whole, None)
    } else if whole.is_file() && whole.extension().is_some_and(|e| e == "char" || e == "scene") {
        (whole.parent().map(|p| p.to_path_buf()).unwrap_or_default(), whole.file_name().map(|n| n.to_string_lossy().into_owned()))
    } else {
        return Err(format!("{}: not a folder, a .char or a .scene file", at.display()));
    };
    let url = start(dir.clone(), first, port)?;
    println!("{}  shows {} as it changes (Ctrl-C to stop)", url, shown(&dir, "").trim_end_matches('/'));
    if open {
        browse(&url);
    }
    loop {
        std::thread::park();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    const DOT: &str = "sprite dot 4x4\nramp r #101010 #404040 #808080 #c0c0c0\nregion a r\nrows\n4.\n. 2a .\n. 2a .\n4.\nend\n";

    fn room(tag: &str) -> (PathBuf, String) {
        let n = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("doug_live_{}_{}_{}", tag, std::process::id(), n));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("dot.char");
        std::fs::write(&file, DOT).unwrap();
        (dir, file.to_string_lossy().into_owned())
    }

    #[test]
    fn keeps_each_text_once() {
        let (dir, f) = room("keep");
        assert_eq!((keep(&f), keep(&f)), (Some(1), Some(1)));
        std::fs::write(&f, DOT.replace("#404040", "#505050")).unwrap();
        assert_eq!(keep(&f), Some(2));
        std::fs::write(&f, "sprite broken").unwrap();
        assert_eq!(keep(&f), None, "a text that does not read is no version");
        assert_eq!(versions(&f).len(), 2);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn notes_wait_until_answered() {
        let (dir, f) = room("notes");
        assert_eq!(waiting(&f), "");
        let hands: Vec<_> = (0..8).map(|i| {
            let f = f.clone();
            std::thread::spawn(move || change_notes(&f, |all| {
                let id = all.len() + 1;
                all.push(Note { id, strip: "main".into(), drawing: true, area: vec![[1, 1, 1]], text: format!("n{}", i), ..Note::default() });
                Ok(())
            }))
        }).collect();
        assert!(hands.into_iter().all(|h| h.join().unwrap().is_ok()));
        assert_eq!(waiting(&f).matches("\nnote ").count(), 8, "none lost when written at once");
        assert!(notes(&f, &[(99, "x".into())]).is_err());
        let all: Vec<_> = (1..=8).map(|i| (i, "done".to_string())).collect();
        assert!(notes(&f, &all).unwrap().0.starts_with("no note waits"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    fn say(url: &str, method: &str, path: &str, head: &str, body: &str) -> (u16, String) {
        let host = url.trim_start_matches("http://").trim_end_matches('/');
        let mut s = TcpStream::connect(host).unwrap();
        let head = if head.contains("Host:") { head.to_string() } else { format!("Host: {}\r\n{}", host, head) };
        s.write_all(format!("{} {} HTTP/1.1\r\n{}Content-Length: {}\r\n\r\n{}", method, path, head, body.len(), body).as_bytes()).unwrap();
        let mut r = Vec::new();
        s.read_to_end(&mut r).unwrap();
        let r = String::from_utf8_lossy(&r);
        (r[9..12].parse().unwrap(), r.split_once("\r\n\r\n").unwrap().1.to_string())
    }

    #[test]
    fn the_page_shows_a_change_and_takes_a_note() {
        let (dir, f) = room("page");
        let url = start(dir.clone(), None, None).unwrap();
        let get = |p: &str| say(&url, "GET", p, "", "");
        let html = get("/").1;
        let token = html.split("content=\"").find_map(|t| t.split('"').next().filter(|t| t.len() == 64)).expect("a token").to_string();
        assert_eq!(say(&url, "GET", "/api/files", "Host: evil.example\r\n", "").0, 403);
        let one = json::parse(&get("/api/state?file=dot.char").1).unwrap();
        assert_eq!(one.get("drawn").unwrap().get("strips").unwrap().as_arr().unwrap().len(), 1);
        assert_eq!(get("/api/state?file=../dot.char").0, 404);

        let note = r#"{"file":"dot.char","strip":"main","drawing":true,"frame":0,"area":[[1,1,2]],"text":"rounder"}"#;
        assert_eq!(say(&url, "POST", "/api/note", "", note).0, 403, "no token");
        let me = format!("X-Doug: {}\r\n", token);
        assert_eq!(say(&url, "POST", "/api/note", &me, note).0, 200);
        assert!(waiting(&f).contains("rounder"));

        std::fs::write(&f, DOT.replace("#404040", "#50505a")).unwrap();
        let now = (0..100).find_map(|_| {
            std::thread::sleep(Duration::from_millis(100));
            json::parse(&get("/api/state?file=dot.char").1).ok().filter(|j| j.get("current").and_then(|c| c.as_i64()) == Some(2))
        }).expect("the change is seen, and both texts are kept");
        assert_eq!(now.get("versions").unwrap().as_arr().unwrap().len(), 2);
        assert_eq!(get("/api/small?file=dot.char&version=1").0, 200);

        assert_eq!(say(&url, "POST", "/api/restore", &me, r#"{"file":"dot.char","version":1}"#).0, 200);
        assert_eq!(std::fs::read_to_string(&f).unwrap(), DOT);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
