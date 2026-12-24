// The command line: the only module that reads or writes files.

mod live;
mod update;

const VERSION: &str = env!("CARGO_PKG_VERSION");

pub const USAGE: &str = "doug: pixel-art characters and animations from text files

  doug make FILE.char [-o DIR] [--clips A,B,...] [--scale N] [--json]
      everything at once: one picture of all views and frames, a GIF a clip, and what to fix
      --variant NAME|all: one of the file's variants, or every one with a picture of the cast
  doug setup               how to connect doug to Claude, Cursor, VS Code, Codex, Antigravity, so you only ask for a drawing
  doug setup claude|agy    does it for Claude Code or Antigravity: the agent skill and the MCP server
  doug setup skills        writes this doug's skill where one is installed already (after an update)
  doug mcp [--dir DIR]     the MCP server an app starts (stdin, stdout); its files go in DIR
  doug spec [TOPIC]        the language on short cards (start here: doug spec start)
  doug new golem|duelist|hound|shrine|burst|alchemist -o NEW.char   a whole creature, animal, prop, effect
                           or person to change
  doug sprite FILE.char -o OUT.png|OUT.txt [--view NAME] [--odd] [--scale N] [--set SLOT=VALUE ...]
  doug sprite FILE.char --clip NAME -o OUT[.txt|.png|.gif] [--scale N] [--bones]
  doug new TEMPLATE.char --set SLOT=VALUE ... -o NEW.char
  doug export FILE.char --format app|aseprite -o OUT.json
  doug export FILE.char --scene --areas JOINT,... --hurt JOINT,... -o OUT.json
      a Godot scene OUT.doug.tscn, ready to instance: sprite, hit and hurt polygons, points, events
  doug godot-init DIR      the runtime script those scenes use, in DIR/addons/doug/
  doug build JOBS [--jobs N] [--watch]
      every line of JOBS an export or sprite command, run in one process (a game's whole art);
      --watch builds again on every save, straight into the game's folder
  doug import SHEET.json -o OUT.char
  doug diff A.json B.json [--clips A,B,...]
  doug check FILE.char [--clips A,B,...] [--motion]
  doug lint FILE.char ... [--clips [A,B,...]] [--json] [--strict] [--summary]
  doug watch FILE.char [--clip NAME] [-o OUT.png|OUT.gif] [--scale N] [--view NAME] [--bones]
  doug look FILE.char [--clip NAME [--frames 4-7]] [--view NAME] [--area X0,Y0,X1,Y1] [-o OUT.png]
      a few frames large, with rulers and what moved since the frame before, to find what is wrong
  doug contact FILE.char [--clips A,B,...] [--scale N] [--set SLOT=VALUE ...] [-o OUT.png]
      every clip on one sheet: each frame with its time, its events and its hit-stop marked
  doug live [DIR|FILE] [--port N] [--no-open]
      a page in your browser that shows the characters as they change, from the first sketch to the
      clips: play, step, compare versions, and paint a note on it for your agent
  doug notes FILE.char [--done N ANSWER]   the notes left on the page
  doug scene FILE.scene -o OUT.gif|OUT.png [--at MS] [--scale N]
      characters and scenery on one picture, each playing its clips (doug spec scene)
  doug version
  doug update [--check]    installs the newest release (--check: only says if one is out); once a
                           day a command says when one is out (DOUG_NO_UPDATE_CHECK=1: never)

Formats and options: docs/sprites.md. Making characters with an agent: skills/doug-sprites.
Commands: doug sprite | make | look | setup | update | mcp | spec | new | export | import | diff | check | lint | watch | live | notes | scene (each alone prints its usage)
";

/// How a file is read: its slots' values, the colourway and the file's own variant.
#[derive(Clone, Default)]
struct Pick {
    sets: Vec<(String, String)>,
    palette: Option<String>,
    variant: Option<String>,
}

/// `--palette NAME` and `--variant NAME`, taken out of the arguments by `run`.
static PICK: std::sync::OnceLock<(Option<String>, Option<String>)> = std::sync::OnceLock::new();

thread_local! {
    /// In `doug build`, the palette and variant of the job this thread runs (each line has its own).
    static JOB_PICK: std::cell::RefCell<Option<(Option<String>, Option<String>)>> = const { std::cell::RefCell::new(None) };
}

impl Pick {
    /// What the command line asked for, with these slot values.
    fn asked(sets: &[(String, String)]) -> Pick {
        let (palette, variant) = JOB_PICK.with(|j| j.borrow().clone()).unwrap_or_else(|| PICK.get().cloned().unwrap_or_default());
        Pick { sets: sets.to_vec(), palette, variant }
    }

    /// The variant's slots and colourway put in, those given by hand over them.
    fn settled(&self, text: &str, load: &crate::sprite::format::Loader) -> Result<Pick, String> {
        let Some(name) = &self.variant else { return Ok(self.clone()) };
        let all = crate::sprite::template::variants(text, load)?;
        let Some(v) = all.iter().find(|v| &v.name == name) else {
            let has: Vec<&str> = all.iter().map(|v| v.name.as_str()).collect();
            return Err(format!("no variant '{}' (this file has: {})", name, if has.is_empty() { "none".to_string() } else { has.join(", ") }));
        };
        let mut sets = v.sets.clone();
        sets.extend(self.sets.iter().cloned());
        Ok(Pick { sets, palette: self.palette.clone().or(v.palette.clone()), variant: None })
    }
}

pub fn run() {
    let mut args: Vec<String> = std::env::args().collect();
    let mut take = |flag: &str| -> Option<String> {
        let i = args.iter().position(|a| a == flag)?;
        if !matches!(args.get(1).map(|s| s.as_str()), Some("sprite" | "make" | "look" | "lint" | "check" | "export" | "watch")) || i + 1 >= args.len() {
            return None;
        }
        args.remove(i);
        Some(args.remove(i))
    };
    let _ = PICK.set((take("--palette"), take("--variant")));
    update::before(args.get(1).map(|s| s.as_str()));
    if args.get(1).map(|s| s.as_str()) == Some("build") {
        if let Err(e) = cmd_build(&args[2..]) {
            eprintln!("error: {}", e);
            std::process::exit(1);
        }
        return;
    }
    let r = match args.get(1).map(|s| s.as_str()) {
        None | Some("help") | Some("--help") | Some("-h") => {
            print!("{}", USAGE);
            Ok(())
        }
        Some("sprite") => cmd_sprite(&args[2..]),
        Some("make") => cmd_make(&args[2..]),
        Some("mcp") => cmd_mcp(&args[2..]),
        Some("spec") => {
            let topic = args.get(2).map_or("start", |t| t.as_str());
            crate::spec::card(topic).map(|c| print!("{}", c)).ok_or_else(|| format!("no topic '{}' (has: {})", topic, crate::spec::topics()))
        }
        Some("new") => cmd_new(&args[2..]),
        Some("export") => cmd_export(&args[2..]),
        Some("godot-init") => cmd_godot_init(&args[2..]),
        Some("import") => cmd_import(&args[2..]),
        Some("diff") => cmd_diff(&args[2..]),
        Some("check") => cmd_check(&args[2..]),
        Some("lint") => cmd_lint(&args[2..]),
        Some("watch") => cmd_watch(&args[2..]),
        Some("scene") => cmd_scene(&args[2..]),
        Some("look") => cmd_look(&args[2..]),
        Some("contact") => cmd_contact(&args[2..]),
        Some("live") => live::cmd_live(&args[2..]),
        Some("notes") => live::cmd_notes(&args[2..]),
        Some("setup") => cmd_setup(&args[2..]),
        Some("update") => update::cmd_update(&args[2..]),
        Some("version") | Some("--version") | Some("-V") => {
            println!("doug {}", VERSION);
            Ok(())
        }
        Some(c) => Err(format!("unknown command '{}' (run doug help)", c)),
    };
    if let Err(e) = r {
        if !e.is_empty() {
            eprintln!("error: {}", e);
        }
        std::process::exit(1);
    }
}

/// `doug build JOBS`: every line of JOBS is a `doug export` or `doug sprite` command as it would
/// be typed (without `doug`), run in this one process: the lines share the cores, and a model
/// drawn for one line serves the others that draw the same file with other colours. `#` starts a
/// comment line. All lines run, then the failed ones are listed.
fn cmd_build(args: &[String]) -> Result<(), String> {
    const USE: &str = "usage: doug build JOBS [--jobs N] [--force] [--watch]   (each line: export ... or sprite ..., as typed after doug)";
    let (mut file, mut most, mut force, mut watch) = (None, None, false, false);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--force" => force = true,
            "--watch" => watch = true,
            "--jobs" => {
                most = Some(args.get(i + 1).and_then(|n| n.parse().ok()).filter(|&n: &usize| n >= 1).ok_or("--jobs needs a whole number, at least 1")?);
                i += 1;
            }
            a if file.is_none() && !a.starts_with('-') => file = Some(a.to_string()),
            _ => return Err(USE.to_string()),
        }
        i += 1;
    }
    let file = file.ok_or(USE)?;
    if watch {
        return build_watch(&file, most, force, None, std::time::Duration::from_millis(100), |l| println!("{}", l));
    }
    let (said, failed) = build_jobs(&file, most, force)?;
    for f in &failed {
        eprintln!("error: {}", f);
    }
    println!("{}", said);
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!("{} jobs failed", failed.len()))
    }
}

/// `doug build JOBS --watch`: builds, then polls the jobs file, every file its jobs read (from
/// JOBS.done) and every file they write, and builds again when one changes; a job whose files did
/// not change is skipped as always. One line a round to `say`; a failed job or an unreadable jobs
/// file is said and waited out. `rounds` stops after that many builds (for tests); `None` runs
/// until stopped.
fn build_watch(file: &str, most: Option<usize>, force: bool, rounds: Option<usize>, tick: std::time::Duration, mut say: impl FnMut(&str)) -> Result<(), String> {
    let mut round = 0;
    loop {
        let started = std::time::Instant::now();
        let since = std::time::SystemTime::now();
        match build_jobs(file, most, force && round == 0) {
            Ok((said, failed)) => {
                for f in &failed {
                    say(&format!("error: {}", f));
                }
                say(&format!("{} ({} ms)", said, started.elapsed().as_millis()));
            }
            Err(e) => say(&format!("error: {}", e)),
        }
        round += 1;
        if rounds.is_some_and(|n| round >= n) {
            return Ok(());
        }
        // What to watch: the jobs file, what each job read and what it writes.
        let mut paths = vec![norm_path(std::path::Path::new(file))];
        for (_, reads) in done_read(&format!("{}.done", file)).values() {
            paths.extend(reads.iter().map(|r| norm_path(std::path::Path::new(r))));
        }
        // A file read that was saved while this round built: at once again.
        let saved_meanwhile = paths.iter().any(|p| std::fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|t| t > since));
        if saved_meanwhile {
            continue;
        }
        if let Ok(text) = std::fs::read_to_string(file) {
            for l in text.lines() {
                let w: Vec<String> = l.split_whitespace().map(|w| w.to_string()).collect();
                if !w.is_empty() && !w[0].starts_with('#') {
                    paths.extend(job_outputs(&w).iter().map(|o| norm_path(std::path::Path::new(o))));
                }
            }
        }
        paths.sort();
        paths.dedup();
        let prev = snapshot(&paths);
        while !has_changed(&prev, &snapshot(&paths)) {
            std::thread::sleep(tick);
        }
    }
}

/// 64-bit FNV-1a: a fingerprint of bytes (not for secrets; for seeing that a file changed).
fn fnv(h: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(h, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3))
}

/// A job's fingerprint: its line, this Doug, and each file it read (name and content; a file gone
/// gives a different one).
fn job_print(line: &str, doug: u64, reads: &[String]) -> u64 {
    let mut h = fnv(0xcbf29ce484222325, line.as_bytes());
    h = fnv(h, &doug.to_le_bytes());
    for r in reads {
        h = fnv(h, r.as_bytes());
        h = match std::fs::read(r) {
            Ok(b) => fnv(h, &b),
            Err(_) => fnv(h, b"\0gone"),
        };
    }
    h
}

/// The files a job writes that must be there for it to count as done: `-o`, and beside an
/// export's .json its .png.
fn job_outputs(w: &[String]) -> Vec<String> {
    let Some(o) = w.iter().position(|a| a == "-o" || a == "--out").and_then(|i| w.get(i + 1)) else { return Vec::new() };
    let mut out = vec![o.clone()];
    // `--scene` is an Aseprite sheet with its Godot resource and scene, though neither is written.
    let scene = w.iter().any(|a| a == "--scene");
    if w[0] == "export" && o.ends_with(".json") && (scene || w.iter().any(|a| a == "aseprite")) {
        let base = o.strip_suffix(".json").unwrap_or(o);
        out.push(format!("{}.png", base));
        if scene || w.iter().any(|a| a == "--godot") {
            out.push(format!("{}.tres", base));
        }
        if scene {
            out.push(format!("{}.doug.tscn", base));
        }
    }
    out
}

/// What the last build of a jobs file left: per line, its fingerprint and the files it read.
/// Kept beside it in FILE.done, a line a job: the fingerprint, a tab, the files (tab-separated), a
/// tab and the job line last.
fn done_read(path: &str) -> std::collections::HashMap<String, (u64, Vec<String>)> {
    let Ok(text) = std::fs::read_to_string(path) else { return Default::default() };
    text.lines()
        .filter_map(|l| {
            let mut parts: Vec<&str> = l.split('\t').collect();
            let line = parts.pop()?.to_string();
            let print = u64::from_str_radix(parts.first()?, 16).ok()?;
            Some((line, (print, parts[1..].iter().map(|s| s.to_string()).collect())))
        })
        .collect()
}

/// The work of `doug build` (and the `doug_build` tool): what it did in a line, and each failed
/// line's error. `most`: lines at once (None: a quarter of the cores); `force`: run every line,
/// even those unchanged since the last build.
fn build_jobs(file: &str, most: Option<usize>, force: bool) -> Result<(String, Vec<String>), String> {
    let most = most.unwrap_or((crate::par::threads() / 4).max(1));
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {}", file, e))?;
    let jobs: Vec<(usize, Vec<String>)> = text
        .lines()
        .enumerate()
        .map(|(i, l)| (i + 1, l.split_whitespace().map(|w| w.to_string()).collect::<Vec<_>>()))
        .filter(|(_, w)| !w.is_empty() && !w[0].starts_with('#'))
        .collect();
    for (n, w) in &jobs {
        if !matches!(w[0].as_str(), "export" | "sprite") {
            return Err(format!("{} line {}: '{}': a job is export or sprite", file, n, w[0]));
        }
    }
    // Lines that differ only in colourway and output run one after another, so the drawing they
    // share is still kept when the next one asks (only the last few drawings are).
    let mut jobs = jobs;
    let same = |w: &[String]| -> Vec<String> {
        let mut k = Vec::new();
        let mut i = 0;
        while i < w.len() {
            if matches!(w[i].as_str(), "--palette" | "-o" | "--out") {
                i += 2;
                continue;
            }
            k.push(w[i].clone());
            i += 1;
        }
        k
    };
    let mut first: std::collections::HashMap<Vec<String>, usize> = std::collections::HashMap::new();
    for (k, (_, w)) in jobs.iter().enumerate() {
        first.entry(same(w)).or_insert(k);
    }
    jobs.sort_by_key(|(_, w)| first[&same(w)]);
    // Jobs whose line, files and Doug are as when they last ran, outputs there, are skipped.
    let done_path = format!("{}.done", file);
    let done = if force { Default::default() } else { done_read(&done_path) };
    let doug = std::env::current_exe().ok().and_then(|p| std::fs::read(p).ok()).map_or(0, |b| fnv(0xcbf29ce484222325, &b));
    let line_of = |w: &[String]| w.join(" ");
    let fresh = |w: &[String]| -> bool {
        done.get(&line_of(w)).is_some_and(|(print, reads)| *print == job_print(&line_of(w), doug, reads)) && job_outputs(w).iter().all(|o| std::path::Path::new(o).exists())
    };
    let skipped = jobs.iter().filter(|(_, w)| fresh(w)).count();
    jobs.retain(|(_, w)| !fresh(w));
    let was = crate::sprite::format::share_drawings(2 * most);
    let started = std::time::Instant::now();
    let results: Vec<Result<(String, u64, Vec<String>), String>> = crate::par::each_by(&jobs, most, |(n, w)| {
        let line = line_of(w);
        let mut w = w.clone();
        let mut take = |flag: &str| -> Option<String> {
            let i = w.iter().position(|a| a == flag).filter(|&i| i + 1 < w.len())?;
            w.remove(i);
            Some(w.remove(i))
        };
        let pick = (take("--palette"), take("--variant"));
        JOB_PICK.with(|j| *j.borrow_mut() = Some(pick));
        let (r, reads) = crate::sprite::format::reading(|| match w[0].as_str() {
            "export" => cmd_export(&w[1..]),
            _ => cmd_sprite(&w[1..]),
        });
        JOB_PICK.with(|j| *j.borrow_mut() = None);
        match r {
            Ok(()) => Ok((line.clone(), job_print(&line, doug, &reads), reads)),
            Err(e) => Err(format!("{} line {}: {}", file, n, e)),
        }
    });
    crate::sprite::format::share_drawings(was);
    // What ran well is remembered with what was skipped (as it was); a failed job runs again.
    let mut keep = done;
    let mut failed = Vec::new();
    for r in results {
        match r {
            Ok((line, print, reads)) => {
                keep.insert(line, (print, reads));
            }
            Err(e) => failed.push(e),
        }
    }
    let all: std::collections::HashSet<String> = text.lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).collect();
    let mut lines: Vec<String> = keep.into_iter().filter(|(l, _)| all.contains(l)).map(|(l, (p, r))| format!("{:016x}\t{}{}{}", p, r.join("\t"), if r.is_empty() { "" } else { "\t" }, l)).collect();
    lines.sort();
    std::fs::write(&done_path, lines.join("\n") + "\n").map_err(|e| format!("{}: {}", done_path, e))?;
    let up = if skipped > 0 { format!(", {} up to date (unchanged since the last build; --force runs them)", skipped) } else { String::new() };
    Ok((format!("{} jobs, {} failed, {:.1} s{}", jobs.len(), failed.len(), started.elapsed().as_secs_f64(), up), failed))
}

/// `doug sprite FILE.char -o OUT [--view NAME] [--odd] [--scale N]`: renders a sprite drawing
/// through its style. OUT ending in .png writes a picture; .txt writes pixel text (colours and
/// letter rows; byte-identical text means pixel-identical frames). With `--clip NAME` it renders
/// every frame of a clip into OUT.txt, OUT.png (+ .json) and OUT.gif, or the one OUT names.
fn cmd_sprite(args: &[String]) -> Result<(), String> {
    let mut file = String::new();
    let mut out = String::new();
    let mut view: Option<String> = None;
    let mut clip: Option<String> = None;
    let mut beside_of: Option<String> = None;
    let mut odd = false;
    let mut grid = false;
    let mut every = false;
    let mut bones = false;
    let mut angles: Option<String> = None;
    let mut compare = false;
    let mut columns: Option<usize> = None;
    let mut bg: Option<crate::sprite::Rgb> = None;
    let mut scale = 1usize;
    let mut sets: Vec<(String, String)> = Vec::new();
    let mut normals = false;
    let mut light: Option<String> = None;
    let mut water: Option<crate::sprite::Rgb> = None;
    let mut up2 = false;
    let mut gradient: Option<Vec<crate::sprite::Rgb>> = None;
    let mut mirror = false;
    let mut shadow: Option<[u8; 3]> = None;
    let mut rim: Option<crate::sprite::Rgb> = None;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let val = |i: usize| args.get(i + 1).cloned().ok_or_else(|| format!("{} needs a value", a));
        match a {
            "-o" | "--out" => { out = val(i)?; i += 1; }
            "--set" => { sets.push(slot_value(&val(i)?)?); i += 1; }
            "--normals" => normals = true,
            "--mirror" => mirror = true,
            "--silhouette" => {
                // Every pixel of the figure in one flat colour (black unless given): does it read?
                match args.get(i + 1).filter(|v| v.starts_with('#')) {
                    Some(v) => {
                        shadow = Some(crate::sprite::hex(v).ok_or("--silhouette takes a colour #rrggbb")?);
                        i += 1;
                    }
                    None => shadow = Some([0, 0, 0]),
                }
            }
            "--rim" => { rim = Some(crate::sprite::hex(&val(i)?).ok_or("--rim is a colour #rrggbb")?); i += 1; }
            "--gradient" => {
                // #c0,#c1,... dark to light, or gen=#base[:steps] for a generated ramp.
                let v = val(i)?;
                let ramp = if let Some(g) = v.strip_prefix("gen=") {
                    let (b, n) = g.split_once(':').unwrap_or((g, "5"));
                    let base = crate::sprite::hex(b).ok_or("--gradient gen=#base[:steps]")?;
                    let n: usize = n.parse().ok().filter(|n| (2..=16).contains(n)).ok_or("--gradient: steps is 2 to 16")?;
                    crate::sprite::ramp::generate(base, n, 24.0, 0.5, Some(0.75))
                } else {
                    v.split(',').map(crate::sprite::hex).collect::<Option<Vec<_>>>().filter(|r| r.len() >= 2).ok_or("--gradient takes #c0,#c1,... (2 or more, dark to light) or gen=#base[:steps]")?
                };
                gradient = Some(ramp);
                i += 1;
            }
            "--upscale" => {
                if val(i)? != "2" {
                    return Err("--upscale takes 2 (MMPX)".to_string());
                }
                up2 = true;
                i += 1;
            }
            "--water" => {
                // An optional colour after it; the default is a dusk-blue pond.
                match args.get(i + 1).filter(|v| v.starts_with('#')) {
                    Some(v) => {
                        water = Some(crate::sprite::hex(v).ok_or("--water takes a colour #rrggbb")?);
                        i += 1;
                    }
                    None => water = Some([0x24, 0x3a, 0x5c]),
                }
            }
            "--light" => {
                let v = val(i)?;
                if v != "all" && crate::sprite::light::Light::preset(&v).is_none() {
                    return Err(format!("--light is day, dusk, night, neon or all, got '{}'", v));
                }
                light = Some(v);
                i += 1;
            }
            "--grid" => grid = true,
            "--every-clip" => every = true,
            "--bones" => bones = true,
            "--angles" => { angles = Some(val(i)?); i += 1; }
            "--compare" => compare = true,
            "--columns" => { columns = Some(val(i)?.parse().ok().filter(|&n: &usize| n >= 1).ok_or("--columns needs a whole number, at least 1")?); i += 1; }
            "--bg" => { bg = Some(crate::sprite::hex(&val(i)?).ok_or("--bg is a colour #rrggbb")?); i += 1; }
            "--view" => { view = Some(val(i)?); i += 1; }
            "--clip" => { clip = Some(val(i)?); i += 1; }
            "--beside" => { beside_of = Some(val(i)?); i += 1; }
            "--odd" => odd = true,
            "--scale" => {
                scale = val(i)?.parse().ok().filter(|&n: &usize| n >= 1).ok_or("--scale needs a whole number, at least 1")?;
                i += 1;
            }
            _ if file.is_empty() && !a.starts_with('-') => file = a.to_string(),
            _ => return Err(format!("sprite: unknown argument '{}'", a)),
        }
        i += 1;
    }
    if file.is_empty() || out.is_empty() {
        return Err("usage: doug sprite FILE.char -o OUT.png|OUT.txt [--view NAME] [--odd] [--scale N] [--set SLOT=VALUE ...]\n       doug sprite FILE.char --grid -o OUT.txt [--view NAME] [--set SLOT=VALUE ...]\n       doug sprite FILE.char --clip NAME -o OUT[.txt|.png|.gif] [--scale N] [--beside OTHER.char:CLIP]\n       doug sprite FILE.char --every-clip -o DIR   (pixel text of every clip, DIR/NAME.CLIP.txt, in one run)
       --bones draws each bone over the drawing or every frame: its line, tip and pivot
       --normals draws the normal map instead; --light day|dusk|night|neon|all relights the drawing or clip
       --water [#rrggbb] shows it at a water's edge with its rippling reflection
       --gradient #c0,#c1,...|gen=#base[:steps] recolours it through a ramp by value (a biome, a mood)
       --mirror flips it to face the other way
       --silhouette [#rrggbb] fills the figure with one flat colour (black): read by its shape alone
       --rim #rrggbb sets the rim colour of the light (the edge away from it)
       --upscale 2 doubles it with MMPX (pixel-art aware, no new colour) before --scale".to_string());
    }
    if rim.is_some() && light.is_none() {
        return Err("--rim goes with --light".to_string());
    }
    if normals && light.is_some() {
        return Err("--normals and --light: pick one".to_string());
    }
    if shadow.is_some() && (normals || light.is_some() || gradient.is_some()) {
        return Err("--silhouette is one flat colour: it does not go with --normals, --light or --gradient".to_string());
    }
    // A still picture draws none of a model's clips (their stances are a drawing each).
    let s = if clip.is_none() && !every && !grid && angles.is_none() {
        let (text, load) = file_and_loader(&file)?;
        parse_pick_only(&text, &load, &Pick::asked(&sets), Some(&[])).map_err(|e| format!("{}: {}", file, e))?
    } else {
        read_sprite_with(&file, &sets)?
    };
    // A frame as asked: its normal map, relit, or as drawn (`all`: the drawing and the three
    // lights side by side).
    let cxl = crate::sprite::lint::Ctx::of(&s);
    let look = |f: crate::sprite::Frame| -> crate::sprite::Frame {
        use crate::sprite::light::{normal_map, relight, Light};
        let preset = |n: &str| {
            let l = Light::preset(n).unwrap();
            Light { rim: rim.map(|c| c.map(|v| v as f64 / 255.0)).or(l.rim), ..l }
        };
        let f = match &gradient {
            Some(r) => crate::sprite::light::gradient(&f, &cxl, r),
            None => f,
        };
        let f = if mirror { crate::sprite::light::mirror(&f) } else { f };
        if let Some(c) = shadow {
            return crate::sprite::Frame { px: f.px.iter().map(|p| p.map(|_| c)).collect(), ..f };
        }
        if normals {
            return normal_map(&f, &cxl);
        }
        match light.as_deref() {
            None => f,
            Some("all") => {
                let mut row = vec![f.clone()];
                row.extend(Light::NAMES.iter().map(|n| relight(&f, &cxl, &preset(n))));
                let refs: Vec<&crate::sprite::Frame> = row.iter().collect();
                crate::io::tile(&refs, row.len(), 2, None)
            }
            Some(n) => relight(&f, &cxl, &preset(n)),
        }
    };
    let write = |path: &str, bytes: Vec<u8>| crate::io::write_atomic(std::path::Path::new(path), &bytes).map_err(|e| format!("{}: {}", path, e));
    if beside_of.is_some() && clip.is_none() {
        return Err("--beside goes with --clip".to_string());
    }
    if let Some(bone) = angles {
        return write(&out, angle_sheet_out(&s, &bone, compare, scale, out.ends_with(".txt"))?);
    }
    if grid {
        if clip.is_some() {
            return Err("--grid writes a drawing's region grid; it does not go with --clip".to_string());
        }
        return write(&out, grid_text(&s, view.as_deref())?.into_bytes());
    }
    // Every clip of the file as pixel text into a folder, in one run (the regression's batch).
    if every {
        if clip.is_some() || beside_of.is_some() {
            return Err("--every-clip writes all clips; it does not go with --clip or --beside".to_string());
        }
        let stem = std::path::Path::new(&file).file_stem().and_then(|f| f.to_str()).unwrap_or("sprite").to_string();
        std::fs::create_dir_all(&out).map_err(|e| format!("{}: {}", out, e))?;
        for c in &s.clips {
            let frames = crate::sprite::anim::render_clip_with(&s, &c.name, bones)?;
            write(&format!("{}/{}.{}.txt", out.trim_end_matches(['/', '\\']), stem, c.name), crate::sprite::format::clip_text(&c.name, &frames).into_bytes())?;
        }
        return Ok(());
    }
    if let Some(name) = clip {
        let mut frames = crate::sprite::anim::render_clip_with(&s, &name, bones)?;
        frames = frames.into_iter().map(|(ms, f)| (ms, look(f))).collect();
        if let Some(wc) = water {
            let low = crate::sprite::water::lowest(&frames.iter().map(|(_, f)| f).collect::<Vec<_>>());
            let depth = (low * 3 / 4).max(6);
            frames = frames.into_iter().enumerate().map(|(k, (ms, f))| (ms, crate::sprite::water::reflect(&f, wc, depth, k, low))).collect();
        }
        if up2 {
            frames = frames.into_iter().map(|(ms, f)| (ms, crate::sprite::upscale::mmpx(&f))).collect();
        }
        // Another clip to its right on one timeline, to compare two takes of a motion.
        if let Some(other) = beside_of {
            let (f2, c2) = other.rsplit_once(':').filter(|(f, _)| !f.is_empty()).ok_or("--beside is FILE.char:CLIP")?;
            let s2 = read_sprite(f2)?;
            frames = crate::sprite::anim::beside(&frames, &crate::sprite::anim::render_clip(&s2, c2)?, 2);
        }
        // An extension picks one output; none writes all three beside each other.
        let ext = std::path::Path::new(&out).extension().and_then(|e| e.to_str()).unwrap_or("").to_string();
        let base = if ext.is_empty() { out.clone() } else { out[..out.len() - ext.len() - 1].to_string() };
        if ext.is_empty() || ext == "txt" {
            write(&format!("{}.txt", base), crate::sprite::format::clip_text(&name, &frames).into_bytes())?;
        }
        if ext.is_empty() || ext == "png" {
            let (fw, fh) = (frames[0].1.w * scale, frames[0].1.h * scale);
            let all: Vec<&crate::sprite::Frame> = frames.iter().map(|(_, f)| f).collect();
            let png = format!("{}.png", base);
            // In one row, or in rows of `--columns` with a pixel between frames (on `--bg`).
            let (sheet, cols, rows) = match columns {
                Some(c) => (crate::io::tile(&all, c, 1, bg), c.min(frames.len()), (frames.len() + c - 1) / c),
                None => (crate::io::tile(&all, frames.len(), 0, bg), frames.len(), 1),
            };
            write(&png, crate::io::frame_png(&sheet, scale))?;
            let ms: Vec<String> = frames.iter().map(|(ms, _)| ms.to_string()).collect();
            let name_only = png.rsplit(['/', '\\']).next().unwrap_or(&png).replace('"', "\\\"");
            write(
                &format!("{}.json", base),
                format!(
                    "{{\"image\":\"{}\",\"frame_width\":{},\"frame_height\":{},\"columns\":{},\"rows\":{},\"frames\":{},\"durations_ms\":[{}]}}\n",
                    name_only, fw, fh, cols, rows, frames.len(), ms.join(",")
                )
                .into_bytes(),
            )?;
        }
        if ext.is_empty() || ext == "gif" {
            write(&format!("{}.gif", base), crate::io::gif(&frames, scale))?;
        }
        if !["", "txt", "png", "gif"].contains(&ext.as_str()) {
            return Err(format!("--clip writes .txt, .png or .gif (or all three without an extension), got '{}'", out));
        }
        return Ok(());
    }
    let mut f = look(if bones { crate::sprite::anim::render_bones(&s, view.as_deref())? } else { s.render(view.as_deref(), odd)? });
    if let Some(wc) = water {
        let low = crate::sprite::water::lowest(&[&f]);
        f = crate::sprite::water::reflect(&f, wc, (low * 3 / 4).max(6), 0, low);
    }
    if up2 {
        f = crate::sprite::upscale::mmpx(&f);
    }
    let bytes = if out.ends_with(".txt") {
        crate::sprite::format::pixel_text(&f).into_bytes()
    } else {
        crate::io::frame_png(&f, scale)
    };
    write(&out, bytes)
}

/// `--angles BONE`: the bone's angle sheet as `angle` blocks to paste into the .char (`.txt`), or
/// as a picture (`.png`): 8 angles a row, with `--compare` each row of the sheet under the same
/// angles turned live.
fn angle_sheet_out(s: &crate::sprite::Sprite, bone: &str, compare: bool, scale: usize, text: bool) -> Result<Vec<u8>, String> {
    use crate::sprite::sheet;
    let k = s.bones.iter().position(|b| b.name == bone).ok_or_else(|| format!("no bone '{}'", bone))?;
    let sh = s.sheets.get(&k).ok_or_else(|| format!("bone {} has no angles= (an angle sheet)", bone))?;
    if text {
        let mut t = format!("# The angle sheet of bone {}: {} angles. Paste an entry into the .char to approve it (and edit its
# pixels); an approved entry replaces the generated one. Entry 0 is the drawing itself.
", bone, sh.n);
        if compare {
            // The same checks on the item turned live with the bone's rotation (its colours kept).
            let b = &s.bones[k];
            for e in 1..sh.n {
                let a = e as f64 * 360.0 / sh.n as f64;
                let live = sheet::turned(&sh.rest, sh.pivot, a, b.method);
                let p = sheet::measure(sh, &live, a).problems(sh.straight.is_some());
                t.push_str(&format!("# turned live at {}: {}\n", a, if p.is_empty() { "faithful".to_string() } else { p.join(", ") }));
            }
        }
        for e in 1..sh.n {
            let a = e as f64 * 360.0 / sh.n as f64;
            let cells = &sh.entries[e];
            let mut cols: Vec<crate::sprite::Rgb> = cells.iter().map(|p| p.2).collect();
            cols.sort();
            cols.dedup();
            let keys = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
            let key = |c: crate::sprite::Rgb| keys.chars().nth(cols.iter().position(|&d| d == c).unwrap_or(0)).unwrap_or('?');
            let (x0, y0, x1, y1) = cells.iter().fold((i32::MAX, i32::MAX, i32::MIN, i32::MIN), |b, &(x, y, _)| (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y)));
            let f = sheet::measure(sh, cells, a);
            let pr = f.problems(sh.straight.is_some());
            t.push_str(&format!("# {} degrees ({}): {}
", a, if sh.approved[e] { "approved" } else { "generated" }, if pr.is_empty() { "faithful".to_string() } else { pr.join(", ") }));
            let kv: Vec<String> = cols.iter().map(|&c| format!("{}={}", key(c), crate::sprite::hex_of(c))).collect();
            t.push_str(&format!("angle {} {} at={},{} {}
", bone, a, x0, y0, kv.join(" ")));
            for y in y0..=y1 {
                let row: String = (x0..=x1).map(|x| cells.iter().find(|p| p.0 == x && p.1 == y).map_or('.', |p| key(p.2))).collect();
                t.push_str(&format!("    {}
", row));
            }
            t.push_str("end
");
        }
        return Ok(t.into_bytes());
    }
    let pics = crate::sprite::anim::angle_pictures(s, bone, compare)?;
    let per = 8usize;
    let (pw, ph) = (pics[0].2.w, pics[0].2.h);
    let rows_of = if compare { 2 } else { 1 };
    let cols = per.min(sh.n);
    let groups = (sh.n + per - 1) / per;
    let (w, h) = (cols * (pw + 1), groups * rows_of * (ph + 1));
    let mut px = vec![None; w * h];
    for (i, (_, sheet_row, f)) in pics.iter().enumerate() {
        let e = if compare { i / 2 } else { i };
        let r = (e / per) * rows_of + if compare && *sheet_row { 1 } else { 0 };
        let c = e % per;
        for y in 0..ph {
            for x in 0..pw {
                px[(r * (ph + 1) + y) * w + c * (pw + 1) + x] = f.px[y * pw + x];
            }
        }
    }
    Ok(crate::io::frame_png(&crate::sprite::Frame { w, h, px }, scale))
}

/// A drawing's region grid as a `rows` block, one char per pixel, to read and edit by hand: rows
/// indented under an x ruler, a `# y=N` comment every ten rows (both comments to the parser).
fn grid_text(s: &crate::sprite::Sprite, view: Option<&str>) -> Result<String, String> {
    let g = s.grid(view)?;
    let tens: String = (0..g.w).map(|x| if x % 10 == 0 { char::from(b'0' + (x / 10 % 10) as u8) } else { ' ' }).collect();
    let ones: String = (0..g.w).map(|x| char::from(b'0' + (x % 10) as u8)).collect();
    let mut t = format!(
        "# {} {}, {}x{}: the region grid, one char per pixel ('.' empty)\n# x {}\n# x {}\n{}\n",
        s.name,
        view.map_or("main drawing".to_string(), |v| format!("view {}", v)),
        g.w,
        g.h,
        tens.trim_end(),
        ones,
        view.map_or("rows".to_string(), |v| format!("view {}", v))
    );
    for y in 0..g.h {
        if y % 10 == 0 {
            t.push_str(&format!("# y={}\n", y));
        }
        t.push_str("    ");
        t.extend(g.cells[y * g.w..(y + 1) * g.w].iter());
        t.push('\n');
    }
    t.push_str("end\n");
    Ok(t)
}

/// Reads and parses a `.char` file; the files it names are read beside it.
fn read_sprite(file: &str) -> Result<crate::sprite::Sprite, String> {
    read_sprite_with(file, &[])
}

/// A file's text and a loader for the files it names (paths relative to it).
fn file_and_loader(file: &str) -> Result<(String, impl Fn(&str) -> Result<String, String>), String> {
    let dir = std::path::Path::new(file).parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {}", file, e))?;
    crate::sprite::format::note_read(file);
    let load = move |name: &str| -> Result<String, String> {
        let p = dir.join(name);
        crate::sprite::format::note_read(&p.to_string_lossy());
        std::fs::read_to_string(&p).map_err(|e| format!("{}: {}", p.display(), e))
    };
    Ok((text, load))
}

/// Reads and parses a `.char` file, a template's slots filled from `sets`.
fn read_sprite_with(file: &str, sets: &[(String, String)]) -> Result<crate::sprite::Sprite, String> {
    read_pick(file, &Pick::asked(sets))
}

fn read_pick(file: &str, pick: &Pick) -> Result<crate::sprite::Sprite, String> {
    let (text, load) = file_and_loader(file)?;
    parse_pick(&text, &load, pick).map_err(|e| format!("{}: {}", file, e))
}

fn parse_pick(text: &str, load: &crate::sprite::format::Loader, pick: &Pick) -> Result<crate::sprite::Sprite, String> {
    parse_pick_only(text, load, pick, None)
}

fn parse_pick_only(text: &str, load: &crate::sprite::format::Loader, pick: &Pick, only: Option<&[String]>) -> Result<crate::sprite::Sprite, String> {
    let p = pick.settled(text, load)?;
    crate::sprite::format::parse_only(text, load, &p.sets, p.palette.as_deref(), only)
}

/// The names of a file's variants; an error when it has none.
fn variant_names(file: &str) -> Result<Vec<String>, String> {
    let (text, load) = file_and_loader(file)?;
    let all = crate::sprite::template::variants(&text, &load).map_err(|e| format!("{}: {}", file, e))?;
    if all.is_empty() {
        return Err(format!("{}: --variant all: this file has no variant lines (see: doug spec cast)", file));
    }
    Ok(all.into_iter().map(|v| v.name).collect())
}

/// `SLOT=VALUE`, from `--set`.
fn slot_value(v: &str) -> Result<(String, String), String> {
    v.split_once('=').filter(|(k, _)| !k.is_empty()).map(|(k, v)| (k.to_string(), v.to_string())).ok_or_else(|| format!("--set is SLOT=VALUE, got '{}'", v))
}

/// A parse error with the line it is about and the card to read.
fn explain(text: &str, load: &crate::sprite::format::Loader, pick: &Pick, e: String) -> String {
    // A template's line numbers are those of the file it makes.
    let made = if crate::sprite::template::uses_templates(text) {
        match pick.settled(text, load).and_then(|p| crate::sprite::template::expand(text, load, &p.sets)) {
            Ok(t) => t,
            Err(_) => return e,
        }
    } else {
        text.to_string()
    };
    let n: Option<usize> = e.split("line ").nth(1).and_then(|t| t.split(|c: char| !c.is_ascii_digit()).next()).and_then(|n| n.parse().ok());
    let Some((n, line)) = n.and_then(|n| made.lines().nth(n.wrapping_sub(1)).map(|l| (n, l.trim()))) else { return e };
    let card = line.split_whitespace().next().and_then(crate::spec::about);
    format!("{}\n  {} | {}{}", e, n, line, card.map_or(String::new(), |c| format!("\n  see: doug spec {}", c)))
}

/// Reads a character for `make`: a mistake is shown with its line and the card about it.
fn read_explained(file: &str, pick: &Pick) -> Result<crate::sprite::Sprite, String> {
    let (text, load) = file_and_loader(file)?;
    parse_pick(&text, &load, pick).map_err(|e| format!("{}: {}", file, explain(&text, &load, pick, e)))
}

/// What to draw for `doug make`.
#[derive(Clone, Default)]
struct Job {
    pick: Pick,
    clips: Option<Vec<String>>,
    scale: Option<usize>,
}

/// The folder of a character under `out`: its name, then a single variant's.
fn folder(file: &str, job: &Job) -> std::path::PathBuf {
    let dir = std::path::PathBuf::from(stem(file));
    match job.pick.variant.as_deref() {
        Some(v) if v != "all" => dir.join(v),
        _ => dir,
    }
}

/// `dir/name` as it is printed.
fn shown(dir: &std::path::Path, name: &str) -> String {
    dir.join(name).to_string_lossy().replace('\\', "/")
}

/// Draws a character and writes its folder: `look.png`, `fix.png`, a GIF a clip, `report.json`.
fn make_into(file: &str, dir: &std::path::Path, job: &Job) -> Result<crate::make::Made, String> {
    let s = read_explained(file, &job.pick)?;
    let made = crate::make::make(&s, job.clips.as_deref(), true, job.scale)?;
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {}", dir.display(), e))?;
    let save = |name: &str, bytes: &[u8]| std::fs::write(dir.join(name), bytes).map_err(|e| format!("{}: {}", shown(dir, name), e));
    save("look.png", &crate::io::frame_png(&made.look, 1))?;
    match &made.fix {
        Some(f) => save("fix.png", &crate::io::frame_png(f, 1))?,
        // One from an earlier run would mislead.
        None => {
            let _ = std::fs::remove_file(dir.join("fix.png"));
        }
    }
    for c in &made.clips {
        save(&c.file(), &c.gif)?;
    }
    for (n, f) in &made.ways {
        save(&crate::make::ways_file(n), &crate::io::frame_png(f, 1))?;
    }
    save("report.json", format!("{}\n", made.json(&file.replace('\\', "/"), &|n| shown(dir, n))).as_bytes())?;
    Ok(made)
}

/// Every one of `jobs` made into its own folder of `dir`, a few at a time, and `cast.png`.
fn make_cast(file: &str, dir: &std::path::Path, jobs: &[(String, Job)]) -> Result<Vec<(String, crate::make::Made)>, String> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(Vec::new());
    let hands = (crate::par::threads() / 2).clamp(1, 6).min(jobs.len());
    std::thread::scope(|t| {
        for _ in 0..hands {
            t.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((name, job)) = jobs.get(i) else { break };
                let r = make_into(file, &dir.join(name), job).map_err(|e| format!("{}: {}", name, e));
                if let Ok(mut d) = done.lock() {
                    d.push((i, r));
                }
            });
        }
    });
    let mut all = done.into_inner().map_err(|_| "a drawing stopped".to_string())?;
    all.sort_by_key(|d| d.0);
    let all = all.into_iter().map(|(i, r)| r.map(|m| (jobs[i].0.clone(), m))).collect::<Result<Vec<_>, _>>()?;
    std::fs::write(dir.join("cast.png"), crate::io::frame_png(&crate::make::cast(&all), 1)).map_err(|e| format!("{}: {}", shown(dir, "cast.png"), e))?;
    Ok(all)
}

/// A line a variant: its result and what was found.
fn cast_text(dir: &std::path::Path, all: &[(String, crate::make::Made)]) -> String {
    let wide = all.iter().map(|a| a.0.chars().count()).max().unwrap_or(0);
    let mut out = format!("{} made\n  look at  {}\n", all.len(), shown(dir, "cast.png"));
    for (n, m) in all {
        let found: Vec<String> = m.todo.iter().map(|t| format!("{}{}", if t.grade == crate::sprite::lint::Grade::Fail { "FAIL " } else { "" }, t.rule)).collect();
        out.push_str(&format!("  {:<wide$}  {:<4}  {}{}\n", n, m.worst.word(), shown(dir, n), if found.is_empty() { String::new() } else { format!("  ({})", found.join(", ")) }));
    }
    out
}

/// `doug make FILE.char [-o DIR] [--clips A,B] [--scale N] [--set SLOT=VALUE] [--palette NAME]
/// [--variant NAME|all] [--each SLOT=A,B ...] [--json]`: draws, checks and writes everything at once
/// (`make::make`). `--variant all` and `--each` make a cast, a folder each. Fails when a check fails.
fn cmd_make(args: &[String]) -> Result<(), String> {
    use crate::sprite::lint::Grade;
    let (mut file, mut out, mut json) = (String::new(), String::new(), false);
    let mut job = Job::default();
    let mut each: Vec<(String, Vec<String>)> = Vec::new();
    let (mut pick, mut seed): (Option<usize>, u64) = (None, 0);
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let val = |i: usize| args.get(i + 1).cloned().ok_or_else(|| format!("{} needs a value", a));
        match a {
            "-o" | "--out" => { out = val(i)?; i += 1; }
            "--clips" => { job.clips = Some(val(i)?.split(',').map(|c| c.to_string()).collect()); i += 1; }
            "--set" => { job.pick.sets.push(slot_value(&val(i)?)?); i += 1; }
            "--each" => {
                let (k, v) = slot_value(&val(i)?).map_err(|_| "--each is SLOT=A,B,... (or palette=A,B)")?;
                each.push((k, v.split(',').map(|x| x.to_string()).collect()));
                i += 1;
            }
            "--scale" => {
                job.scale = Some(val(i)?.parse().ok().filter(|&n: &usize| n >= 1).ok_or("--scale needs a whole number, at least 1")?);
                i += 1;
            }
            "--json" => json = true,
            "--pick" => { pick = Some(val(i)?.parse().ok().filter(|&n: &usize| (1..=64).contains(&n)).ok_or("--pick is how many mixes, 1 to 64")?); i += 1; }
            "--seed" => { seed = val(i)?.parse().map_err(|_| "--seed is a whole number")?; i += 1; }
            _ if file.is_empty() && !a.starts_with('-') => file = a.to_string(),
            _ => return Err(format!("make: unknown argument '{}'", a)),
        }
        i += 1;
    }
    if file.is_empty() {
        return Err("usage: doug make FILE.char [-o DIR] [--clips A,B,...] [--scale N] [--set SLOT=VALUE ...] [--palette NAME] [--variant NAME|all] [--each SLOT=A,B,... ...] [--pick N [--seed S]] [--json]".to_string());
    }
    if pick.is_some() && each.is_empty() {
        return Err("--pick chooses among the mixes of --each: give --each SLOT=A,B,...".to_string());
    }
    job.pick = Pick::asked(&job.pick.sets);
    let dir = if out.is_empty() { std::path::Path::new("out").join(folder(&file, &job)) } else { std::path::PathBuf::from(&out) };
    if job.pick.variant.as_deref() != Some("all") && each.is_empty() {
        let made = make_into(&file, &dir, &job)?;
        let at = |n: &str| shown(&dir, n);
        print!("{}", if json { format!("{}\n", made.json(&file.replace('\\', "/"), &at)) } else { made.text(Some(&at)) + &live::waiting(&file) });
        return if made.worst == Grade::Fail { Err(String::new()) } else { Ok(()) };
    }
    let jobs = cast_jobs(&file, &job, &each, pick.map(|n| (n, seed)))?;
    let all = make_cast(&file, &dir, &jobs)?;
    if json {
        let each: Vec<String> = all.iter().map(|(n, m)| format!("{{\"variant\":{},\"report\":{}}}", json_str(n), m.json(&file.replace('\\', "/"), &|f| shown(&dir.join(n), f)))).collect();
        println!("{{\"cast\":{},\"variants\":[{}]}}", json_str(&shown(&dir, "cast.png")), each.join(","));
    } else {
        print!("{}", cast_text(&dir, &all));
    }
    if all.iter().any(|a| a.1.worst == Grade::Fail) { Err(String::new()) } else { Ok(()) }
}

/// `doug contact FILE.char [--clips A,B] [--scale N] [--set SLOT=VALUE] [-o OUT.png]`: every clip
/// on one sheet (`board::contact`), its hit-stop holds folded into the hitting frame, in
/// `out/NAME/contact.png`.
fn cmd_contact(args: &[String]) -> Result<(), String> {
    const USE: &str = "usage: doug contact FILE.char [--clips A,B,...] [--scale N] [--set SLOT=VALUE ...] [--palette NAME] [--variant NAME] [-o OUT.png]";
    let (mut file, mut out, mut only, mut scale, mut sets) = (None, None, None, 2usize, Vec::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().ok_or_else(|| format!("{} needs a value", a));
        match a.as_str() {
            "-o" | "--out" => out = Some(val()?.clone()),
            "--clips" => only = Some(val()?.split(',').filter(|c| !c.is_empty()).map(|c| c.to_string()).collect::<Vec<_>>()),
            "--scale" => scale = val()?.parse().ok().filter(|n: &usize| (1..=8).contains(n)).ok_or("--scale is 1 to 8")?,
            "--set" => sets.push(slot_value(val()?)?),
            _ if file.is_none() && !a.starts_with('-') => file = Some(a),
            _ => return Err(format!("contact: unknown argument '{}'", a)),
        }
    }
    let file = file.ok_or(USE)?;
    let (sheet, clips, frames) = contact_sheet(file, &Pick::asked(&sets), only.as_deref(), scale)?;
    let out = out.unwrap_or_else(|| shown(&std::path::Path::new("out").join(stem(file)), "contact.png"));
    if let Some(d) = std::path::Path::new(&out).parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {}", d.display(), e))?;
    }
    std::fs::write(&out, crate::io::frame_png(&sheet, 1)).map_err(|e| format!("{}: {}", out, e))?;
    println!("{}: {} clips, {} frames", out, clips, frames);
    Ok(())
}

/// Every clip of a file on one sheet, with how many clips and frames it shows.
fn contact_sheet(file: &str, pick: &Pick, only: Option<&[String]>, scale: usize) -> Result<(crate::sprite::Frame, usize, usize), String> {
    let (text, load) = file_and_loader(file)?;
    let s = parse_pick_only(&text, &load, pick, only).map_err(|e| format!("{}: {}", file, e))?;
    let names = s.clip_names(only);
    if names.is_empty() {
        return Err(format!("{}: no clips", file));
    }
    let drawn = crate::par::each(&names, |n| crate::sprite::anim::render_clip(&s, n)).into_iter().collect::<Result<Vec<_>, _>>()?;
    let mut clips = Vec::new();
    for (n, frames) in names.iter().zip(&drawn) {
        let c = s.clips.iter().find(|c| &c.name == n).ok_or_else(|| format!("no clip '{}'", n))?;
        let mut shots: Vec<crate::board::Shot> = Vec::new();
        for (k, (ms, f)) in frames.iter().enumerate() {
            let cf = c.frames.get(k);
            // A hit-stop's held frames are the hitting frame's stop.
            if cf.is_some_and(|f| f.held) {
                if let Some(last) = shots.last_mut() {
                    last.stop += ms;
                    continue;
                }
            }
            shots.push(crate::board::Shot { frame: f, ms: *ms, events: cf.map_or(Vec::new(), |f| f.events.clone()), stop: 0.0 });
        }
        clips.push((n.clone(), c.looped, shots, crate::sprite::anim::clip_frame_data(c)));
    }
    let n = clips.iter().map(|c| c.2.len()).sum();
    Ok((crate::board::contact(&clips, 2400, scale), clips.len(), n))
}

/// `doug look FILE.char [--clip NAME] [--frames A-B] [--view NAME] [--area X0,Y0,X1,Y1] [-o OUT.png]
/// [--set SLOT=VALUE]`: a few pictures, large (`look::look`), in `out/NAME/look-CLIP-A-B.png`.
fn cmd_look(args: &[String]) -> Result<(), String> {
    const USE: &str = "usage: doug look FILE.char [--clip NAME [--frames 4-7]] [--view NAME] [--area X0,Y0,X1,Y1] [--set SLOT=VALUE ...] [--palette NAME] [--variant NAME] [-o OUT.png]";
    let (mut file, mut out, mut ask, mut sets) = (None, None, crate::look::Ask::default(), Vec::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().ok_or_else(|| format!("{} needs a value", a));
        match a.as_str() {
            "-o" | "--out" => out = Some(val()?.clone()),
            "--clip" => ask.clip = Some(val()?.clone()),
            "--view" => ask.view = Some(val()?.clone()),
            "--frames" => ask.frames = Some(crate::look::frames(val()?)?),
            "--area" => ask.area = Some(crate::look::area(val()?)?),
            "--set" => sets.push(slot_value(val()?)?),
            _ if file.is_none() && !a.starts_with('-') => file = Some(a),
            _ => return Err(format!("look: unknown argument '{}'", a)),
        }
    }
    let file = file.ok_or(USE)?;
    let (pic, text) = crate::look::look(&read_explained(file, &Pick::asked(&sets))?, &ask)?;
    let out = out.unwrap_or_else(|| {
        let what = ask.clip.as_ref().or(ask.view.as_ref()).map_or("main", |n| n.as_str()).replace(['/', '\\', ':'], "_");
        shown(&std::path::Path::new("out").join(stem(file)), &format!("look-{}{}.png", what, ask.frames.map_or(String::new(), |f| format!("-{}-{}", f.0, f.1))))
    });
    if let Some(d) = std::path::Path::new(&out).parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {}", d.display(), e))?;
    }
    std::fs::write(&out, crate::io::frame_png(&pic, 1)).map_err(|e| format!("{}: {}", out, e))?;
    println!("look at  {}\n{}", out, text.trim_end());
    Ok(())
}

/// The jobs of a cast: each of the file's variants (`--variant all`), and every mix of `each`.
/// `pick`: of all the mixes, that many, the same ones for the same seed (in their order).
fn cast_jobs(file: &str, job: &Job, each: &[(String, Vec<String>)], pick: Option<(usize, u64)>) -> Result<Vec<(String, Job)>, String> {
    let mut jobs: Vec<(String, Job)> = if job.pick.variant.as_deref() == Some("all") {
        // The character as the file gives it, then its variants.
        std::iter::once(None).chain(variant_names(file)?.into_iter().map(Some)).map(|v| {
            let mut j = job.clone();
            j.pick.variant = v.clone();
            (v.unwrap_or_else(|| "plain".to_string()), j)
        }).collect()
    } else {
        vec![(String::new(), job.clone())]
    };
    for (slot, values) in each {
        jobs = jobs.into_iter().flat_map(|(name, j)| {
            values.iter().map(move |v| {
                let mut j = j.clone();
                if slot == "palette" { j.pick.palette = Some(v.clone()) } else { j.pick.sets.push((slot.clone(), v.clone())) }
                let word: String = v.chars().map(|c| if c.is_alphanumeric() || c == '-' { c } else { '_' }).collect();
                (if name.is_empty() { word } else { format!("{}-{}", name, word) }, j)
            }).collect::<Vec<_>>()
        }).collect();
        if jobs.len() > 1 << 16 {
            return Err(format!("make: over {} mixes", 1 << 16));
        }
    }
    if let Some((n, seed)) = pick {
        jobs = chosen(jobs, n, seed);
    }
    if jobs.len() > 64 {
        return Err(format!("make: {} mixes; 64 at most in one run (--pick N takes some of them)", jobs.len()));
    }
    let mut names: Vec<&String> = jobs.iter().map(|j| &j.0).collect();
    names.sort();
    if names.windows(2).any(|w| w[0] == w[1]) {
        return Err("make: two of the mixes have one name (a value is given twice)".to_string());
    }
    Ok(jobs)
}

/// `n` of `all`, chosen by `seed` (a SplitMix64 shuffle: the same seed, the same ones), kept in
/// their order.
fn chosen<T>(all: Vec<T>, n: usize, seed: u64) -> Vec<T> {
    let mut state = seed;
    let mut next = move || {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    };
    let mut order: Vec<usize> = (0..all.len()).collect();
    for i in (1..order.len()).rev() {
        order.swap(i, (next() % (i as u64 + 1)) as usize);
    }
    let mut keep: Vec<usize> = order.into_iter().take(n).collect();
    keep.sort();
    let mut all: Vec<Option<T>> = all.into_iter().map(Some).collect();
    keep.into_iter().filter_map(|i| all[i].take()).collect()
}

/// `doug mcp`: serves the tools of `mcp.rs` on stdin and stdout until stdin ends.
fn cmd_mcp(args: &[String]) -> Result<(), String> {
    use std::io::{BufRead, Write};
    match args {
        [] => {}
        // An app with no project folder starts it anywhere: its files go here.
        [k, dir] if k == "--dir" => {
            std::fs::create_dir_all(dir).and_then(|_| std::env::set_current_dir(dir)).map_err(|e| format!("{}: {}", dir, e))?;
        }
        _ => return Err("usage: doug mcp [--dir DIR] (an app starts it; to connect yours: doug setup)".to_string()),
    }
    let mut server = crate::mcp::Server::new(&mcp_tool);
    let mut input = std::io::stdin().lock();
    let mut line = Vec::new();
    loop {
        line.clear();
        match input.read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => return Ok(()),
            Ok(_) => {}
        }
        let text = String::from_utf8_lossy(&line);
        if text.trim().is_empty() {
            continue;
        }
        if let Some(reply) = server.answer(text.trim()) {
            let mut out = std::io::stdout().lock();
            // The client is gone when this fails.
            if writeln!(out, "{}", reply).and_then(|_| out.flush()).is_err() {
                return Ok(());
            }
        }
    }
}

/// One tool's work: what `doug spec`, `new`, `make` and `export` do, answered with words and pictures.
fn mcp_tool(name: &str, args: &crate::adapt::json::Json) -> Result<Vec<crate::mcp::Content>, String> {
    use crate::adapt::json::Json;
    use crate::mcp::Content::{Png, Text};
    let word = |k: &str| args.get(k).and_then(|v| v.as_str()).filter(|v| !v.is_empty()).map(|v| v.to_string());
    let need = |k: &str| word(k).ok_or_else(|| format!("{}: '{}' is required", name, k));
    let list = |k: &str| args.get(k).and_then(|v| v.as_arr()).map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect::<Vec<_>>()).filter(|v| !v.is_empty());
    let pick = || Pick {
        sets: args.get("set").and_then(|v| v.as_obj()).map_or(Vec::new(), |o| {
            o.iter().map(|(k, v)| (k.clone(), match v {
                Json::Str(s) => s.clone(),
                v => crate::adapt::json::write(v),
            })).collect()
        }),
        palette: word("palette"),
        variant: word("variant"),
    };
    let kind = |f: String, ext: &str| match std::path::Path::new(&f).extension() {
        None => Ok(format!("{}.{}", f, ext)),
        Some(e) if e == ext => Ok(f),
        _ => Err(format!("'{}' is not a .{} file", f, ext)),
    };
    let char_file = |f: String| kind(f, "char");
    let whole = |f: &str| std::path::absolute(f).map_or(f.to_string(), |p| shown(&p, "").trim_end_matches('/').to_string());
    let room = |f: &str| match std::path::Path::new(f).parent() {
        Some(p) if !p.as_os_str().is_empty() => std::fs::create_dir_all(p).map_err(|e| format!("{}: {}", p.display(), e)),
        _ => Ok(()),
    };
    // The file's text with the call's `edits` made or its `text` in its place, when it has either.
    let asked = |f: &str| match (args.get("edits").and_then(|v| v.as_arr()).filter(|e| !e.is_empty()), args.get("text").and_then(|v| v.as_str())) {
        (Some(_), Some(_)) => Err(format!("{}: give 'edits' or 'text', not both", name)),
        (Some(e), None) => {
            let now = std::fs::read_to_string(f).map_err(|e| format!("{}: {}", f, e))?;
            let pairs = e.iter().map(|e| e.get("old").and_then(|v| v.as_str()).zip(e.get("new").and_then(|v| v.as_str()))).collect::<Option<Vec<_>>>().ok_or("each of 'edits' has 'old' and 'new' text")?;
            edited(&now, &pairs).map(Some).map_err(|e| format!("{}: {}; nothing was written", f, e))
        }
        (None, t) => Ok(t.map(|t| t.to_string())),
    };
    match name {
        "doug_spec" => {
            let t = word("topic").unwrap_or_else(|| "start".to_string());
            crate::spec::card(&t).map(|c| vec![Text(c)]).ok_or_else(|| format!("no topic '{}' (has: {})", t, crate::spec::topics()))
        }
        "doug_new" => {
            let (starter, file) = (need("starter")?, char_file(need("file")?)?);
            if !crate::spec::STARTERS.iter().any(|s| s.0 == starter) {
                return Err(format!("no starter '{}' ({})", starter, crate::spec::starters(", ")));
            }
            room(&file)?;
            cmd_new(&[starter, "-o".to_string(), file.clone()])?;
            live::keep(&file);
            let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {}", file, e))?;
            Ok(vec![Text(format!("{} written. Next: doug_make with this file, to see it. Its text:\n\n{}", whole(&file), text))])
        }
        "doug_make" => {
            let job = Job { pick: pick(), clips: list("clips"), scale: None };
            let text = args.get("text").and_then(|v| v.as_str());
            let made = match (word("file"), text) {
                (None, None) => return Err("doug_make: give 'file' or 'text'".to_string()),
                (None, Some(t)) => {
                    if job.pick.variant.as_deref() == Some("all") {
                        return Err("doug_make: variant all needs a file".to_string());
                    }
                    let load = |f: &str| Err(format!("{}: a preview of text reads no other files; save it with 'file'", f));
                    let s = parse_pick(t, &load, &job.pick).map_err(|e| explain(t, &load, &job.pick, e))?;
                    let m = crate::make::make(&s, job.clips.as_deref(), false, None)?;
                    (m.text(None), m)
                }
                (Some(f), t) => {
                    let f = char_file(f)?;
                    if let Some(new) = asked(&f)? {
                        if t.is_none() {
                            // An edit that breaks the file leaves it as it was.
                            let (_, load) = file_and_loader(&f)?;
                            parse_pick(&new, &load, &Pick { variant: None, ..job.pick.clone() }).map_err(|e| format!("not written, {} is as it was: {}", f, explain(&new, &load, &Pick::default(), e)))?;
                        }
                        room(&f)?;
                        live::keep(&f);
                        std::fs::write(&f, new).map_err(|e| format!("{}: {}", f, e))?;
                    }
                    let f = whole(&f);
                    let dir = std::path::Path::new(&f).parent().unwrap_or(std::path::Path::new("")).join("out").join(folder(&f, &job));
                    if job.pick.variant.as_deref() == Some("all") {
                        let all = make_cast(&f, &dir, &cast_jobs(&f, &job, &[], None)?)?;
                        return Ok(vec![Text(cast_text(&dir, &all)), Png(crate::io::frame_png(&crate::make::cast(&all), 1))]);
                    }
                    let m = make_into(&f, &dir, &job)?;
                    live::keep(&f);
                    (m.text(Some(&|n| shown(&dir, n))) + &live::waiting(&f), m)
                }
            };
            let mut out = vec![Text(made.0), Png(crate::io::frame_png(&made.1.look, 1))];
            // Every way of a clip only when it was asked for by name: they are big pictures.
            for (n, f) in made.1.ways.iter().filter(|_| job.clips.is_some()) {
                out.push(Text(format!("{} from every way:", n)));
                out.push(Png(crate::io::frame_png(f, 1)));
            }
            if let Some(f) = &made.1.fix {
                out.push(Text("The pixels to fix, marked:".to_string()));
                out.push(Png(crate::io::frame_png(f, 1)));
            }
            Ok(out)
        }
        "doug_scene" => {
            let f = kind(need("file")?, "scene")?;
            if let Some(new) = asked(&f)? {
                crate::scene::parse(&new).map_err(|e| format!("not written: {}: {}", f, e))?;
                room(&f)?;
                std::fs::write(&f, new).map_err(|e| format!("{}: {}", f, e))?;
            }
            let f = whole(&f);
            let (s, frames) = scene_frames(&f)?;
            let look = match args.get("at").and_then(|v| v.as_f64()) {
                Some(ms) => return Ok(vec![Text(format!("{} at {:.0} ms", s.name, ms)), Png(crate::io::frame_png(&moment(&frames, ms), 4))]),
                None => crate::io::frame_png(&moments(&frames), 2),
            };
            let dir = std::path::Path::new(&f).parent().unwrap_or(std::path::Path::new("")).join("out").join(stem(&f));
            std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {}", dir.display(), e))?;
            let gif = dir.join("scene.gif");
            std::fs::write(&gif, crate::io::gif(&frames, 3)).map_err(|e| format!("{}: {}", gif.display(), e))?;
            let long: f64 = frames.iter().map(|f| f.0).sum();
            Ok(vec![Text(format!("{} {}x{}, {:.0} ms. The GIF, for the user to open: {}\nTwelve moments, left to right, top to bottom, {:.0} ms apart:", s.name, s.w, s.h, long, shown(&dir, "scene.gif"), long / 12.0)), Png(look)])
        }
        "doug_look" => {
            let ask = crate::look::Ask {
                clip: word("clip"),
                view: word("view"),
                frames: word("frames").map(|f| crate::look::frames(&f)).transpose()?,
                area: word("area").map(|a| crate::look::area(&a)).transpose()?,
            };
            let (pic, text) = crate::look::look(&read_explained(&char_file(need("file")?)?, &pick())?, &ask)?;
            Ok(vec![Text(text), Png(crate::io::frame_png(&pic, 1))])
        }
        "doug_contact" => {
            let only: Option<Vec<String>> = args.get("clips").and_then(|v| v.as_arr()).map(|a| a.iter().filter_map(|c| c.as_str().map(|c| c.to_string())).collect());
            let (pic, clips, frames) = contact_sheet(&char_file(need("file")?)?, &pick(), only.as_deref(), 2)?;
            Ok(vec![Text(format!("{} clips, {} frames: each frame with its ms, events framed yellow, the hitting frame framed red with its hit-stop", clips, frames)), Png(crate::io::frame_png(&pic, 1))])
        }
        "doug_live" => live::open_page(args.get("open").and_then(|v| v.as_bool()) != Some(false)).map(|t| vec![Text(t)]),
        "doug_notes" => {
            let f = need("file")?;
            let f = if f.ends_with(".scene") { f } else { char_file(f)? };
            let done = args.get("done").and_then(|v| v.as_arr()).unwrap_or(&[]);
            let done = done.iter().map(|d| d.get("id").and_then(|v| v.as_i64()).and_then(|v| usize::try_from(v).ok()).zip(d.get("answer").and_then(|v| v.as_str()).map(|a| a.to_string()))).collect::<Option<Vec<_>>>().ok_or("each of 'done' has an 'id' and an 'answer'")?;
            let (t, pic) = live::notes(&whole(&f), &done)?;
            Ok(std::iter::once(Text(t)).chain(pic.map(|p| Png(crate::io::frame_png(&p, 1)))).collect())
        }
        "doug_read" => match word("file") {
            Some(f) if [".char", ".scene", ".style", ".parts"].iter().any(|e| f.ends_with(e)) => std::fs::read_to_string(&f).map(|t| vec![Text(t)]).map_err(|e| format!("{}: {}", f, e)),
            Some(f) => Err(format!("'{}' is not a .char, .scene, .style or .parts file", f)),
            None => {
                let here = std::env::current_dir().map_err(|e| e.to_string())?;
                let found = our_files(&here);
                let list = if found.is_empty() { "no .char or .scene file yet: doug_new writes one".to_string() } else { found.join("\n") };
                Ok(vec![Text(format!("in {}:\n{}", shown(&here, "").trim_end_matches('/'), list))])
            }
        },
        "doug_export" => {
            let (file, out) = (char_file(need("file")?)?, need("out")?);
            if !out.ends_with(".json") {
                return Err(format!("doug_export: out is a .json file, got '{}'", out));
            }
            let stops = match args.get("hitstop").and_then(|v| v.as_str()) {
                None | Some("frames") => false,
                Some("data") => true,
                Some(v) => return Err(format!("doug_export: hitstop is data or frames, got '{}'", v)),
            };
            let godot = args.get("godot").and_then(|v| v.as_bool()) == Some(true);
            let weapon = args.get("weapon").and_then(|v| v.as_bool()) == Some(true);
            let trim = godot || args.get("trim").and_then(|v| v.as_bool()) == Some(true);
            let opts = Export { format: "aseprite".to_string(), only: list("clips"), normals: args.get("normals").and_then(|v| v.as_bool()) == Some(true), stops, trim, points: list("points").unwrap_or_default(), areas: list("areas").unwrap_or_default(), colours: args.get("colours").and_then(|v| v.as_f64()).map(|n| (n as usize).clamp(2, 256)), packed: args.get("packed").and_then(|v| v.as_bool()) == Some(true), skins: list("skins").unwrap_or_default(), mask: list("mask").unwrap_or_default(), hull: args.get("hull").and_then(|v| v.as_f64()).map_or(0, |n| (n as usize).clamp(3, 32)), godot, weapon, ..Export::default() };
            if opts.weapon && opts.mask.is_empty() {
                return Err("weapon cuts what the mask joints carry out as its own sheet: it goes with mask".to_string());
            }
            if !opts.skins.is_empty() && !opts.packed {
                return Err("skins adds rows to the packed sheet's palette: it goes with packed".to_string());
            }
            let wrote = export_all(&file, &out, &pick(), &opts)?;
            Ok(vec![Text(format!("written in {}: {} (each with its .png beside it)", whole("."), wrote.join(", ")))])
        }
        "doug_build" => {
            let jobs = need("jobs")?;
            let most = args.get("at_once").and_then(|v| v.as_f64()).map(|n| n.max(1.0) as usize);
            let force = args.get("force").and_then(|v| v.as_bool()) == Some(true);
            let (said, failed) = build_jobs(&jobs, most, force)?;
            let mut text = said;
            for f in &failed {
                text.push_str(&format!("\n{}", f));
            }
            Ok(vec![Text(text)])
        }
        _ => Err(format!("no tool '{}'", name)),
    }
}

/// A text with each `old` made `new`, in order; each `old` must be there once.
fn edited(text: &str, edits: &[(&str, &str)]) -> Result<String, String> {
    // A file with Windows line ends is matched by, and keeps, the plain ones.
    let mut out = text.replace("\r\n", "\n");
    for (i, (old, new)) in edits.iter().enumerate() {
        let old = old.replace("\r\n", "\n");
        match if old.is_empty() { 0 } else { out.matches(&old).count() } {
            1 => out = out.replacen(&old, new, 1),
            0 => return Err(format!("edit {}: this 'old' text is not in the file (doug_read shows it): {}", i + 1, old.lines().next().unwrap_or("(empty)"))),
            n => return Err(format!("edit {}: this 'old' text is in the file {} times; add a line beside it: {}", i + 1, n, old.lines().next().unwrap_or(""))),
        }
    }
    Ok(out)
}

/// The .char and .scene files in a folder and the folders in it.
fn our_files(dir: &std::path::Path) -> Vec<String> {
    let list = |d: &std::path::Path| std::fs::read_dir(d).map_or(Vec::new(), |r| r.flatten().map(|e| e.path()).collect::<Vec<_>>());
    let ours = |p: &std::path::PathBuf| p.extension().map_or(false, |e| e == "char" || e == "scene");
    let top = list(dir);
    let below = top.iter().filter(|p| p.is_dir()).flat_map(|p| list(p));
    let mut out: Vec<String> = top.iter().cloned().chain(below).filter(ours).filter_map(|p| p.strip_prefix(dir).ok().map(|p| p.to_string_lossy().replace('\\', "/"))).collect();
    out.sort();
    out.truncate(200);
    out
}

/// `doug setup [claude|agy]`: how to connect an app to doug, or Claude Code / Antigravity
/// connected: the skill's files written from inside the program, and the app's `mcp add` run.
fn cmd_setup(args: &[String]) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?.to_string_lossy().into_owned();
    let home = std::env::var("USERPROFILE").or(std::env::var("HOME")).map_err(|_| "no home folder (HOME is not set)")?;
    let home = std::path::Path::new(&home);
    match args.iter().map(|a| a.as_str()).collect::<Vec<_>>()[..] {
        [] => {
            print!("{}", crate::setup::guide(&exe, &home.join("doug").to_string_lossy()));
            Ok(())
        }
        ["claude"] => {
            let base = std::env::var("CLAUDE_CONFIG_DIR").map_or(home.join(".claude"), std::path::PathBuf::from);
            let to = base.join("skills").join("doug-sprites");
            write_skill(&to)?;
            println!("skill       {}", shown(&to, "SKILL.md"));
            let add = ["mcp", "add", "--scope", "user", "doug", "--", exe.as_str(), "mcp"];
            // On Windows it is claude.exe or, from npm, claude.cmd.
            let found = ["claude", "claude.cmd"].iter().copied().find_map(|c| std::process::Command::new(c).args(add).output().ok().map(|o| (c, o)));
            let by_hand = format!("claude mcp add --scope user doug -- \"{}\" mcp", exe);
            match found {
                Some((_, o)) if o.status.success() => println!("MCP server  added to Claude Code, for every project"),
                Some((c, o)) if String::from_utf8_lossy(&o.stderr).contains("already exists") => {
                    let current = std::process::Command::new(c)
                        .args(["mcp", "get", "doug"])
                        .output()
                        .ok()
                        .filter(|g| g.status.success())
                        .and_then(|g| {
                            String::from_utf8_lossy(&g.stdout)
                                .lines()
                                .find_map(|l| l.trim().strip_prefix("Command:").map(|v| v.trim().to_string()))
                        });
                    let matches = |a: &str, b: &str| if cfg!(windows) { a.eq_ignore_ascii_case(b) } else { a == b };
                    match current {
                        Some(cmd) if !matches(&cmd, &exe) => {
                            let rm = std::process::Command::new(c).args(["mcp", "remove", "--scope", "user", "doug"]).output().map_err(|e| format!("claude mcp remove failed: {}", e))?;
                            if !rm.status.success() {
                                return Err(format!("claude mcp remove failed: {}\n  try: claude mcp remove --scope user doug && {}", String::from_utf8_lossy(&rm.stderr).trim(), by_hand));
                            }
                            let readd = std::process::Command::new(c).args(add).output().map_err(|e| format!("claude mcp add failed: {}", e))?;
                            if !readd.status.success() {
                                return Err(format!("claude mcp add failed: {}\n  try: {}", String::from_utf8_lossy(&readd.stderr).trim(), by_hand));
                            }
                            println!("MCP server  updated in Claude Code ({} -> {})", cmd, exe);
                        }
                        _ => println!("MCP server  was there already (claude mcp get doug shows it)"),
                    }
                }
                Some((_, o)) => return Err(format!("claude mcp add failed: {}\n  try: {}", String::from_utf8_lossy(&o.stderr).trim(), by_hand)),
                None => return Err(format!("the skill is in place, but no `claude` command was found to add the MCP server\n  with Claude Code installed, run: {}", by_hand)),
            }
            println!("\nOpen a new Claude Code session and ask: \"draw me a fox in pixel art, with a walk\".");
            Ok(())
        }
        ["agy"] => {
            let to = home.join(".gemini").join("config").join("skills").join("doug-sprites");
            write_skill(&to)?;
            println!("skill       {}", shown(&to, "SKILL.md"));
            let add = ["mcp", "add", "doug", exe.as_str(), "mcp"];
            let ran = ["agy", "agy.cmd"].iter().find_map(|c| std::process::Command::new(c).args(add).output().ok());
            let by_hand = format!("agy mcp add doug \"{}\" mcp", exe);
            match ran {
                Some(o) if o.status.success() => println!("MCP server  added to Antigravity, for every project"),
                Some(o) => return Err(format!("agy mcp add failed: {}\n  try: {}", String::from_utf8_lossy(&o.stderr).trim(), by_hand)),
                None => return Err(format!("the skill is in place, but no `agy` command was found to add the MCP server\n  with Antigravity CLI installed, run: {}", by_hand)),
            }
            println!("\nOpen a new Antigravity session and ask: \"draw me a fox in pixel art, with a walk\".");
            Ok(())
        }
        ["skills"] => {
            let claude = std::env::var("CLAUDE_CONFIG_DIR").map_or(home.join(".claude"), std::path::PathBuf::from);
            let wrote = refresh_skills(&[claude.join("skills").join("doug-sprites"), home.join(".gemini").join("config").join("skills").join("doug-sprites")])?;
            if wrote.is_empty() {
                println!("no skill of doug's installed (doug setup claude|agy installs one)");
            }
            for to in wrote {
                println!("skill       {}", shown(&to, "SKILL.md"));
            }
            Ok(())
        }
        _ => Err("usage: doug setup [claude|agy|skills]".to_string()),
    }
}

/// This program's skill written over each of these folders that holds one of doug's skills already;
/// the others are left alone. The folders written.
fn refresh_skills(places: &[std::path::PathBuf]) -> Result<Vec<std::path::PathBuf>, String> {
    let mut wrote = Vec::new();
    for to in places {
        if std::fs::read_to_string(to.join("SKILL.md")).is_ok_and(|t| crate::setup::is_ours(&t)) {
            write_skill(to)?;
            wrote.push(to.clone());
        }
    }
    Ok(wrote)
}

/// The agent skill's files, written from inside the program over an earlier copy of the same skill,
/// removing files an older version had that are no longer in the skill.
fn write_skill(to: &std::path::Path) -> Result<(), String> {
    if to.exists() && !std::fs::read_to_string(to.join("SKILL.md")).map_or(false, |t| crate::setup::is_ours(&t)) {
        return Err(format!("not touched: {} is there and is not this skill", to.display()));
    }
    let keep: std::collections::HashSet<&str> = crate::setup::SKILL.iter().map(|(n, _)| *n).collect();
    for (name, text) in crate::setup::SKILL {
        let p = to.join(name);
        crate::io::write_atomic(&p, text.replace("\r\n", "\n").as_bytes()).map_err(|e| format!("{}: {}", p.display(), e))?;
    }
    prune_skill(to, to, &keep)?;
    Ok(())
}

fn prune_skill(dir: &std::path::Path, root: &std::path::Path, keep: &std::collections::HashSet<&str>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {}", dir.display(), e))?;
    for entry in entries {
        let p = entry.map_err(|e| format!("{}: {}", dir.display(), e))?.path();
        if p.is_dir() {
            prune_skill(&p, root, keep)?;
            if std::fs::read_dir(&p).map_or(false, |mut r| r.next().is_none()) {
                std::fs::remove_dir(&p).map_err(|e| format!("{}: {}", p.display(), e))?;
            }
        } else if let Ok(rel) = p.strip_prefix(root) {
            let name = rel.to_string_lossy().replace('\\', "/");
            if !keep.contains(name.as_str()) {
                std::fs::remove_file(&p).map_err(|e| format!("{}: {}", p.display(), e))?;
            }
        }
    }
    Ok(())
}

/// `doug new TEMPLATE.char [--set SLOT=VALUE ...] -o NEW.char`: writes a plain character file from
/// a template (its base files merged, slots filled, parts placed), to edit like any other.
fn cmd_new(args: &[String]) -> Result<(), String> {
    let mut file = String::new();
    let mut out = String::new();
    let mut sets: Vec<(String, String)> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let val = |i: usize| args.get(i + 1).cloned().ok_or_else(|| format!("{} needs a value", a));
        match a {
            "-o" | "--out" => { out = val(i)?; i += 1; }
            "--set" => { sets.push(slot_value(&val(i)?)?); i += 1; }
            _ if file.is_empty() && !a.starts_with('-') => file = a.to_string(),
            _ => return Err(format!("new: unknown argument '{}'", a)),
        }
        i += 1;
    }
    if file.is_empty() || out.is_empty() {
        return Err(format!("usage: doug new TEMPLATE.char [--set SLOT=VALUE ...] -o NEW.char, or doug new {} -o NEW.char", crate::spec::starters("|")));
    }
    // A starter built into the program, renamed after the new file.
    if let Some((name, text)) = crate::spec::STARTERS.iter().find(|s| s.0 == file) {
        if !sets.is_empty() {
            return Err(format!("new: {} has no slots to --set; edit the file", name));
        }
        if std::path::Path::new(&out).exists() {
            return Err(format!("new: {} is there already", out));
        }
        let to = stem(&out);
        let text = text.replace("\r\n", "\n").replacen(&format!("\nsprite {} ", name), &format!("\nsprite {} ", to), 1);
        return std::fs::write(&out, text).map_err(|e| format!("{}: {}", out, e));
    }
    let (text, load) = file_and_loader(&file)?;
    if !crate::sprite::template::uses_templates(&text) {
        return Err(format!("{}: not a template (no extends, slot, parts or place line)", file));
    }
    let plain = crate::sprite::template::expand(&text, &load, &sets).map_err(|e| format!("{}: {}", file, e))?;
    // The file must parse as it is written.
    let check_load = |name: &str| load(name);
    crate::sprite::format::parse(&plain, &check_load).map_err(|e| format!("{}: the expanded file does not parse: {}", file, e))?;
    // Paths in it are relative to the template; make them relative to the new file.
    // A bare file name's parent is "": the current directory.
    let dir_of = |f: &str| {
        let p = std::path::Path::new(f).parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(std::path::Path::new("."));
        std::path::absolute(p).map_err(|e| format!("{}: {}", f, e))
    };
    let (from, to) = (dir_of(&file)?, dir_of(&out)?);
    let mut text_out = format!("# Made with `doug new {}{}`. A plain file: edit it freely.\n", file.replace('\\', "/"), sets.iter().map(|(k, v)| format!(" --set {}={}", k, v)).collect::<String>());
    for line in plain.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        match w.first().copied() {
            Some(k @ ("style" | "include")) if w.len() >= 2 && from != to => {
                text_out.push_str(&format!("{} {}\n", k, relative(&from.join(w[1]), &to)));
            }
            _ => {
                text_out.push_str(line);
                text_out.push('\n');
            }
        }
    }
    std::fs::write(&out, text_out).map_err(|e| format!("{}: {}", out, e))
}

/// `path` relative to the directory `dir`, with `/` separators.
fn stem(file: &str) -> String {
    let s = std::path::Path::new(file).file_stem().and_then(|s| s.to_str()).unwrap_or("sprite");
    s.chars().map(|c| if c.is_whitespace() { '-' } else { c }).collect()
}

fn relative(path: &std::path::Path, dir: &std::path::Path) -> String {
    let p: Vec<_> = path.components().collect();
    let d: Vec<_> = dir.components().collect();
    let common = p.iter().zip(d.iter()).take_while(|(a, b)| a == b).count();
    // On another drive (no root in common) only the full path reaches it.
    if common == 0 {
        return path.to_string_lossy().replace('\\', "/");
    }
    let mut parts: Vec<String> = vec!["..".to_string(); d.len() - common];
    parts.extend(p[common..].iter().map(|c| c.as_os_str().to_string_lossy().to_string()));
    parts.join("/")
}


/// `doug export FILE.char --format app|aseprite -o OUT.json [--clips A,B,...] [--fit-top ROW]
/// [--set SLOT=VALUE ...]`: renders the clips (all, in file order, or the ones listed, in that
/// order) and writes them in another program's format (`src/adapt`). `app`: the app sheet JSON;
/// `aseprite`: OUT.json and its picture OUT.png.
fn cmd_export(args: &[String]) -> Result<(), String> {
    let (mut file, mut out, mut format) = (String::new(), String::new(), String::new());
    let mut only: Option<Vec<String>> = None;
    let mut fit_top: Option<i32> = None;
    let mut sets: Vec<(String, String)> = Vec::new();
    let mut normals = false;
    let mut split = false;
    let mut up2 = false;
    let mut stops = false;
    let mut trim = false;
    let mut godot = false;
    let mut weapon = false;
    let mut points: Vec<String> = Vec::new();
    let mut areas: Vec<String> = Vec::new();
    let mut colours: Option<usize> = None;
    let mut packed = false;
    let mut skins: Vec<String> = Vec::new();
    let mut mask: Vec<String> = Vec::new();
    let mut hull = 0;
    let mut ticks = None;
    let mut scene = false;
    let mut hurt: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let val = |i: usize| args.get(i + 1).cloned().ok_or_else(|| format!("{} needs a value", a));
        match a {
            "-o" | "--out" => { out = val(i)?; i += 1; }
            "--split-fx" => split = true,
            "--packed" => packed = true,
            "--ticks" => { ticks = Some(val(i)?.parse().ok().filter(|n: &f64| (10.0..=500.0).contains(n)).ok_or("--ticks is the game's ticks a second, 10 to 500 (60)")?); i += 1; }
            "--hull" => { hull = val(i)?.parse().ok().filter(|n: &usize| (3..=32).contains(n)).ok_or("--hull is the most corners of a hit area's polygon, 3 to 32")?; i += 1; }
            "--mask" => { mask = val(i)?.split(',').filter(|p| !p.is_empty()).map(|p| p.to_string()).collect(); i += 1; }
            "--skins" => { skins = val(i)?.split(',').filter(|p| !p.is_empty()).map(|p| p.to_string()).collect(); i += 1; }
            "--trim" => trim = true,
            "--godot" => godot = true,
            "--scene" => scene = true,
            "--hurt" => { hurt = val(i)?.split(',').filter(|p| !p.is_empty()).map(|p| p.to_string()).collect(); i += 1; }
            "--weapon" => weapon = true,
            "--points" => { points = val(i)?.split(',').filter(|p| !p.is_empty()).map(|p| p.to_string()).collect(); i += 1; }
            "--areas" => { areas = val(i)?.split(',').filter(|p| !p.is_empty()).map(|p| p.to_string()).collect(); i += 1; }
            "--colours" => { colours = Some(val(i)?.parse().ok().filter(|n: &usize| (2..=256).contains(n)).ok_or("--colours is a number of colours, 2 to 256")?); i += 1; }
            "--upscale" => {
                if val(i)? != "2" {
                    return Err("--upscale takes 2 (MMPX)".to_string());
                }
                up2 = true;
                i += 1;
            }
            "--hitstop" => {
                stops = match val(i)?.as_str() {
                    "data" => true,
                    "frames" => false,
                    _ => return Err("--hitstop takes data (a time on the hitting frame) or frames (the hold drawn, the default)".to_string()),
                };
                i += 1;
            }
            "--format" => { format = val(i)?; i += 1; }
            "--clips" => { only = Some(val(i)?.split(',').filter(|c| !c.is_empty()).map(|c| c.to_string()).collect()); i += 1; }
            "--normals" => normals = true,
            "--fit-top" => { fit_top = Some(val(i)?.parse().map_err(|_| "--fit-top needs a whole number (a drawing row)")?); i += 1; }
            "--set" => { sets.push(slot_value(&val(i)?)?); i += 1; }
            _ if file.is_empty() && !a.starts_with('-') => file = a.to_string(),
            _ => return Err(format!("export: unknown argument '{}'", a)),
        }
        i += 1;
    }
    // A scene is an Aseprite sheet, its Godot resource and hit-stops as data (the game freezes on
    // contact), each hit and hurt area one polygon.
    if scene {
        if format == "app" {
            return Err("--scene is a Godot scene on an Aseprite sheet: leave --format app out".to_string());
        }
        format = "aseprite".to_string();
        godot = true;
        stops = true;
    } else if !hurt.is_empty() {
        return Err("--hurt names the joints a blow can land on, for a scene's Hurtbox: it goes with --scene".to_string());
    }
    if file.is_empty() || out.is_empty() || !["app", "aseprite"].contains(&format.as_str()) {
        return Err("usage: doug export FILE.char --format app|aseprite -o OUT.json [--clips A,B,...] [--fit-top ROW] [--set SLOT=VALUE ...] [--palette NAME|all] [--normals] [--split-fx] [--upscale 2] [--hitstop data|frames] [--trim] [--points NAME,...] [--areas JOINT,...] [--colours N] [--packed [--skins PALETTE,...]] [--mask JOINT,... [--weapon]] [--hull N] [--ticks 60] [--godot] [--scene [--hurt JOINT,...]]".to_string());
    }
    if weapon && mask.is_empty() {
        return Err("--weapon cuts what the --mask joints carry out as a sheet of its own: it goes with --mask".to_string());
    }
    if godot && format != "aseprite" {
        return Err("--godot goes with --format aseprite".to_string());
    }
    // A Godot SpriteFrames is made on the trimmed sheet: each picture once, on its own piece.
    trim |= godot;
    if hull > 0 && areas.is_empty() && !scene {
        return Err("--hull makes each hit area one polygon: it goes with --areas".to_string());
    }
    if !mask.is_empty() && format != "aseprite" {
        return Err("--mask goes with --format aseprite".to_string());
    }
    if !skins.is_empty() && !packed {
        return Err("--skins adds rows to the packed sheet's palette: it goes with --packed".to_string());
    }
    if packed && format != "aseprite" {
        return Err("--packed goes with --format aseprite".to_string());
    }
    if stops && format != "aseprite" {
        return Err("--hitstop data goes with --format aseprite".to_string());
    }
    if trim && format != "aseprite" {
        return Err("--trim goes with --format aseprite".to_string());
    }
    if !points.is_empty() && format != "aseprite" {
        return Err("--points goes with --format aseprite".to_string());
    }
    if !areas.is_empty() && format != "aseprite" {
        return Err("--areas goes with --format aseprite".to_string());
    }
    let opts = Export { format, only, fit_top, normals, split, up2, stops, trim, points, areas, colours, packed, skins, mask, hull, godot, weapon, ticks, scene, hurt };
    export_all(&file, &out, &Pick::asked(&sets), &opts).map(|_| ())
}

#[derive(Clone, Default)]
struct Export {
    format: String,
    only: Option<Vec<String>>,
    fit_top: Option<i32>,
    normals: bool,
    split: bool,
    up2: bool,
    /// `--hitstop data`: holds left out, their time on the hitting frame.
    stops: bool,
    /// `--trim`: each frame cut to its pixels, a repeated picture kept once, packed.
    trim: bool,
    /// `--points`: the model's named points (or joints) each frame carries in the JSON.
    points: Vec<String>,
    /// `--areas`: the joints whose hit areas (what they carry, as capsules) each frame carries.
    areas: Vec<String>,
    /// `--colours N`: the sheet cut to N colours, the nearest made one.
    colours: Option<usize>,
    /// `--godot`: beside each JSON, a Godot `SpriteFrames` `.tres` on its PNG.
    godot: bool,
    /// `--weapon`: what the `--mask` joints carry, as seen, a trimmed sheet of its own.
    weapon: bool,
    /// `--packed`: also the packed sheet (index, normal, shine) and its palette.
    packed: bool,
    /// `--skins`: palettes of the file, each one more row of the packed sheet's palette.
    skins: Vec<String>,
    /// `--mask`: joints whose carried solids, as seen, make a white mask sheet.
    mask: Vec<String>,
    /// `--hull N`: each hit area also as one convex polygon of at most N corners.
    hull: usize,
    /// `--ticks HZ`: every frame's time on whole ticks of a game running at HZ a second.
    ticks: Option<f64>,
    /// `--scene`: beside the `.tres`, a ready Godot scene BASE.doug.tscn (the `.tres` files leave
    /// out what it holds).
    scene: bool,
    /// `--hurt`: the joints whose polygons a blow lands on (the scene's Hurtbox); `areas` hit.
    hurt: Vec<String>,
}

/// A scene's options, what the command line leaves out taken from the file's `game` line (a flag
/// written wins), and a polygon of 8 corners for its areas unless told otherwise.
fn with_game(o: &Export, s: &crate::sprite::Sprite) -> Export {
    let mut o = o.clone();
    if !o.scene {
        return o;
    }
    if let Some(g) = &s.game {
        let fill = |v: &mut Vec<String>, from: &[String]| {
            if v.is_empty() {
                *v = from.to_vec();
            }
        };
        fill(&mut o.areas, &g.hit);
        fill(&mut o.hurt, &g.hurt);
        fill(&mut o.points, &g.points);
        if o.hull == 0 {
            o.hull = g.hull.unwrap_or(0);
        }
        o.ticks = o.ticks.or(g.ticks);
    }
    if o.hull == 0 && !(o.areas.is_empty() && o.hurt.is_empty()) {
        o.hull = 8;
    }
    o
}

/// One export, or with palette or variant `all` one each, OUT.NAME.json beside OUT.json. Returns
/// the files written.
fn export_all(file: &str, out: &str, pick: &Pick, o: &Export) -> Result<Vec<String>, String> {
    let (text, load) = file_and_loader(file)?;
    let mut picks: Vec<(Option<String>, Pick)> = Vec::new();
    if pick.variant.as_deref() == Some("all") {
        picks.extend(variant_names(file)?.into_iter().map(|n| (Some(n.clone()), Pick { variant: Some(n), ..pick.clone() })));
    } else if pick.palette.as_deref() == Some("all") {
        let plain = parse_pick(&text, &load, &Pick { palette: None, ..pick.clone() }).map_err(|e| format!("{}: {}", file, e))?;
        if plain.palettes.is_empty() {
            return Err(format!("{}: --palette all: this file has no palette lines", file));
        }
        picks.extend(plain.palettes.iter().map(|(n, _)| (Some(n.clone()), Pick { palette: Some(n.clone()), ..pick.clone() })));
    } else {
        picks.push((None, pick.clone()));
    }
    // Several colourways of one model: it is drawn once for them all.
    let all = pick.palette.as_deref() == Some("all") || !o.skins.is_empty();
    // (Inside `doug build`, which already shares, its setting stays.)
    let was = if all { crate::sprite::format::share_drawings(1) } else { 0 };
    if was > 0 {
        crate::sprite::format::share_drawings(was);
    }
    let mut wrote = Vec::new();
    let r = (|| {
        for (name, p) in picks {
            let s = parse_pick_only(&text, &load, &p, o.only.as_deref()).map_err(|e| format!("{}: {}", file, e))?;
            let o = &with_game(o, &s);
            let to = match name {
                Some(n) => format!("{}.{}.json", out.strip_suffix(".json").unwrap_or(out), n),
                None => out.to_string(),
            };
            // Each skin's frames, as this sheet's are drawn, for its row of the palette.
            let mut skins = Vec::new();
            for k in &o.skins {
                let mut has = parse_pick_only(&text, &load, &Pick { palette: None, ..p.clone() }, Some(&[])).map_err(|e| format!("{}: {}", file, e))?.palettes.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>();
                if !has.contains(k) {
                    has.sort();
                    return Err(format!("{}: --skins: no palette '{}' (has: {})", file, k, has.join(", ")));
                }
                let t = parse_pick_only(&text, &load, &Pick { palette: Some(k.clone()), ..p.clone() }, o.only.as_deref()).map_err(|e| format!("{}: {}", file, e))?;
                let mut frames = std::collections::HashMap::new();
                for n in s.clip_names(o.only.as_deref()) {
                    let f = if o.split { crate::sprite::anim::render_clip_bare(&t, &n)? } else { crate::sprite::anim::render_clip(&t, &n)? };
                    frames.insert(n, f.into_iter().map(|f| f.1).collect());
                }
                skins.push((k.clone(), frames));
            }
            export_one(&s, file, &to, &o.format, o.only.clone(), o.fit_top, o.normals, o.split, o.up2, o.stops, o.trim, &o.points, &o.areas, &o.hurt, o.colours, o.packed, &skins, &o.mask, o.hull, o.weapon, o.ticks)?;
            if o.godot {
                // The JSON is BASE.json whether or not `-o` named it so.
                let base = to.strip_suffix(".json").unwrap_or(&to);
                let at = format!("{}.json", base);
                let sheet = std::fs::read_to_string(&at).map_err(|e| format!("{}: {}", at, e))?;
                let sheet = crate::adapt::json::parse(&sheet)?;
                let name = std::path::Path::new(base).file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned());
                // The sheet, and each sheet laid out as it, on its own image.
                let side = [("", true), ("_fx", o.split), ("_mask", !o.mask.is_empty()), ("_n", o.normals), ("_p", o.packed)];
                for (end, _) in side.iter().filter(|s| s.1) {
                    let tres = crate::adapt::godot::sprite_frames(&sheet, Some(&format!("{}{}.png", name, end)), o.scene)?;
                    let path = format!("{}{}.tres", base, end);
                    crate::io::write_atomic(std::path::Path::new(&path), tres.as_bytes()).map_err(|e| format!("{}: {}", path, e))?;
                }
                // The ready scene, on the colour sheet's resource beside it.
                if o.scene {
                    let opts = crate::adapt::godot::SceneOpts { hit: o.areas.clone(), hurt: o.hurt.iter().filter(|h| !h.starts_with('-')).cloned().collect(), points: o.points.clone() };
                    let tscn = crate::adapt::godot::scene(&sheet, &format!("{}.tres", name), &opts)?;
                    let path = format!("{}.doug.tscn", base);
                    crate::io::write_atomic(std::path::Path::new(&path), tscn.as_bytes()).map_err(|e| format!("{}: {}", path, e))?;
                }
                // The weapon's sheet is laid out by itself, from its own JSON.
                if o.weapon {
                    let at = format!("{}_weapon.json", base);
                    let sheet = crate::adapt::json::parse(&std::fs::read_to_string(&at).map_err(|e| format!("{}: {}", at, e))?)?;
                    for (end, _) in [("", true), ("_p", o.packed)].iter().filter(|s| s.1) {
                        let tres = crate::adapt::godot::sprite_frames(&sheet, Some(&format!("{}_weapon{}.png", name, end)), o.scene)?;
                        let path = format!("{}_weapon{}.tres", base, end);
                        crate::io::write_atomic(std::path::Path::new(&path), tres.as_bytes()).map_err(|e| format!("{}: {}", path, e))?;
                    }
                }
            }
            wrote.push(to);
        }
        Ok::<(), String>(())
    })();
    if all && was == 0 {
        crate::sprite::format::share_drawings(0);
    }
    r.map(|_| wrote)
}

/// The runtime script of Doug's Godot scenes, built into the program.
const GODOT_CHARACTER: &str = include_str!("../godot/addons/doug/doug_character.gd");

/// `doug godot-init DIR`: writes DIR/addons/doug/doug_character.gd, the script every scene of
/// `doug export --scene` runs on (DIR is the Godot project's folder).
fn cmd_godot_init(args: &[String]) -> Result<(), String> {
    let [dir] = args else { return Err("usage: doug godot-init DIR   (the Godot project's folder: writes DIR/addons/doug/doug_character.gd)".to_string()) };
    let to = std::path::Path::new(dir).join("addons").join("doug");
    std::fs::create_dir_all(&to).map_err(|e| format!("{}: {}", to.display(), e))?;
    let path = to.join("doug_character.gd");
    std::fs::write(&path, GODOT_CHARACTER).map_err(|e| format!("{}: {}", path.display(), e))?;
    println!("wrote {}", path.display());
    Ok(())
}

/// Exports one character's clips as an app sheet or an Aseprite sheet.
fn export_one(s: &crate::sprite::Sprite, file: &str, out: &str, format: &str, only: Option<Vec<String>>, fit_top: Option<i32>, normals: bool, split: bool, up2: bool, stops: bool, trim: bool, points: &[String], areas: &[String], hurt: &[String], colours: Option<usize>, packed: bool, skins: &[(String, std::collections::HashMap<String, Vec<crate::sprite::Frame>>)], mask: &[String], hull: usize, weapon: bool, ticks: Option<f64>) -> Result<(), String> {
    // The hurt joints (`-NAME`: left out of the body), each without what the hit joints and the
    // other hurt joints carry, so a body's polygons never hold the weapon nor each other.
    let (cut, body): (Vec<String>, Vec<String>) = hurt.iter().cloned().partition(|h| h.starts_with('-'));
    let cut: Vec<String> = cut.iter().map(|h| h[1..].to_string()).collect();
    let areas_asked: &[String] = areas;
    if !hurt.is_empty() {
        let Some(m) = s.model.as_ref() else { return Err(format!("{}: --hurt names a model's joints: this file has no model", file)) };
        if let Some(a) = body.iter().chain(&cut).chain(areas).find(|a| !m.joints.iter().any(|j| &j.name == *a)) {
            let have: Vec<&str> = m.joints.iter().map(|j| j.name.as_str()).collect();
            return Err(format!("{}: --hurt/--areas: no joint '{}' (has: {})", file, a, have.join(", ")));
        }
    }
    if !mask.is_empty() {
        let Some(m) = s.model.as_ref() else { return Err(format!("{}: --mask names a model's joints: this file has no model", file)) };
        if let Some(a) = mask.iter().find(|a| !m.joints.iter().any(|j| &j.name == *a)) {
            let have: Vec<&str> = m.joints.iter().map(|j| j.name.as_str()).collect();
            return Err(format!("{}: --mask: no joint '{}' (has: {})", file, a, have.join(", ")));
        }
    }
    let skin_names: Vec<&String> = skins.iter().map(|s| &s.0).collect();
    let skins: Vec<&std::collections::HashMap<String, Vec<crate::sprite::Frame>>> = skins.iter().map(|s| &s.1).collect();
    if !areas.is_empty() {
        let Some(m) = s.model.as_ref() else { return Err(format!("{}: --areas names a model's joints: this file has no model", file)) };
        if let Some(a) = areas.iter().find(|a| !m.joints.iter().any(|j| &j.name == *a)) {
            let have: Vec<&str> = m.joints.iter().map(|j| j.name.as_str()).collect();
            return Err(format!("{}: --areas: no joint '{}' (has: {})", file, a, have.join(", ")));
        }
    }
    if !points.is_empty() {
        let Some(m) = s.model.as_ref() else { return Err(format!("{}: --points names a model's points: this file has no model", file)) };
        if let Some(p) = points.iter().find(|p| !m.points.iter().any(|q| &q.0 == *p) && !m.joints.iter().any(|j| &j.name == *p)) {
            let mut have: Vec<&str> = m.points.iter().map(|q| q.0.as_str()).collect();
            have.extend(m.joints.iter().map(|j| j.name.as_str()));
            return Err(format!("{}: --points: no point or joint '{}' (has: {})", file, p, have.join(", ")));
        }
    }
    let names: Vec<String> = s.clip_names(only.as_deref());
    if names.is_empty() {
        return Err(format!("{}: no clips to export", file));
    }
    if split && format != "aseprite" {
        return Err("--split-fx goes with --format aseprite".to_string());
    }
    let mut clips = Vec::new();
    // With --split-fx: the body without smears, effects and afterimages, and beside it the
    // effects alone (the pixels the full frame has over the body), frame for frame.
    let mut fx = Vec::new();
    // What the rays meet in each frame (solid and normal) for the normals and masks: traced once
    // a pose across every clip (a hold, a guard many clips share), all of them on the cores at once.
    let mut traced_by: std::collections::HashMap<&String, Vec<Option<usize>>> = std::collections::HashMap::new();
    let mut todo = Vec::new();
    if let (true, Some(_)) = (normals || packed || !mask.is_empty(), s.model.as_ref()) {
        let mut first: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        for n in &names {
            let Some(c) = s.clips.iter().find(|c| &c.name == n) else { continue };
            let ids = c
                .frames
                .iter()
                .map(|f| {
                    let (pose, yaw) = f.posed.as_ref()?;
                    Some(*first.entry(format!("{:?} {}", pose, yaw)).or_insert_with(|| {
                        todo.push((pose, *yaw));
                        todo.len() - 1
                    }))
                })
                .collect();
            traced_by.insert(n, ids);
        }
    }
    let t = std::time::Instant::now();
    let traces: Vec<Vec<Option<(usize, [f64; 3])>>> = match s.model.as_ref() {
        Some(m) => crate::par::each(&todo, |(pose, yaw)| m.hits(s.w, s.h, pose, *yaw)),
        None => Vec::new(),
    };
    if !todo.is_empty() {
        crate::par::lap(&format!("{} poses traced", todo.len()), t);
    }
    // The clips are drawn side by side on the cores, and kept in their order.
    type Pairs = std::collections::HashMap<([u8; 3], [u8; 3]), usize>;
    let one = |n: &String| -> Result<(crate::adapt::appsheet::Rendered, Option<crate::adapt::appsheet::Rendered>, Vec<Pairs>, Option<crate::adapt::appsheet::Rendered>), String> {
        let mut frames = crate::sprite::anim::render_clip(&s, n)?;
        let c = s.clips.iter().find(|c| &c.name == n).ok_or_else(|| format!("no clip '{}'", n))?;
        let mut effects = None;
        if split {
            let bare = crate::sprite::anim::render_clip_bare(&s, n)?;
            if bare.len() != frames.len() {
                return Err(format!("{}: clip {}: --split-fx: the body has {} frames, the full clip {}", file, n, bare.len(), frames.len()));
            }
            let only: Vec<(f64, crate::sprite::Frame)> = frames
                .iter()
                .zip(&bare)
                .map(|((ms, f), (_, b))| {
                    let px = f.px.iter().zip(&b.px).map(|(a, b)| if a != b { *a } else { None }).collect();
                    (*ms, crate::sprite::Frame { w: f.w, h: f.h, px })
                })
                .collect();
            effects = Some(crate::adapt::appsheet::Rendered { name: n.clone(), looped: c.looped, origin: c.origin, frames: only, events: Vec::new(), hitstop: Vec::new(), points: Vec::new(), areas: Vec::new(), hurt: Vec::new(), deep: Vec::new() });
            frames = bare;
        }
        // Named points on the canvas: the drawing's spot moved as the frame is (its shift, the
        // clip's corner).
        let at = |f: &crate::sprite::anim::ClipFrame| -> Vec<(String, f64, f64)> {
            let (Some(m), Some((pose, yaw))) = (s.model.as_ref(), f.posed.as_ref()) else { return Vec::new() };
            points.iter().filter_map(|p| m.point(p, pose, *yaw).map(|(x, y)| (p.clone(), x + (c.origin.0 + f.shift.0) as f64, y + (c.origin.1 + f.shift.1) as f64))).collect()
        };
        let points = if points.is_empty() { Vec::new() } else { c.frames.iter().map(at).collect() };
        // Hit areas the same way: each capsule's ends moved, its radius kept.
        let area = |f: &crate::sprite::anim::ClipFrame| -> Vec<(String, Vec<[f64; 5]>)> {
            let (Some(m), Some((pose, yaw))) = (s.model.as_ref(), f.posed.as_ref()) else { return Vec::new() };
            let (dx, dy) = ((c.origin.0 + f.shift.0) as f64, (c.origin.1 + f.shift.1) as f64);
            areas.iter().filter_map(|a| m.area(a, pose, *yaw).map(|caps| (a.clone(), caps.into_iter().map(|[x0, y0, x1, y1, r]| [x0 + dx, y0 + dy, x1 + dx, y1 + dy, r]).collect()))).collect()
        };
        let areas = if areas.is_empty() { Vec::new() } else { c.frames.iter().map(area).collect() };
        let hurt_of = |f: &crate::sprite::anim::ClipFrame| -> Vec<(String, Vec<[f64; 5]>)> {
            let (Some(m), Some((pose, yaw))) = (s.model.as_ref(), f.posed.as_ref()) else { return Vec::new() };
            let (dx, dy) = ((c.origin.0 + f.shift.0) as f64, (c.origin.1 + f.shift.1) as f64);
            body.iter()
                .filter_map(|j| {
                    let skip: Vec<String> = areas_asked.iter().chain(&body).chain(&cut).filter(|o| *o != j).cloned().collect();
                    m.area_except(j, &skip, pose, *yaw).map(|caps| (j.clone(), caps.into_iter().map(|[x0, y0, x1, y1, r]| [x0 + dx, y0 + dy, x1 + dx, y1 + dy, r]).collect()))
                })
                .collect()
        };
        let hurt = if body.is_empty() { Vec::new() } else { c.frames.iter().map(hurt_of).collect() };
        // What the rays meet in each frame (solid and normal), traced once a pose: a hold or a
        // repeated pose is one trace, and the normals and the masks share it.
        let traced = traced_by.get(n).map_or(&[][..], |t| t.as_slice());
        let trace_of = |k: usize| traced.get(k).copied().flatten().map(|i| &traces[i]);
        // With --normals, a model's frames get their normals from its solids, placed as the frame is.
        let deep: Vec<crate::sprite::Frame> = match (normals || packed, s.model.as_ref()) {
            (true, Some(_)) if c.frames.iter().all(|f| f.posed.is_some()) && c.frames.len() == frames.len() => {
                let jobs: Vec<_> = c.frames.iter().zip(&frames).enumerate().collect();
                crate::par::each(&jobs, |&(k, (f, (_, pic)))| {
                    let grid: Vec<Option<[f64; 3]>> = trace_of(k).expect("traced").iter().map(|c| c.map(|c| c.1)).collect();
                    let (dx, dy) = (c.origin.0 + f.shift.0, c.origin.1 + f.shift.1);
                    let enc = |v: f64| ((v * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8;
                    let mut px = vec![None; pic.w * pic.h];
                    for (k, n) in grid.iter().enumerate() {
                        let Some(n) = n else { continue };
                        let (x, y) = ((k % s.w) as i32 + dx, (k / s.w) as i32 + dy);
                        if x >= 0 && y >= 0 && (x as usize) < pic.w && (y as usize) < pic.h {
                            px[y as usize * pic.w + x as usize] = Some([enc(n[0]), enc(-n[1]), enc(n[2])]);
                        }
                    }
                    crate::sprite::Frame { w: pic.w, h: pic.h, px }
                })
            }
            _ => Vec::new(),
        };
        // Each skin's colour on each of this clip's pixels, counted by the colour drawn here.
        let mut pairs = vec![Pairs::new(); skins.len()];
        for (k, sk) in skins.iter().enumerate() {
            let theirs = sk.get(n).filter(|t| t.len() == frames.len()).ok_or_else(|| format!("{}: --skins: clip {} is not drawn alike in skin {}", file, n, k + 1))?;
            for ((_, f), g) in frames.iter().zip(theirs) {
                for (a, b) in f.px.iter().zip(&g.px) {
                    if let (Some(a), Some(b)) = (a, b) {
                        *pairs[k].entry((*a, *b)).or_default() += 1;
                    }
                }
            }
        }
        // With --mask, white where the frame shows what the joints carry, placed as the frame is.
        let mut masked = None;
        if let (false, Some(m)) = (mask.is_empty(), s.model.as_ref()) {
            let carried = m.carried(mask).unwrap_or_default();
            let jobs: Vec<_> = c.frames.iter().zip(&frames).enumerate().collect();
            let out: Vec<(f64, crate::sprite::Frame)> = crate::par::each(&jobs, |&(k, (f, (ms, pic)))| {
                let mut px = vec![None; pic.w * pic.h];
                if let (Some((_, _)), Some(seen)) = (f.posed.as_ref(), trace_of(k)) {
                    let grid: Vec<bool> = seen.iter().map(|c| c.is_some_and(|c| carried.get(c.0) == Some(&true))).collect();
                    // For --weapon, where any solid is: a drawn pixel none is under (the outline the
                    // style draws round the weapon) goes with the weapon when it touches it.
                    let any: Vec<bool> = if weapon { seen.iter().map(|c| c.is_some()).collect() } else { Vec::new() };
                    let mut bare = vec![false; pic.w * pic.h];
                    let (dx, dy) = (c.origin.0 + f.shift.0, c.origin.1 + f.shift.1);
                    for (k, on) in grid.iter().enumerate() {
                        let (x, y) = ((k % s.w) as i32 + dx, (k / s.w) as i32 + dy);
                        if x >= 0 && y >= 0 && (x as usize) < pic.w && (y as usize) < pic.h {
                            let at = y as usize * pic.w + x as usize;
                            if *on && pic.px[at].is_some() {
                                px[at] = Some([255; 3]);
                            }
                            bare[at] = weapon && !any[k] && pic.px[at].is_some();
                        }
                    }
                    if weapon {
                        // Drawn pixels outside the canvas grid have no solid either.
                        for (at, p) in pic.px.iter().enumerate() {
                            let (x, y) = ((at % pic.w) as i32 - dx, (at / pic.w) as i32 - dy);
                            if p.is_some() && (x < 0 || y < 0 || x as usize >= s.w || y as usize >= s.h) {
                                bare[at] = true;
                            }
                        }
                        let on: Vec<bool> = px.iter().map(|p| p.is_some()).collect();
                        for at in 0..px.len() {
                            if bare[at] && !on[at] {
                                let (x, y) = ((at % pic.w) as i32, (at / pic.w) as i32);
                                let near = (-1..=1).flat_map(|j| (-1..=1).map(move |i| (x + i, y + j))).any(|(x, y)| x >= 0 && y >= 0 && (x as usize) < pic.w && (y as usize) < pic.h && on[y as usize * pic.w + x as usize]);
                                if near {
                                    px[at] = Some([255; 3]);
                                }
                            }
                        }
                    }
                }
                (*ms, crate::sprite::Frame { w: pic.w, h: pic.h, px })
            });
            masked = Some(crate::adapt::appsheet::Rendered { name: n.clone(), looped: c.looped, origin: c.origin, frames: out, events: Vec::new(), hitstop: Vec::new(), points: Vec::new(), areas: Vec::new(), hurt: Vec::new(), deep: Vec::new() });
        }
        let mut clip = crate::adapt::appsheet::Rendered { name: n.clone(), looped: c.looped, origin: c.origin, frames, events: c.frames.iter().map(|f| f.events.clone()).collect(), hitstop: Vec::new(), points, areas, hurt, deep };
        if stops {
            let held: Vec<bool> = c.frames.iter().map(|f| f.held).collect();
            clip.holds_as_data(&held);
            for e in effects.iter_mut().chain(masked.iter_mut()) {
                e.holds_as_data(&held);
                e.hitstop.clear();
            }
        }
        if let Some(hz) = ticks {
            for r in std::iter::once(&mut clip).chain(effects.iter_mut()).chain(masked.iter_mut()) {
                r.on_ticks(hz);
            }
        }
        Ok((clip, effects, pairs, masked))
    };
    let t = std::time::Instant::now();
    let mut pairs = vec![Pairs::new(); skins.len()];
    let mut masks = Vec::new();
    for r in crate::par::each(&names, one) {
        let (clip, effects, p, m) = r?;
        clips.push(clip);
        fx.extend(effects);
        masks.extend(m);
        for (all, p) in pairs.iter_mut().zip(p) {
            for (k, v) in p {
                *all.entry(k).or_default() += v;
            }
        }
    }
    crate::par::lap("clips rendered", t);
    // `--colours N`: one palette for the whole sheet (every clip, the effects too), the nearest
    // colours made one until N are left.
    if let Some(most) = colours {
        let mut count: std::collections::HashMap<[u8; 3], usize> = std::collections::HashMap::new();
        for c in clips.iter().chain(fx.iter()) {
            for p in c.frames.iter().flat_map(|(_, f)| f.px.iter().flatten()) {
                *count.entry(*p).or_default() += 1;
            }
        }
        let counts: Vec<([u8; 3], usize)> = count.into_iter().collect();
        let to = crate::sprite::lint::reduce(&counts, most);
        // A skin's pairs follow the colours made one.
        for p in pairs.iter_mut() {
            *p = std::mem::take(p).into_iter().fold(Pairs::new(), |mut m, ((a, b), v)| {
                *m.entry((*to.get(&a).unwrap_or(&a), b)).or_default() += v;
                m
            });
        }
        for c in clips.iter_mut().chain(fx.iter_mut()) {
            for (_, f) in c.frames.iter_mut() {
                for p in f.px.iter_mut().flatten() {
                    if let Some(q) = to.get(p) {
                        *p = *q;
                    }
                }
            }
        }
    }
    let write = |path: &str, bytes: Vec<u8>| crate::io::write_atomic(std::path::Path::new(path), &bytes).map_err(|e| format!("{}: {}", path, e));
    if format == "app" && up2 {
        return Err("--upscale goes with --format aseprite".to_string());
    }
    if format == "app" && normals {
        return Err("--normals goes with --format aseprite".to_string());
    }
    // The packed sheet's palette: the colours drawn, at most 31.
    let pal = if packed {
        Some(crate::adapt::packed::palette(clips.iter().flat_map(|c| c.frames.iter().map(|f| &f.1))).map_err(|n| {
            format!("{}: --packed holds {} colours and the sheet has {}: add --colours {} (or fewer)", file, crate::adapt::packed::MOST, n, crate::adapt::packed::MOST)
        })?)
    } else {
        None
    };
    if format == "app" {
        let text = crate::adapt::appsheet::export(&s, &mut clips, fit_top).map_err(|e| format!("{}: {}", file, e))?;
        return write(out, text.into_bytes());
    }
    if fit_top.is_some() {
        for c in clips.iter_mut().chain(masks.iter_mut()) {
            for (_, f) in c.frames.iter_mut() {
                crate::adapt::appsheet::fit_loose(f, c.origin.1 + fit_top.unwrap_or(0));
            }
        }
    }
    // MMPX 2x: every frame doubled, each canvas's origin with it (the sheet's cell is the
    // drawing's size doubled).
    let (sw, sh) = if up2 { (s.w * 2, s.h * 2) } else { (s.w, s.h) };
    if up2 {
        for c in clips.iter_mut().chain(fx.iter_mut()).chain(masks.iter_mut()) {
            c.origin = (c.origin.0 * 2, c.origin.1 * 2);
            for ps in c.points.iter_mut() {
                for p in ps.iter_mut() {
                    (p.1, p.2) = (p.1 * 2.0, p.2 * 2.0);
                }
            }
            for a in c.areas.iter_mut().chain(c.hurt.iter_mut()).flatten() {
                for cap in a.1.iter_mut() {
                    cap.iter_mut().for_each(|v| *v *= 2.0);
                }
            }
            for (_, f) in c.frames.iter_mut() {
                *f = crate::sprite::upscale::mmpx(f);
            }
            for f in c.deep.iter_mut() {
                *f = crate::sprite::upscale::mmpx(f);
            }
        }
    }
    let base = out.strip_suffix(".json").unwrap_or(out).to_string();
    let png = format!("{}.png", base);
    let image = png.rsplit(['/', '\\']).next().unwrap_or(&png).to_string();
    let t = std::time::Instant::now();
    if split && fit_top.is_some() {
        for c in fx.iter_mut() {
            for (_, f) in c.frames.iter_mut() {
                crate::adapt::appsheet::fit_loose(f, c.origin.1 + fit_top.unwrap_or(0));
            }
        }
    }
    // Trimmed, the sheets that lie over this one (effects, normals) are laid as it is, from the
    // body and its effects together, so no effect pixel falls outside its frame's piece.
    let like: Option<Vec<crate::adapt::appsheet::Rendered>> = (trim && (split || normals || packed || !masks.is_empty())).then(|| {
        let mut all = clips.clone();
        if split {
            for (c, e) in all.iter_mut().zip(&fx) {
                for ((_, f), (_, g)) in c.frames.iter_mut().zip(&e.frames) {
                    for (p, q) in f.px.iter_mut().zip(&g.px) {
                        if q.is_some() {
                            *p = *q;
                        }
                    }
                }
            }
        }
        all
    });
    // One packing for the sheet and every sheet laid out as it (effects, mask, normals, packed).
    let mut plan = crate::adapt::aseprite::plan(sw, sh, &clips, like.as_deref().unwrap_or(&clips), trim);
    plan.exact = ticks.is_some();
    // A model stands on its `foot=`: the sheet says where, doubled with the drawing.
    plan.ground = s.model.as_ref().map(|m| if up2 { (m.foot.0 * 2.0, m.foot.1 * 2.0) } else { m.foot });
    let lay = |what: &[crate::adapt::appsheet::Rendered]| crate::adapt::aseprite::pixels(&plan, what);
    let (w, h, px, text) = crate::adapt::aseprite::export_with(&s.name, sw, sh, &plan, &clips, &image, VERSION, hull);
    crate::par::lap("sheet laid out", t);
    let t = std::time::Instant::now();
    write(&png, crate::io::png_owned(w, h, px))?;
    crate::par::lap("png written", t);
    let t = std::time::Instant::now();
    if split {
        let (w, h, px) = lay(&fx);
        write(&format!("{}_fx.png", base), crate::io::png_owned(w, h, px))?;
    }
    if !masks.is_empty() {
        let (w, h, px) = lay(&masks);
        write(&format!("{}_mask.png", base), crate::io::png_owned(w, h, px))?;
    }
    crate::par::lap("effects and mask sheets", t);
    let t = std::time::Instant::now();
    // --weapon: the colours under the mask (what the joints carry, as seen) on a sheet of their
    // own, trimmed and laid out by themselves, with its own JSON: over the body exported without
    // the weapon it gives the whole frame back, and where the weapon is behind, nothing shows.
    let under = |sheet: &[crate::adapt::appsheet::Rendered]| -> Vec<crate::adapt::appsheet::Rendered> {
        sheet
            .iter()
            .zip(&masks)
            .map(|(c, m)| {
                let frames = c.frames.iter().zip(&m.frames).map(|((ms, f), (_, g))| (*ms, crate::sprite::Frame { w: f.w, h: f.h, px: f.px.iter().zip(&g.px).map(|(p, q)| if q.is_some() { *p } else { None }).collect() })).collect();
                c.with_frames(frames)
            })
            .collect()
    };
    let weapons = weapon.then(|| under(&clips));
    let wbase = format!("{}_weapon", base);
    let wimage = format!("{}.png", wbase).rsplit(['/', '\\']).next().unwrap_or("").to_string();
    let wplan = weapons.as_ref().map(|ws| {
        let mut p = crate::adapt::aseprite::plan(sw, sh, ws, ws, true);
        p.exact = ticks.is_some();
        p.ground = plan.ground;
        p
    });
    let lay_weapon = |what: &[crate::adapt::appsheet::Rendered]| crate::adapt::aseprite::pixels(wplan.as_ref().expect("a weapon sheet"), what);
    if let (Some(ws), Some(wp)) = (&weapons, &wplan) {
        let (w, h, px, text) = crate::adapt::aseprite::export_with(&s.name, sw, sh, wp, ws, &wimage, VERSION, hull);
        write(&format!("{}.png", wbase), crate::io::png_owned(w, h, px))?;
        write(&format!("{}.json", wbase), text.into_bytes())?;
    }
    crate::par::lap("weapon sheet", t);
    let t = std::time::Instant::now();
    // The normal map sheet, frame for frame in the same places (OUT_n.png); the packed sheet
    // (OUT_p.png) and its palette (OUT_palette.png) from the colours and the normals.
    if normals || packed {
        let cx = crate::sprite::lint::Ctx::of(&s);
        let colour = if packed { Some(clips.clone()) } else { None };
        // A model's body takes the normals of its solids; what they did not draw (the outline,
        // smears, effects) the estimate from the picture.
        let jobs: Vec<(usize, usize)> = clips.iter().enumerate().flat_map(|(i, c)| (0..c.frames.len()).map(move |k| (i, k))).collect();
        let maps = crate::par::each(&jobs, |&(i, k)| {
            let mut n = crate::sprite::light::normal_map(&clips[i].frames[k].1, &cx);
            if let Some(d) = clips[i].deep.get(k).filter(|d| d.w == n.w && d.h == n.h) {
                for (p, q) in n.px.iter_mut().zip(&d.px) {
                    if p.is_some() && q.is_some() {
                        *p = *q;
                    }
                }
            }
            n
        });
        for (&(i, k), n) in jobs.iter().zip(maps) {
            clips[i].frames[k].1 = n;
        }
        clips.iter_mut().for_each(|c| c.deep.clear());
        crate::par::lap("normal maps", t);
        let t = std::time::Instant::now();
        if normals {
            let (w, h, px) = lay(&clips);
            write(&format!("{}_n.png", base), crate::io::png_owned(w, h, px))?;
        }
        crate::par::lap("normal sheet", t);
        let t = std::time::Instant::now();
        if let (Some(colour), Some(pal)) = (colour, &pal) {
            use crate::adapt::packed;
            let jobs: Vec<(usize, usize)> = colour.iter().enumerate().flat_map(|(i, c)| (0..c.frames.len()).map(move |k| (i, k))).collect();
            let mut done = crate::par::each(&jobs, |&(i, k)| {
                let f = &colour[i].frames[k].1;
                (packed::shine(f, &s.glow), packed::pack(f, &clips[i].frames[k].1, pal))
            })
            .into_iter();
            let (mut sheet, mut shines) = (Vec::new(), Vec::new());
            for c in &colour {
                let (mut ps, mut gs) = (Vec::new(), Vec::new());
                for ((ms, _), (g, p)) in c.frames.iter().zip(done.by_ref()) {
                    ps.push((*ms, p));
                    gs.push((*ms, g));
                }
                sheet.push(c.with_frames(ps));
                shines.push(c.with_frames(gs));
            }
            let (w, h, px) = lay(&sheet);
            let (_, _, mask) = lay(&shines);
            write(&format!("{}_p.png", base), crate::io::png_owned(w, h, packed::with_shine(px, &mask)))?;
            if weapons.is_some() {
                let (w, h, px) = lay_weapon(&under(&sheet));
                let (_, _, mask) = lay_weapon(&under(&shines));
                write(&format!("{}_p.png", wbase), crate::io::png_owned(w, h, packed::with_shine(px, &mask)))?;
            }
            // A skin's row: on the pixels of each colour, the skin's colour most of them have.
            let mut rows = vec![pal.clone()];
            rows.extend(pairs.iter().map(|p| packed::skin_row(pal, p)));
            // A skin whose colours the sheet made one is told so: each index is one colour.
            let hex = |c: [u8; 3]| format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
            for (k, p) in pairs.iter().enumerate() {
                for (i, got, other, n) in packed::skin_splits(pal, p) {
                    eprintln!("note: {}: skin {}: index {} is {} there, but {} px of it are {} (colours one in the sheet, apart in the skin): more --colours, or the colours kept apart in the file", file, skin_names[k], i, hex(got), n, hex(other));
                }
            }
            let (w, h, px) = packed::palette_image(&rows);
            write(&format!("{}_palette.png", base), crate::io::png_owned(w, h, px))?;
        }
        crate::par::lap("packed sheets", t);
    }
    write(&format!("{}.json", base), text.into_bytes())
}

/// `doug import SHEET.json -o OUT.char`: an app sheet as an editable character file (flat regions
/// per palette letter, a picture per part, clips placing them) that renders every frame as it was.
fn cmd_import(args: &[String]) -> Result<(), String> {
    let (mut file, mut out) = (String::new(), String::new());
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "-o" | "--out" => { out = args.get(i + 1).cloned().ok_or("-o needs a value")?; i += 1; }
            _ if file.is_empty() && !a.starts_with('-') => file = a.to_string(),
            _ => return Err(format!("import: unknown argument '{}'", a)),
        }
        i += 1;
    }
    if file.is_empty() || out.is_empty() {
        return Err("usage: doug import SHEET.json -o OUT.char".to_string());
    }
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {}", file, e))?;
    let stem = std::path::Path::new(&file).file_stem().and_then(|s| s.to_str()).unwrap_or("sprite").to_string();
    let chr = crate::adapt::appsheet::import(&text, &file, &stem).map_err(|e| format!("{}: {}", file, e))?;
    // The file must parse as it is written.
    crate::sprite::format::parse(&chr, &|n: &str| Err(format!("{}: an imported file names no other file", n))).map_err(|e| format!("{}: the imported file does not parse: {}", file, e))?;
    std::fs::write(&out, chr).map_err(|e| format!("{}: {}", out, e))
}

/// `doug diff A.json B.json [--clips A,B,...]`: compares two app sheets clip by clip, frame by frame,
/// by their pixels (and each frame's ms and the clip's loop); fails when a compared frame differs.
/// `doug check FILE.char [--clips A,B,...]`: in every clip (or the ones listed), each frame that
/// poses bones must show at least the `visible=` share of every bone that has one (a held weapon
/// hidden behind the body is a mistake). Lists the frames that do not and fails if any. With
/// `--motion`, the motion checks instead (`sprite::motion`: pop, eye, prop, torn, still, cadence, wrap).
fn cmd_check(args: &[String]) -> Result<(), String> {
    let mut file = String::new();
    let mut only: Option<Vec<String>> = None;
    let mut motion = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--motion" => motion = true,
            "--clips" => {
                only = Some(args.get(i + 1).ok_or("--clips needs a value")?.split(',').map(|c| c.to_string()).collect());
                i += 1;
            }
            a if file.is_empty() && !a.starts_with('-') => file = a.to_string(),
            a => return Err(format!("check: unknown argument '{}'", a)),
        }
        i += 1;
    }
    if file.is_empty() {
        return Err("usage: doug check FILE.char [--clips A,B,...] [--motion]".to_string());
    }
    let s = read_sprite(&file)?;
    let names: Vec<String> = s.clip_names(only.as_deref());
    // What the file's `require` lines ask for comes first, and fails either way.
    let unmet = s.unmet();
    for u in &unmet {
        println!("{}", u);
    }
    if !s.requires.is_empty() && unmet.is_empty() {
        println!("{}: every required clip and event is there", file);
    }
    // `require colours N`: the drawing and every clip asked, together.
    let mut unmet = unmet;
    if let Some(most) = s.colours {
        let mut frames = vec![s.render(None, false)?];
        for n in &names {
            frames.extend(crate::sprite::anim::render_clip(&s, n)?.into_iter().map(|(_, f)| f));
        }
        let refs: Vec<&crate::sprite::Frame> = frames.iter().collect();
        let (used, near) = crate::sprite::lint::colours_used(&refs, 6);
        let hex = |c: [u8; 3]| format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
        if used.len() > most {
            let pairs: Vec<String> = near.iter().map(|(a, b, d)| format!("{} {} ({:.3})", hex(*a), hex(*b), d)).collect();
            let line = format!("require: {} colours used, at most {} (the nearest pairs, to make one: {})", used.len(), most, pairs.join(", "));
            println!("{}", line);
            unmet.push(line);
        } else {
            println!("{}: {} colours used, at most {}", file, used.len(), most);
        }
    }
    if motion {
        let mut bad = unmet.len();
        for n in &names {
            let r = crate::sprite::motion::check(&s, n)?;
            for f in &r.faults {
                println!("{}: {}", n, f);
            }
            // A clip whose motion breaks the checks on purpose (a roll turns the whole body).
            let allowed = s.lint_allow.iter().find(|(rule, clip, _)| matches!(rule.as_str(), "motion" | "effect") && clip == n);
            if let Some((_, _, why)) = allowed {
                println!("{}: {} faults allowed: {}", n, r.faults.len(), why);
            } else {
                bad += r.faults.len();
            }
            println!(
                "{}: pop {}, eye jump {:.1} px, props {}, still {} ms, cadence {}, wrap {:.2}, torn {} px, slide {} px, dead {} ms: {}",
                n,
                r.pops,
                r.eye,
                r.props,
                r.still,
                if r.cadence { "uneven" } else { "even" },
                r.wrap,
                r.torn,
                r.slide,
                r.dead,
                if r.faults.is_empty() || allowed.is_some() { "ok" } else { "FAIL" }
            );
            // A blow's frame data, as the game counts it (60 a second, hit-stop left out).
            if let Some((a, b, c)) = s.clips.iter().find(|c| &c.name == n).and_then(crate::sprite::anim::clip_frame_data) {
                println!("{}: startup {}, active {}, recovery {} frames at 60 a second", n, a, b, c);
            }
        }
        println!("{}: {} clips checked for motion; {} faults{}", file, names.len(), bad - unmet.len(), if unmet.is_empty() { String::new() } else { format!(", {} required things missing", unmet.len()) });
        return if bad > 0 { Err(String::new()) } else { Ok(()) };
    }
    let watched: Vec<String> = s.bones.iter().filter(|b| b.visible.is_some()).map(|b| b.name.clone()).collect();
    let mut bad = 0;
    for (fault, line) in crate::review::held(&s, &file, &names)? {
        println!("{}", line);
        bad += fault as usize;
    }
    if watched.is_empty() {
        println!("{}: no bone has visible=, nothing to check", file);
    } else {
        println!("{}: {} clips checked for {}; {} frames hide them", file, names.len(), watched.join(", "), bad);
    }
    if bad + unmet.len() > 0 {
        return Err(String::new());
    }
    Ok(())
}

fn json_str(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// `doug lint FILE.char ... [--clips [A,B,...]] [--json] [--strict] [--summary]`: artist quality
/// checks (`sprite::lint`) on every drawing and view, and with `--clips` on every frame of every
/// clip (or the ones listed) plus the clip rules. Prints each rule's count, value, grade and first
/// cells; fails when a value passes its fail level (with `--strict`, its warn level).
/// `--summary` prints, per rule, the spread of values over everything linted instead.
fn cmd_lint(args: &[String]) -> Result<(), String> {
    use crate::sprite::lint::{self, Grade};
    let mut files: Vec<String> = Vec::new();
    let mut clips: Option<Option<Vec<String>>> = None;
    let (mut json, mut strict, mut summary) = (false, false, false);
    let mut ground: Option<crate::sprite::Rgb> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--clips" => {
                match args.get(i + 1).filter(|v| !v.starts_with('-') && !v.ends_with(".char")) {
                    Some(v) => {
                        clips = Some(Some(v.split(',').filter(|c| !c.is_empty()).map(|c| c.to_string()).collect()));
                        i += 1;
                    }
                    None => clips = Some(None),
                }
            }
            "--json" => json = true,
            "--strict" => strict = true,
            "--summary" => summary = true,
            "--ground" => {
                let v = args.get(i + 1).ok_or("lint: --ground needs a colour, #rrggbb")?;
                ground = Some(crate::sprite::hex(v).ok_or_else(|| format!("lint: --ground: '{}' is not #rrggbb", v))?);
                i += 1;
            }
            a if !a.starts_with('-') => files.push(a.to_string()),
            a => return Err(format!("lint: unknown argument '{}'", a)),
        }
        i += 1;
    }
    if files.is_empty() {
        return Err("usage: doug lint FILE.char ... [--clips [A,B,...]] [--ground #rrggbb] [--json] [--strict] [--summary]".to_string());
    }
    let mut worst = Grade::Ok;
    let mut spread: std::collections::BTreeMap<&'static str, Vec<f64>> = std::collections::BTreeMap::new();
    let mut ramp_warns = 0usize;
    let mut ramp_total = 0usize;
    let mut js: Vec<String> = Vec::new();
    // --palette all: every colourway of each file is linted as its own sprite, so each row keeps
    // its colour budget and its ramps' rules.
    let mut runs: Vec<(String, Pick)> = Vec::new();
    for file in &files {
        let asked = Pick::asked(&[]);
        if asked.variant.as_deref() == Some("all") {
            runs.push((file.clone(), Pick { variant: None, ..asked.clone() }));
            runs.extend(variant_names(file)?.into_iter().map(|n| (file.clone(), Pick { variant: Some(n), ..asked.clone() })));
        } else if asked.palette.as_deref() == Some("all") {
            let plain = Pick { palette: None, ..asked };
            runs.push((file.clone(), plain.clone()));
            for (name, _) in read_pick(file, &plain)?.palettes {
                runs.push((file.clone(), Pick { palette: Some(name), ..plain.clone() }));
            }
        } else {
            runs.push((file.clone(), asked));
        }
    }
    for (path, pick) in &runs {
        let s = read_pick(path, pick)?;
        let mut shown = path.clone();
        for (kind, name) in [("variant", &pick.variant), ("palette", &pick.palette)] {
            if let Some(n) = name {
                shown = format!("{} [{} {}]", shown, kind, n);
            }
        }
        let file = &shown;
        let mut cx = lint::Ctx::of(&s);
        cx.ground = ground;
        let names: Vec<String> = match &clips {
            None => Vec::new(),
            Some(only) => s.clip_names(only.as_deref()),
        };
        let out = crate::review::look(&s, &cx, &names)?;
        let ramps = lint::ramps(&s);
        ramp_total += ramps.len();
        ramp_warns += ramps.iter().filter(|r| !r.warn.is_empty()).count();
        for l in &out {
            for f in &l.findings {
                spread.entry(f.rule).or_default().push(f.value);
                worst = worst.max(f.grade());
            }
        }
        if summary {
            continue;
        }
        if json {
            let items: Vec<String> = out
                .iter()
                .map(|l| {
                    let rules: Vec<String> = l
                        .findings
                        .iter()
                        .map(|f| {
                            let cells: Vec<String> = f.cells.iter().map(|c| format!("[{},{}]", c.0, c.1)).collect();
                            format!("{{\"rule\":{},\"count\":{},\"value\":{:.3},\"grade\":{},\"cells\":[{}]}}", json_str(f.rule), f.count, f.value, json_str(f.grade().word()), cells.join(","))
                        })
                        .collect();
                    format!("{{\"label\":{},\"rules\":[{}]}}", json_str(&l.label), rules.join(","))
                })
                .collect();
            let rs: Vec<String> = ramps
                .iter()
                .map(|r| {
                    let dl: Vec<String> = r.dl.iter().map(|d| format!("{:.3}", d)).collect();
                    let w: Vec<String> = r.warn.iter().map(|w| json_str(w)).collect();
                    format!(
                        "{{\"ramp\":{},\"steps\":{},\"lightness_steps\":[{}],\"hue_shift\":{:.1},\"neutral\":{},\"saturation_peak\":{},\"warnings\":[{}]{}}}",
                        json_str(&r.name), r.steps, dl.join(","), r.shift, r.neutral, r.peak, w.join(","),
                        r.allowed.as_ref().map_or(String::new(), |a| format!(",\"allowed\":{}", json_str(a)))
                    )
                })
                .collect();
            js.push(format!("{{\"file\":{},\"items\":[{}],\"ramps\":[{}]}}", json_str(file), items.join(","), rs.join(",")));
            continue;
        }
        println!("{}", file);
        for l in &out {
            let bad: Vec<&lint::Finding> = l.findings.iter().filter(|f| f.grade() != Grade::Ok).collect();
            let g = l.findings.iter().map(|f| f.grade()).max().unwrap_or(Grade::Ok);
            println!("  {}: {}", l.label, g.word());
            for f in bad {
                let r = lint::rule(f.rule);
                let cells: Vec<String> = f.cells.iter().take(8).map(|c| format!("{},{}", c.0, c.1)).collect();
                let more = if f.cells.len() > 8 { format!(" (+{})", f.cells.len() - 8) } else { String::new() };
                println!(
                    "    {:<8} {:>4}  {:>7.2} {:<7} {} (warn {}, fail {})  {}{}",
                    f.rule, f.count, f.value, r.unit, f.grade().word(), r.warn, r.fail, cells.join(" "), more
                );
            }
        }
        for r in &ramps {
            let dl: Vec<String> = r.dl.iter().map(|d| format!("{:.2}", d)).collect();
            let state = if let Some(a) = &r.allowed {
                format!("ok (allowed: {})", a)
            } else if r.warn.is_empty() {
                "ok".to_string()
            } else {
                format!("warn: {}", r.warn.join("; "))
            };
            println!(
                "  ramp {}: {} steps, lightness steps {}, hue shift {:+.0}{}, {}",
                r.name, r.steps, dl.join(" "), r.shift, if r.neutral { " (grey)" } else { "" }, state
            );
        }
    }
    if summary {
        println!("{:<8} {:>6} {:>8} {:>8} {:>8} {:>8} {:>8}   levels", "rule", "n", "mean", "p50", "p90", "worst", "unit");
        for (rule, vs) in &spread {
            let mut v = vs.clone();
            v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let p = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
            let r = lint::rule(rule);
            let (lo, hi) = if r.low { (p(0.0), p(0.1)) } else { (p(0.9), p(1.0)) };
            println!(
                "{:<8} {:>6} {:>8.2} {:>8.2} {:>8.2} {:>8.2} {:>8}   warn {} fail {}{}",
                rule, v.len(), v.iter().sum::<f64>() / v.len() as f64, p(0.5), if r.low { hi } else { lo }, if r.low { lo } else { hi }, r.unit, r.warn, r.fail,
                if r.low { " (a minimum: p10 and min shown)" } else { "" }
            );
        }
        println!("ramps: {} of {} with a warning", ramp_warns, ramp_total);
    }
    if json {
        println!("[{}]", js.join(","));
    }
    if !json && !summary {
        println!("result: {}", worst.word());
    }
    if worst == Grade::Fail || (strict && worst == Grade::Warn) {
        return Err(String::new());
    }
    Ok(())
}

fn cmd_diff(args: &[String]) -> Result<(), String> {
    let mut files: Vec<String> = Vec::new();
    let mut only: Option<Vec<String>> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--clips" => { only = Some(args.get(i + 1).ok_or("--clips needs a value")?.split(',').map(|c| c.to_string()).collect()); i += 1; }
            a if !a.starts_with('-') && files.len() < 2 => files.push(a.to_string()),
            a => return Err(format!("diff: unknown argument '{}'", a)),
        }
        i += 1;
    }
    if files.len() != 2 {
        return Err("usage: doug diff A.json B.json [--clips A,B,...]".to_string());
    }
    let read = |f: &str| -> Result<(String, crate::adapt::appsheet::AppSheet), String> {
        let t = std::fs::read_to_string(f).map_err(|e| format!("{}: {}", f, e))?;
        let s = crate::adapt::appsheet::read(&t).map_err(|e| format!("{}: {}", f, e))?;
        Ok((t, s))
    };
    let ((ta, a), (tb, b)) = (read(&files[0])?, read(&files[1])?);
    let cmp = crate::adapt::appsheet::compare(&a, &b, only.as_deref())?;
    for l in &cmp.lines {
        print!("{}", format!("{}\n", l));
    }
    print!("{}", format!(
        "{} clips, {} frames compared: {} frames differ, {} clips differ in loop or length{}\n",
        cmp.clips,
        cmp.frames,
        cmp.differing,
        cmp.clips_differing,
        if ta == tb { " (the files are byte-identical)" } else { "" }
    ));
    if cmp.differing + cmp.clips_differing > 0 { Err(String::new()) } else { Ok(()) }
}

/// One watched file's metadata stamp: modified time and byte length (both checked so two saves
/// within one filesystem timestamp tick still trigger a re-render).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Stamp {
    modified: Option<std::time::SystemTime>,
    len: u64,
}

/// Normalises `.` and `..` path segments without touching the filesystem.
fn norm_path(p: &std::path::Path) -> std::path::PathBuf {
    let mut clean = std::path::PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                if matches!(clean.components().next_back(), Some(std::path::Component::Normal(_))) {
                    clean.pop();
                } else {
                    clean.push(c);
                }
            }
            _ => clean.push(c),
        }
    }
    if clean.as_os_str().is_empty() { std::path::PathBuf::from(".") } else { clean }
}

/// Scans `root` and any files it reads (`style`, `parts`, `extends`, `include`), recursively and
/// cycle-safely, returning a sorted, deduplicated list of paths to poll.
fn watch_paths(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut seen = std::collections::HashSet::new();
    let mut queue = std::collections::VecDeque::new();
    let mut out = Vec::new();
    let start = norm_path(root);
    seen.insert(start.clone());
    queue.push_back(start);
    while let Some(path) = queue.pop_front() {
        out.push(path.clone());
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        let dir = path.parent().unwrap_or_else(|| std::path::Path::new(""));
        for raw in text.lines() {
            let line = raw.split('#').next().unwrap_or("").trim();
            let mut w = line.split_whitespace();
            let Some(k) = w.next() else { continue };
            // A scene names its characters: `use NAME FILE`.
            let used = k == "use" && path.extension().is_some_and(|e| e == "scene");
            if used || matches!(k, "style" | "parts" | "extends" | "include") {
                if let Some(rel) = w.nth(used as usize) {
                    if !rel.contains("${") {
                        let next = norm_path(&dir.join(rel));
                        if seen.insert(next.clone()) {
                            queue.push_back(next);
                        }
                    }
                }
            }
        }
    }
    out.sort();
    out
}

/// Reads metadata stamps for every watched path (None when a path does not exist).
fn snapshot(paths: &[std::path::PathBuf]) -> Vec<(std::path::PathBuf, Option<Stamp>)> {
    paths
        .iter()
        .map(|p| {
            let st = std::fs::metadata(p).ok().map(|m| Stamp { modified: m.modified().ok(), len: m.len() });
            (p.clone(), st)
        })
        .collect()
}

/// Whether any watched file was added, removed, resized or saved since `prev`.
fn has_changed(prev: &[(std::path::PathBuf, Option<Stamp>)], now: &[(std::path::PathBuf, Option<Stamp>)]) -> bool {
    prev != now
}

/// One-line lint summary for `doug watch`: worst grade plus any non-ok rules (with their worst
/// grade / count) and ramp warning count.
fn lint_one_line(s: &crate::sprite::Sprite, view: Option<&str>, odd: bool, clip: Option<&str>) -> Result<String, String> {
    use crate::sprite::lint::{self, Grade};
    let cx = lint::Ctx::of(s);
    let mut findings: Vec<lint::Finding> = Vec::new();
    if let Some(name) = clip {
        let frames = crate::sprite::anim::render_clip_untrailed(s, name)?;
        let c = s.clips.iter().find(|c| c.name == name).ok_or_else(|| format!("no clip '{}'", name))?;
        for (_, f) in &frames {
            findings.extend(lint::frame(f, &cx));
        }
        findings.extend(lint::clip(&frames, c.looped, name.starts_with("idle"), &cx));
    } else {
        let f = s.render(view, odd)?;
        findings.extend(lint::frame(&f, &cx));
    }
    let mut worst = Grade::Ok;
    let mut by_rule: std::collections::BTreeMap<&'static str, (Grade, usize)> = std::collections::BTreeMap::new();
    for f in &findings {
        let g = f.grade();
        worst = worst.max(g);
        if g != Grade::Ok {
            let e = by_rule.entry(f.rule).or_insert((Grade::Ok, 0));
            e.0 = e.0.max(g);
            e.1 += f.count.max(1);
        }
    }
    let ramp_warns = lint::ramps(s).iter().filter(|r| !r.warn.is_empty()).count();
    let mut parts: Vec<String> = by_rule
        .into_iter()
        .map(|(r, (g, n))| format!("{} {} ({})", r, g.word(), n))
        .collect();
    if ramp_warns > 0 {
        parts.push(format!("{} ramp warn", ramp_warns));
    }
    if parts.is_empty() {
        Ok(format!("lint: {}", worst.word()))
    } else {
        Ok(format!("lint: {} ({})", worst.word(), parts.join(", ")))
    }
}

/// Options for one `doug watch` render cycle.
struct WatchOpts {
    file: String,
    out: String,
    clip: Option<String>,
    view: Option<String>,
    odd: bool,
    bones: bool,
    scale: usize,
    sets: Vec<(String, String)>,
}

/// Parses, renders (PNG for a drawing, GIF for a clip), writes `opts.out`, and returns the
/// one-line status plus every file read during parsing.
fn watch_render_once(opts: &WatchOpts) -> Result<(String, Vec<std::path::PathBuf>), String> {
    let dir = std::path::Path::new(&opts.file).parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let text = std::fs::read_to_string(&opts.file).map_err(|e| format!("{}: {}", opts.file, e))?;
    let loaded = std::cell::RefCell::new(Vec::<std::path::PathBuf>::new());
    let load = |name: &str| -> Result<String, String> {
        let p = norm_path(&dir.join(name));
        loaded.borrow_mut().push(p.clone());
        std::fs::read_to_string(&p).map_err(|e| format!("{}: {}", p.display(), e))
    };
    let s = parse_pick(&text, &load, &Pick::asked(&opts.sets)).map_err(|e| format!("{}: {}", opts.file, e))?;
    let summary = if let Some(name) = &opts.clip {
        let frames = crate::sprite::anim::render_clip_with(&s, name, opts.bones)?;
        let bytes = crate::io::gif(&frames, opts.scale);
        std::fs::write(&opts.out, bytes).map_err(|e| format!("{}: {}", opts.out, e))?;
        let total_ms: f64 = frames.iter().map(|(ms, _)| *ms).sum();
        let lint = lint_one_line(&s, None, false, Some(name))?;
        format!("{} ({} frames, {:.0} ms @{}x) | {}", opts.out, frames.len(), total_ms, opts.scale, lint)
    } else {
        let f = if opts.bones {
            crate::sprite::anim::render_bones(&s, opts.view.as_deref())?
        } else {
            s.render(opts.view.as_deref(), opts.odd)?
        };
        let bytes = crate::io::frame_png(&f, opts.scale);
        std::fs::write(&opts.out, bytes).map_err(|e| format!("{}: {}", opts.out, e))?;
        let lint = lint_one_line(&s, opts.view.as_deref(), opts.odd, None)?;
        format!("{} ({}x{} @{}x) | {}", opts.out, f.w, f.h, opts.scale, lint)
    };
    let mut paths = watch_paths(std::path::Path::new(&opts.file));
    for p in loaded.into_inner() {
        if !paths.contains(&p) {
            paths.push(p);
        }
    }
    paths.sort();
    paths.dedup();
    Ok((summary, paths))
}

/// `doug watch FILE.char [--clip NAME] [-o OUT.png|OUT.gif] [--scale N] [--view NAME] [--odd]
/// [--bones] [--set SLOT=VALUE ...]`: polls FILE.char and the files it reads (`style`, `parts`,
/// `extends`, `include`); on every save writes the PNG (or GIF with `--clip`), prints a one-line
/// lint summary, and keeps running on parse errors.
/// A scene file and its frames, each with its time.
fn scene_frames(file: &str) -> Result<(crate::scene::Scene, Vec<(f64, crate::sprite::Frame)>), String> {
    scene_text_frames(file, &std::fs::read_to_string(file).map_err(|e| format!("{}: {}", file, e))?)
}

/// The same for a text read as if it were the file's.
fn scene_text_frames(file: &str, text: &str) -> Result<(crate::scene::Scene, Vec<(f64, crate::sprite::Frame)>), String> {
    let named = |e: String| format!("{}: {}", file, e);
    let s = crate::scene::parse(text).map_err(named)?;
    // The characters' files are named from the scene's folder.
    let dir = std::path::Path::new(file).parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let load = |u: &crate::scene::Use| read_explained(&dir.join(&u.file).to_string_lossy(), &Pick { sets: u.sets.clone(), palette: u.palette.clone(), variant: u.variant.clone() });
    let frames = crate::scene::play(&s, &load).map_err(named)?;
    Ok((s, frames))
}

/// The picture that shows at a time.
fn moment(frames: &[(f64, crate::sprite::Frame)], ms: f64) -> crate::sprite::Frame {
    let mut t = 0.0;
    frames.iter().find(|f| { t += f.0; t > ms }).unwrap_or(&frames[frames.len() - 1]).1.clone()
}

/// Twelve moments of a scene, evenly spaced, on one picture.
fn moments(frames: &[(f64, crate::sprite::Frame)]) -> crate::sprite::Frame {
    let (n, long) = (frames.len().min(12), frames.iter().map(|f| f.0).sum::<f64>());
    let some: Vec<crate::sprite::Frame> = (0..n).map(|k| moment(frames, long * (k as f64 + 0.5) / n as f64)).collect();
    crate::io::tile(&some.iter().collect::<Vec<_>>(), 3, 2, Some([10, 10, 14]))
}

/// `doug scene FILE.scene -o OUT.gif|OUT.png [--at MS] [--scale N]`: a scene as a GIF, as one moment
/// (`--at`), or as a PNG of twelve moments, to look over.
fn cmd_scene(args: &[String]) -> Result<(), String> {
    const USE: &str = "usage: doug scene FILE.scene -o OUT.gif|OUT.png [--at MS] [--scale N]";
    let (mut file, mut out, mut at, mut scale) = (String::new(), String::new(), None, None);
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let val = |i: usize| args.get(i + 1).cloned().ok_or_else(|| format!("{} needs a value", a));
        match a {
            "-o" | "--out" => { out = val(i)?; i += 1; }
            "--at" => { at = Some(val(i)?.parse::<f64>().ok().filter(|v| *v >= 0.0).ok_or("--at is a time in ms")?); i += 1; }
            "--scale" => { scale = Some(val(i)?.parse().ok().filter(|n: &usize| (1..=20).contains(n)).ok_or("--scale is a whole number from 1 to 20")?); i += 1; }
            _ if file.is_empty() && !a.starts_with('-') => file = a.to_string(),
            _ => return Err(format!("scene: unknown argument '{}'", a)),
        }
        i += 1;
    }
    if file.is_empty() || out.is_empty() {
        return Err(USE.to_string());
    }
    let (s, frames) = scene_frames(&file)?;
    let long: f64 = frames.iter().map(|f| f.0).sum();
    let bytes = if let Some(ms) = at {
        crate::io::frame_png(&moment(&frames, ms), scale.unwrap_or(4))
    } else if out.ends_with(".gif") {
        crate::io::gif(&frames, scale.unwrap_or(3))
    } else if out.ends_with(".png") {
        crate::io::frame_png(&moments(&frames), scale.unwrap_or(2))
    } else {
        return Err(USE.to_string());
    };
    std::fs::write(&out, bytes).map_err(|e| format!("{}: {}", out, e))?;
    println!("{} {}x{}: {} frames, {:.0} ms -> {}", s.name, s.w, s.h, frames.len(), long, out);
    Ok(())
}

fn cmd_watch(args: &[String]) -> Result<(), String> {
    let mut file = String::new();
    let mut out = String::new();
    let mut clip: Option<String> = None;
    let mut view: Option<String> = None;
    let mut odd = false;
    let mut bones = false;
    let mut scale = 6usize;
    let mut sets: Vec<(String, String)> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let val = |i: usize| args.get(i + 1).cloned().ok_or_else(|| format!("{} needs a value", a));
        match a {
            "-o" | "--out" => { out = val(i)?; i += 1; }
            "--clip" => { clip = Some(val(i)?); i += 1; }
            "--view" => { view = Some(val(i)?); i += 1; }
            "--odd" => odd = true,
            "--bones" => bones = true,
            "--set" => { sets.push(slot_value(&val(i)?)?); i += 1; }
            "--scale" => {
                scale = val(i)?.parse().ok().filter(|&n: &usize| n >= 1).ok_or("--scale needs a whole number, at least 1")?;
                i += 1;
            }
            _ if file.is_empty() && !a.starts_with('-') => file = a.to_string(),
            _ => return Err(format!("watch: unknown argument '{}'", a)),
        }
        i += 1;
    }
    if file.is_empty() {
        return Err("usage: doug watch FILE.char [--clip NAME] [-o OUT.png|OUT.gif] [--scale N] [--view NAME] [--odd] [--bones] [--set SLOT=VALUE ...]".to_string());
    }
    if out.is_empty() {
        let stem = std::path::Path::new(&file).file_stem().and_then(|s| s.to_str()).unwrap_or("sprite");
        out = match &clip {
            Some(c) => format!("{}_{}.gif", stem, c),
            None => format!("{}.png", stem),
        };
    }
    let opts = WatchOpts { file, out, clip, view, odd, bones, scale, sets };
    let root = std::path::PathBuf::from(&opts.file);
    let mut paths = watch_paths(&root);
    let mut prev = snapshot(&paths);
    let extra = paths.len().saturating_sub(1);
    if extra > 0 {
        println!("watching {} (+ {} {}) -> {} (Ctrl-C to stop)", opts.file, extra, if extra == 1 { "file" } else { "files" }, opts.out);
    } else {
        println!("watching {} -> {} (Ctrl-C to stop)", opts.file, opts.out);
    }
    match watch_render_once(&opts) {
        Ok((line, next_paths)) => {
            println!("{}", line);
            paths = next_paths;
            prev = snapshot(&paths);
        }
        Err(e) => eprintln!("error: {}", e),
    }
    let tick = std::time::Duration::from_millis(150);
    loop {
        std::thread::sleep(tick);
        // Re-scan root dependencies too so newly added `style`/`parts`/`extends` lines are picked up.
        let mut current_paths = watch_paths(&root);
        for p in &paths {
            if !current_paths.contains(p) {
                current_paths.push(p.clone());
            }
        }
        current_paths.sort();
        let now = snapshot(&current_paths);
        if has_changed(&prev, &now) {
            match watch_render_once(&opts) {
                Ok((line, next_paths)) => {
                    println!("{}", line);
                    paths = next_paths;
                    prev = snapshot(&paths);
                }
                Err(e) => {
                    eprintln!("error: {}", e);
                    paths = current_paths;
                    prev = now;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("doug_watch_test_{}_{}_{}", tag, std::process::id(), n));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A tool called with these arguments: its words, or its error, and how many pictures.
    fn call(name: &str, args: &str) -> (Result<String, String>, usize) {
        use crate::mcp::Content;
        let args = crate::adapt::json::parse(args).expect("json");
        match mcp_tool(name, &args) {
            Err(e) => (Err(e), 0),
            Ok(c) => {
                let words = c.iter().filter_map(|c| if let Content::Text(t) = c { Some(t.as_str()) } else { None }).collect::<Vec<_>>().join("\n");
                (Ok(words), c.iter().filter(|c| matches!(c, Content::Png(_))).count())
            }
        }
    }

    #[test]
    fn picked_mixes_are_the_same_for_a_seed_and_differ_for_another() {
        let all: Vec<usize> = (0..40).collect();
        let a = chosen(all.clone(), 6, 7);
        assert_eq!(a.len(), 6);
        assert_eq!(a, chosen(all.clone(), 6, 7), "the same seed, the same mixes");
        assert!(a.windows(2).all(|w| w[0] < w[1]), "in their order, each once");
        assert_ne!(a, chosen(all.clone(), 6, 8));
        assert_eq!(chosen(all.clone(), 99, 1), all, "asking more than there are gives them all");
    }

    #[test]
    fn a_weapon_sheet_is_what_the_mask_joints_carry_on_an_atlas_of_its_own() {
        let dir = temp_dir("weapon");
        let p = |n: &str| dir.join(n).to_string_lossy().replace('\\', "/");
        let a = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        cmd_new(&a(&["golem", "-o", &p("g.char")])).unwrap();
        let ex = |more: &[&str]| cmd_export(&[a(&[&p("g.char"), "--format", "aseprite", "--clips", "slam", "-o", &p("g.json")]), a(more)].concat());
        assert!(ex(&["--weapon"]).is_err(), "--weapon needs --mask");
        ex(&["--mask", "fist.L,fist.R", "--weapon", "--godot", "--trim"]).unwrap();
        let bare = cmd_export(&a(&[&p("g.char"), "--format", "aseprite", "--clips", "slam", "-o", &p("h"), "--godot"]));
        assert!(bare.is_ok() && dir.join("h.tres").exists(), "an -o without .json still gets its .tres: {:?}", bare);
        let doc = |n: &str| crate::adapt::json::parse(&std::fs::read_to_string(p(n)).unwrap()).unwrap();
        let (body, arm) = (doc("g.json"), doc("g_weapon.json"));
        let size = |d: &crate::adapt::json::Json| ["w", "h"].map(|k| d.get("meta").unwrap().get("size").unwrap().get(k).unwrap().as_f64().unwrap());
        let (b, w) = (size(&body), size(&arm));
        assert!(w[0] * w[1] < b[0] * b[1] / 2.0, "the fists' atlas is the smaller: {:?} {:?}", w, b);
        let frames = |d: &crate::adapt::json::Json| d.get("frames").unwrap().as_arr().unwrap().to_vec();
        let (bf, wf) = (frames(&body), frames(&arm));
        assert_eq!(bf.len(), wf.len());
        let boxed = |f: &crate::adapt::json::Json| ["x", "y", "w", "h"].map(|k| f.get("spriteSourceSize").unwrap().get(k).unwrap().as_f64().unwrap());
        // Each frame's fists lie within the frame's own drawing, in the same cell.
        for (b, w) in bf.iter().zip(&wf) {
            let (b, w) = (boxed(b), boxed(w));
            if w[2] > 1.0 {
                assert!(w[0] >= b[0] && w[1] >= b[1] && w[0] + w[2] <= b[0] + b[2] && w[1] + w[3] <= b[1] + b[3], "{:?} in {:?}", w, b);
            }
        }
        assert!(std::fs::read_to_string(p("g_weapon.tres")).unwrap().contains("path=\"g_weapon.png\""));
    }

    #[test]
    fn the_duelists_body_is_hurt_apart_from_its_sword_and_its_lunge_lands() {
        let dir = temp_dir("hurt");
        let p = |n: &str| dir.join(n).to_string_lossy().replace('\\', "/");
        let a = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        cmd_new(&a(&["duelist", "-o", &p("d.char")])).unwrap();
        cmd_export(&a(&[&p("d.char"), "--scene", "--clips", "lunge", "-o", &p("d.json")])).unwrap();
        let sheet = crate::adapt::json::parse(&std::fs::read_to_string(p("d.json")).unwrap()).unwrap();
        let frames = sheet.get("frames").unwrap().as_arr().unwrap();
        let tag = sheet.get("meta").unwrap().get("frameTags").unwrap().as_arr().unwrap().iter().find(|t| t.get("name").unwrap().as_str() == Some("lunge-right")).unwrap();
        let (from, to) = (tag.get("from").unwrap().as_f64().unwrap() as usize, tag.get("to").unwrap().as_f64().unwrap() as usize);
        let hit = frames[from..=to].iter().find(|f| f.get("events").is_some()).expect("the lunge lands on a frame");
        let most_x = |key: &str, only: Option<&str>| -> f64 {
            hit.get(key).unwrap().as_obj().unwrap().iter().filter(|(n, _)| only.is_none_or(|o| o == n)).flat_map(|(_, v)| v.as_arr().unwrap().iter().map(|c| c.as_arr().unwrap()[0].as_f64().unwrap())).fold(f64::MIN, f64::max)
        };
        let (body, blade) = (most_x("hurtHulls", None), most_x("hulls", Some("hand.R")));
        // The sword reaches past 100; the body's polygons stop short of it (before: the chest's went
        // as far as the blade).
        assert!(blade > 100.0 && body < 90.0, "body {} blade {}", body, blade);
        assert!(std::fs::read_to_string(p("d.tres")).unwrap().contains("metadata/frame_data = {\"lunge-down\": Vector3i("));
        cmd_check(&a(&[&p("d.char")])).unwrap();
        std::fs::write(p("e.char"), std::fs::read_to_string(p("d.char")).unwrap().replace(" event=hit", "")).unwrap();
        assert!(cmd_check(&a(&[&p("e.char")])).is_err(), "a lunge that never lands fails check");
        // `-cape` leaves the cape out of the body: the chest's first frame has fewer capsules.
        let chest = |hurt: &str| {
            cmd_export(&a(&[&p("d.char"), "--scene", "--clips", "idle", "--hurt", hurt, "-o", &p("c.json")])).unwrap();
            let j = crate::adapt::json::parse(&std::fs::read_to_string(p("c.json")).unwrap()).unwrap();
            j.get("frames").unwrap().as_arr().unwrap()[0].get("hurt").unwrap().get("chest").unwrap().as_arr().unwrap().len()
        };
        let (with, without) = (chest("chest"), chest("chest,-cape"));
        assert!(without < with, "with the cape {} capsules, without {}", with, without);
        assert!(cmd_export(&a(&[&p("d.char"), "--scene", "--hurt", "chest,-coat", "-o", &p("x.json")])).is_err(), "an unknown joint is said");
    }

    #[test]
    fn a_game_line_is_enough_for_a_scene_and_a_flag_wins() {
        let dir = temp_dir("game");
        let p = |n: &str| dir.join(n).to_string_lossy().replace('\\', "/");
        let a = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        cmd_new(&a(&["golem", "-o", &p("g.char")])).unwrap();
        let text = std::fs::read_to_string(p("g.char")).unwrap();
        std::fs::write(p("g.char"), format!("game hit=fist.R hurt=chest points=fist.R hull=5 ticks=60\n{}", text)).unwrap();
        // Into folders that are not there yet.
        cmd_export(&a(&[&p("g.char"), "--scene", "-o", &p("not/there/g.json")])).unwrap();
        let tscn = std::fs::read_to_string(p("not/there/g.doug.tscn")).unwrap();
        assert!(tscn.contains("parent=\"Hitbox\"") && tscn.contains("[node name=\"chest\" type=\"CollisionPolygon2D\" parent=\"Hurtbox\"]") && tscn.contains("parent=\"Points\""));
        let json = std::fs::read_to_string(p("not/there/g.json")).unwrap();
        // The most corners of the fist's polygon over the frames.
        let hull = |j: &str| crate::adapt::json::parse(j).unwrap().get("frames").unwrap().as_arr().unwrap().iter().filter_map(|f| f.get("hulls").and_then(|h| h.get("fist.R")).and_then(|v| v.as_arr()).map(|v| v.len())).max();
        assert_eq!(hull(&json), Some(5), "hull=5 from the file");
        // 60 ticks a second: every frame a whole number of ticks.
        let sheet = crate::adapt::json::parse(&json).unwrap();
        for f in sheet.get("frames").unwrap().as_arr().unwrap() {
            let ticks = f.get("duration").unwrap().as_f64().unwrap() * 60.0 / 1000.0;
            assert!((ticks - ticks.round()).abs() < 0.01, "{} ticks", ticks);
        }
        cmd_export(&a(&[&p("g.char"), "--scene", "--hurt", "head", "--hull", "8", "-o", &p("flag/g.json")])).unwrap();
        let tscn = std::fs::read_to_string(p("flag/g.doug.tscn")).unwrap();
        assert!(tscn.contains("[node name=\"head\" type=\"CollisionPolygon2D\" parent=\"Hurtbox\"]") && !tscn.contains("[node name=\"chest\""), "--hurt on the line wins");
        assert_eq!(hull(&std::fs::read_to_string(p("flag/g.json")).unwrap()), Some(8));
        assert!(!std::fs::read_dir(p("not/there")).unwrap().any(|e| e.unwrap().file_name().to_string_lossy().ends_with(".tmp")), "no temporary file left");
    }

    #[test]
    fn a_build_watch_rewrites_the_scene_on_a_save() {
        let dir = temp_dir("buildwatch");
        let p = |n: &str| dir.join(n).to_string_lossy().replace('\\', "/");
        let a = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        cmd_new(&a(&["duelist", "-o", &p("d.char")])).unwrap();
        let text = std::fs::read_to_string(p("d.char")).unwrap().replacen("model foot=", "game hit=hand.R hurt=head,chest,hips points=foot.L\nmodel foot=", 1);
        std::fs::write(p("d.char"), &text).unwrap();
        std::fs::write(p("JOBS"), format!("export {} --scene -o {}\n", p("d.char"), p("art/d.json"))).unwrap();
        let (jobs, scene) = (p("JOBS"), p("art/d.doug.tscn"));
        let watcher = std::thread::spawn(move || build_watch(&jobs, Some(1), false, Some(2), std::time::Duration::from_millis(20), |_| {}));
        let wait = |what: &dyn Fn() -> bool| {
            let t = std::time::Instant::now();
            while !what() {
                assert!(t.elapsed().as_secs() < 30, "waited too long");
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            t.elapsed()
        };
        wait(&|| std::path::Path::new(&scene).exists());
        let first = std::fs::read(&scene).unwrap();
        // Wait out the first round's snapshot, then save a longer first lunge frame.
        std::thread::sleep(std::time::Duration::from_millis(200));
        let at = text.find("clip lunge").unwrap();
        let edited = format!("{}{}", &text[..at], text[at..].replacen("frame 80", "frame 150", 1));
        std::fs::write(p("d.char"), &edited).unwrap();
        let took = wait(&|| std::fs::read(&scene).is_ok_and(|b| b != first));
        watcher.join().unwrap().unwrap();
        assert!(took.as_millis() < 1000, "the scene came {} ms after the save", took.as_millis());
        cmd_export(&a(&[&p("d.char"), "--scene", "-o", &p("cold/d.json")])).unwrap();
        for f in ["d.doug.tscn", "d.tres", "d.png", "d.json"] {
            assert!(std::fs::read(p(&format!("art/{}", f))).unwrap() == std::fs::read(p(&format!("cold/{}", f))).unwrap(), "{} as a cold export", f);
        }
    }

    #[test]
    fn a_scene_is_written_beside_lean_resources_and_a_build_knows_it() {
        let dir = temp_dir("scene");
        let p = |n: &str| dir.join(n).to_string_lossy().replace('\\', "/");
        let a = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        cmd_new(&a(&["golem", "-o", &p("g.char")])).unwrap();
        cmd_export(&a(&[&p("g.char"), "--scene", "--areas", "fist.R", "--hurt", "chest", "--normals", "-o", &p("g.json")])).unwrap();
        let read = |n: &str| std::fs::read_to_string(p(n)).unwrap();
        assert!(read("g.doug.tscn").contains("[node name=\"fist_R\" type=\"CollisionPolygon2D\" parent=\"Hitbox\"]"));
        assert!(read("g.doug.tscn").contains("path=\"g.tres\""), "the scene is on the colour sheet's resource");
        for t in ["g.tres", "g_n.tres"] {
            assert!(!read(t).contains("metadata/hulls") && !read(t).contains("metadata/areas"), "{} is lean", t);
        }
        assert!(read("g.json").contains("\"hulls\""), "the JSON keeps them all, the hurt joint's too");
        assert!(cmd_export(&a(&[&p("g.char"), "--hurt", "chest", "--format", "aseprite", "-o", &p("h.json")])).is_err(), "--hurt goes with --scene");
        assert!(cmd_export(&a(&[&p("g.char"), "--scene", "--format", "app", "-o", &p("h.json")])).is_err());
        let outs = job_outputs(&a(&["export", "g.char", "--scene", "-o", "art/g.json"]));
        assert_eq!(outs, a(&["art/g.json", "art/g.png", "art/g.tres", "art/g.doug.tscn"]), "--scene alone names its files");
    }

    #[test]
    fn a_model_stands_on_its_foot_in_the_godot_resource() {
        let dir = temp_dir("ground");
        let p = |n: &str| dir.join(n).to_string_lossy().replace('\\', "/");
        let a = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        cmd_new(&a(&["duelist", "-o", &p("d.char")])).unwrap();
        let origin = |more: &[&str]| {
            cmd_export(&[a(&[&p("d.char"), "--format", "aseprite", "--clips", "idle", "--godot", "-o", &p("d.json")]), a(more)].concat()).unwrap();
            let t = std::fs::read_to_string(p("d.tres")).unwrap();
            t.lines().find(|l| l.starts_with("metadata/origin")).unwrap_or("").to_string()
        };
        // The duelist's `model foot=56,68`, not its drawing box's bottom middle (56, 92).
        assert_eq!(origin(&[]), "metadata/origin = Vector2(56.0, 68.0)");
        assert_eq!(origin(&["--fit-top", "10"]), "metadata/origin = Vector2(56.0, 68.0)", "--fit-top moves no cell");
        assert_eq!(origin(&["--trim"]), "metadata/origin = Vector2(56.0, 68.0)");
        assert_eq!(origin(&["--upscale", "2"]), "metadata/origin = Vector2(112.0, 136.0)", "doubled with the drawing");
    }

    #[test]
    fn a_colour_budget_fails_check_and_names_the_nearest_pair() {
        let dir = temp_dir("colours");
        let p = |n: &str| dir.join(n).to_string_lossy().replace('\\', "/");
        let art = "sprite a 3x1\nregion a #ff0000\nregion b #fe0000\nregion c #0000ff\nrows\nabc\nend\n";
        std::fs::write(p("a.char"), format!("{}require colours 3\n", art)).unwrap();
        assert!(cmd_check(&[p("a.char")]).is_ok());
        std::fs::write(p("a.char"), format!("{}require colours 2\n", art)).unwrap();
        assert!(cmd_check(&[p("a.char")]).is_err());
        let f = crate::sprite::Frame { w: 3, h: 1, px: vec![Some([255, 0, 0]), Some([254, 0, 0]), Some([0, 0, 255])] };
        let (used, near) = crate::sprite::lint::colours_used(&[&f], 1);
        assert_eq!(used.len(), 3);
        assert_eq!((near[0].0, near[0].1), ([254, 0, 0], [255, 0, 0]));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_palette_is_cut_to_n_keeping_hues_apart() {
        // Two blues and two greys a step apart, the greys more used: cut to 2, each ramp keeps one
        // of its own (the more used), not one blue gone grey.
        let counts = [([40, 70, 140], 5), ([50, 82, 150], 3), ([120, 120, 124], 9), ([132, 132, 136], 7)];
        let to = crate::sprite::lint::reduce(&counts, 2);
        assert_eq!(to.get(&[50, 82, 150]), Some(&[40, 70, 140]));
        assert_eq!(to.get(&[132, 132, 136]), Some(&[120, 120, 124]));
        assert_eq!(to.len(), 2);
        assert!(crate::sprite::lint::reduce(&counts, 4).is_empty());
        assert!(cmd_export(&["a.char".into(), "--format".into(), "aseprite".into(), "-o".into(), "a.json".into(), "--colours".into(), "1".into()]).is_err());
        assert!(cmd_export(&["a.char".into(), "--format".into(), "aseprite".into(), "-o".into(), "a.json".into(), "--skins".into(), "x".into()]).is_err());
    }

    #[test]
    fn a_silhouette_is_the_figure_in_one_flat_colour() {
        let dir = temp_dir("silhouette");
        let p = |n: &str| dir.join(n).to_string_lossy().replace('\\', "/");
        std::fs::write(p("a.char"), "sprite a 3x1\nregion a #ff0000\nregion b #00ff00\nrows\nab.\nend\n").unwrap();
        let run = |extra: &[&str]| {
            let mut args: Vec<String> = vec![p("a.char"), "-o".into(), p("s.txt")];
            args.extend(extra.iter().map(|s| s.to_string()));
            cmd_sprite(&args)
        };
        run(&["--silhouette"]).expect("draws");
        let text = std::fs::read_to_string(p("s.txt")).unwrap();
        assert!(text.contains("#000000") && !text.contains("#ff0000") && !text.contains("#00ff00"), "{}", text);
        run(&["--silhouette", "#203040"]).expect("draws");
        assert!(std::fs::read_to_string(p("s.txt")).unwrap().contains("#203040"));
        assert!(run(&["--silhouette", "--light", "day"]).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_build_skips_a_job_whose_files_have_not_changed() {
        let dir = temp_dir("build");
        let p = |n: &str| dir.join(n).to_string_lossy().replace('\\', "/");
        std::fs::write(p("ink.char"), "region a #ff0000\n").unwrap();
        std::fs::write(p("a.char"), "sprite a 2x1\ninclude ink.char\nrows\naa\nend\n").unwrap();
        std::fs::write(p("b.char"), "sprite b 1x1\nregion b #00ff00\nrows\nb\nend\n").unwrap();
        let jobs = p("jobs.txt");
        std::fs::write(&jobs, format!("sprite {} -o {}\nsprite {} -o {}\n", p("a.char"), p("a.png"), p("b.char"), p("b.png"))).unwrap();
        let run = |force: bool| build_jobs(&jobs, Some(2), force).expect("builds").0;
        assert!(run(false).starts_with("2 jobs, 0 failed"));
        assert!(run(false).contains("0 jobs, 0 failed") && run(false).contains("2 up to date"));
        // An included file changes: only the job that read it runs.
        std::fs::write(p("ink.char"), "region a #ff00ff\n").unwrap();
        let said = run(false);
        assert!(said.starts_with("1 jobs") && said.contains("1 up to date"), "{}", said);
        // An output gone runs its job; --force runs them all.
        std::fs::remove_file(p("b.png")).unwrap();
        assert!(run(false).starts_with("1 jobs"));
        assert!(run(true).starts_with("2 jobs"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_agent_with_no_file_tools_starts_edits_reads_and_plays_a_scene() {
        let dir = temp_dir("mcp");
        let at = |n: &str| dir.join(n).to_string_lossy().replace('\\', "/");
        // A name with no ending, in a folder that is not there yet.
        let fire = at("art/fire");
        assert!(call("doug_new", &format!(r#"{{"starter":"burst","file":"{}"}}"#, fire)).0.expect("written").contains("sprite fire 72x72"));
        let edit = |old: &str, new: &str| call("doug_make", &format!(r#"{{"file":"{}","edits":[{{"old":"{}","new":"{}"}}]}}"#, fire, old, new));
        let (words, pictures) = edit("ink #2a1420", "ink #101020");
        assert!(words.expect("made").contains("art/out/fire") && pictures >= 1);
        let read = || call("doug_read", &format!(r#"{{"file":"{}.char"}}"#, fire)).0.expect("reads");
        assert!(read().contains("ink #101020"));
        // What is not there, there twice, or breaks the file leaves it as it was.
        let before = read();
        assert!(edit("ink #ffffff", "x").0.expect_err("absent").contains("not in the file"));
        assert!(edit("stance spark", "x").0.expect_err("twice").contains("2 times"));
        assert!(edit("ink #101020", "inc #101020").0.expect_err("broken").contains("not written"));
        assert_eq!(read(), before);
        let (words, pictures) = call("doug_scene", &format!(r##"{{"file":"{}","text":"scene s 80x80\nuse f fire.char\nactor f 40,60\n  play burst\n"}}"##, at("art/show.scene")));
        assert!(words.expect("plays").contains("art/out/show/scene.gif") && pictures == 1);
        assert!(dir.join("art/out/show/scene.gif").exists());
        assert_eq!(our_files(&dir), ["art/fire.char", "art/show.scene"]);
        assert!(call("doug_read", r#"{"file":"secrets.txt"}"#).0.is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_skill_is_written_over_itself_and_over_nothing_else() {
        let dir = temp_dir("skill");
        let to = dir.join("doug-sprites");
        write_skill(&to).expect("new");
        write_skill(&to).expect("again");
        assert!(to.join("reference/model.md").exists());
        std::fs::write(to.join("SKILL.md"), "name: other\n").expect("writes");
        assert!(write_skill(&to).expect_err("not ours").contains("not touched"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn watch_discovers_dependencies_and_detects_changes() {
        let dir = temp_dir("deps");
        let style = dir.join("s.style");
        let parts = dir.join("p.parts");
        let base = dir.join("base.char");
        let child = dir.join("child.char");
        std::fs::write(&style, "ink #15141a\npass outline\n").unwrap();
        std::fs::write(&parts, "# empty parts\n").unwrap();
        std::fs::write(&base, "sprite base 4x4\nstyle s.style\nparts p.parts\nregion a #808080\nrows\n....\n.2a.\n.2a.\n....\nend\n").unwrap();
        std::fs::write(&child, "extends base.char\n").unwrap();

        let paths = watch_paths(&child);
        assert!(paths.contains(&child), "{:?}", paths);
        assert!(paths.contains(&base), "{:?}", paths);
        assert!(paths.contains(&style), "{:?}", paths);
        assert!(paths.contains(&parts), "{:?}", paths);

        let snap0 = snapshot(&paths);
        assert!(!has_changed(&snap0, &snapshot(&paths)));

        // Editing a referenced style file changes the snapshot even within the same clock tick.
        std::fs::write(&style, "ink #15141a\npass outline mode=selective\n").unwrap();
        let snap1 = snapshot(&paths);
        assert!(has_changed(&snap0, &snap1));
        assert!(!has_changed(&snap1, &snapshot(&paths)));

        // Editing the .char file itself also triggers change detection.
        std::fs::write(&child, "extends base.char\n# edited\n").unwrap();
        let snap2 = snapshot(&paths);
        assert!(has_changed(&snap1, &snap2));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn watch_renders_png_gif_and_recovers_from_parse_error() {
        let dir = temp_dir("render");
        let chr = dir.join("mini.char");
        let png = dir.join("mini.png");
        let gif = dir.join("mini_idle.gif");
        let good = "sprite mini 6x6\nregion a #808080\ngroup g chars=a\nrows\n......\n.4a.\n.4a.\n.4a.\n.4a.\n......\nend\nclip idle canvas=6x6 at=0,0 loop\nframe 200\nframe 200\n  move g by=0,-1\nend\n";
        std::fs::write(&chr, good).unwrap();

        let png_opts = WatchOpts {
            file: chr.to_string_lossy().into_owned(),
            out: png.to_string_lossy().into_owned(),
            clip: None,
            view: None,
            odd: false,
            bones: false,
            scale: 4,
            sets: Vec::new(),
        };
        let (line, _) = watch_render_once(&png_opts).unwrap();
        assert!(line.contains("lint:"), "{}", line);
        let bytes = std::fs::read(&png).unwrap();
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");

        let gif_opts = WatchOpts {
            file: chr.to_string_lossy().into_owned(),
            out: gif.to_string_lossy().into_owned(),
            clip: Some("idle".into()),
            view: None,
            odd: false,
            bones: false,
            scale: 4,
            sets: Vec::new(),
        };
        let (gline, _) = watch_render_once(&gif_opts).unwrap();
        assert!(gline.contains("2 frames") && gline.contains("lint:"), "{}", gline);
        let gbytes = std::fs::read(&gif).unwrap();
        assert_eq!(&gbytes[..6], b"GIF89a");

        // A parse error returns Err cleanly; fixing the file renders again.
        std::fs::write(&chr, "sprite mini 6x6\nnot_a_valid_directive\n").unwrap();
        assert!(watch_render_once(&png_opts).is_err());
        std::fs::write(&chr, good).unwrap();
        assert!(watch_render_once(&png_opts).is_ok());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn write_skill_updates_prunes_stale_files_and_guards_foreign_dir() {
        let dir = temp_dir("skill");
        let foreign = dir.join("foreign");
        std::fs::create_dir_all(&foreign).unwrap();
        std::fs::write(foreign.join("SKILL.md"), "---\nname: other-skill\n---\n").unwrap();
        assert!(write_skill(&foreign).unwrap_err().contains("not touched"));
        assert!(foreign.join("SKILL.md").exists());

        let ours = dir.join("doug-sprites");
        write_skill(&ours).unwrap();
        let stale = ours.join("old").join("gone.md");
        std::fs::create_dir_all(stale.parent().unwrap()).unwrap();
        std::fs::write(&stale, "stale").unwrap();
        std::fs::write(ours.join("obsolete.txt"), "stale").unwrap();
        std::fs::write(ours.join("reference/model.md"), "outdated").unwrap();

        write_skill(&ours).unwrap();
        assert!(!stale.exists());
        assert!(!ours.join("old").exists());
        assert!(!ours.join("obsolete.txt").exists());
        let model = std::fs::read_to_string(ours.join("reference/model.md")).unwrap();
        let expected = crate::setup::SKILL.iter().find(|(n, _)| *n == "reference/model.md").unwrap().1.replace("\r\n", "\n");
        assert_eq!(model, expected);
        assert!(ours.join("SKILL.md").exists());

        // After an update: only the folders that hold one of doug's skills are written again.
        std::fs::write(ours.join("reference/model.md"), "outdated").unwrap();
        let none = dir.join("not-installed");
        let wrote = refresh_skills(&[ours.clone(), foreign.clone(), none.clone()]).unwrap();
        assert_eq!(wrote, vec![ours.clone()]);
        assert_eq!(std::fs::read_to_string(ours.join("reference/model.md")).unwrap(), expected);
        assert!(!none.exists() && std::fs::read_to_string(foreign.join("SKILL.md")).unwrap().contains("other-skill"));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
