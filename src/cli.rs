// The command line: the only module that reads or writes files.

const VERSION: &str = env!("CARGO_PKG_VERSION");

const USAGE: &str = "doug: pixel-art characters and animations from text files

  doug sprite FILE.char -o OUT.png|OUT.txt [--view NAME] [--odd] [--scale N] [--set SLOT=VALUE ...]
  doug sprite FILE.char --clip NAME -o OUT[.txt|.png|.gif] [--scale N] [--bones]
  doug new TEMPLATE.char --set SLOT=VALUE ... -o NEW.char
  doug export FILE.char --format app|aseprite -o OUT.json
  doug import SHEET.json -o OUT.char
  doug diff A.json B.json [--clips A,B,...]
  doug check FILE.char [--clips A,B,...] [--motion]
  doug lint FILE.char ... [--clips [A,B,...]] [--json] [--strict] [--summary]
  doug watch FILE.char [--clip NAME] [-o OUT.png|OUT.gif] [--scale N] [--view NAME] [--bones]
  doug validate FILE.char ... [--json] [--set SLOT=VALUE ...]
  doug mcp     (an MCP server on stdio: render, grid, lint, validate, check, slots, new, export for an AI agent)
  doug version

Formats and options: docs/sprites.md. Making characters with an agent: skills/doug-sprites.
Commands: doug sprite | new | export | import | diff | check | lint | watch | validate | mcp (each alone prints its usage)
";

/// The colourway every file is read in (`--palette NAME`, taken out of the arguments by `run`).
static PALETTE: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();

pub fn run() {
    let mut args: Vec<String> = std::env::args().collect();
    let mut palette = None;
    if let Some(i) = args.iter().position(|a| a == "--palette") {
        if matches!(args.get(1).map(|s| s.as_str()), Some("sprite" | "lint" | "check" | "export" | "watch")) && i + 1 < args.len() {
            palette = Some(args.remove(i + 1));
            args.remove(i);
        }
    }
    let _ = PALETTE.set(palette);
    let r = match args.get(1).map(|s| s.as_str()) {
        None | Some("help") | Some("--help") | Some("-h") => {
            print!("{}", USAGE);
            Ok(())
        }
        Some("sprite") => cmd_sprite(&args[2..]),
        Some("new") => cmd_new(&args[2..]),
        Some("export") => cmd_export(&args[2..]),
        Some("import") => cmd_import(&args[2..]),
        Some("diff") => cmd_diff(&args[2..]),
        Some("check") => cmd_check(&args[2..]),
        Some("lint") => cmd_lint(&args[2..]),
        Some("watch") => cmd_watch(&args[2..]),
        Some("validate") => cmd_validate(&args[2..]),
        Some("mcp") => crate::mcp::serve(),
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
       --rim #rrggbb sets the rim colour of the light (the edge away from it)
       --upscale 2 doubles it with MMPX (pixel-art aware, no new colour) before --scale".to_string());
    }
    if rim.is_some() && light.is_none() {
        return Err("--rim goes with --light".to_string());
    }
    if normals && light.is_some() {
        return Err("--normals and --light: pick one".to_string());
    }
    let s = read_sprite_with(&file, &sets)?;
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
    let write = |path: &str, bytes: Vec<u8>| std::fs::write(path, bytes).map_err(|e| format!("{}: {}", path, e));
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
        // Clips rendered on every core (a shared counter hands out the next clip), written in order.
        let texts = par_map(&s.clips, |c| crate::sprite::anim::render_clip_with(&s, &c.name, bones).map(|f| crate::sprite::format::clip_text(&c.name, &f)));
        for (c, t) in s.clips.iter().zip(texts) {
            write(&format!("{}/{}.{}.txt", out.trim_end_matches(['/', '\\']), stem, c.name), t?.into_bytes())?;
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
pub(crate) fn grid_text(s: &crate::sprite::Sprite, view: Option<&str>) -> Result<String, String> {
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
pub(crate) fn file_and_loader(file: &str) -> Result<(String, impl Fn(&str) -> Result<String, String>), String> {
    let dir = std::path::Path::new(file).parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {}", file, e))?;
    let load = move |name: &str| -> Result<String, String> {
        let p = dir.join(name);
        std::fs::read_to_string(&p).map_err(|e| format!("{}: {}", p.display(), e))
    };
    Ok((text, load))
}

/// Reads and parses a `.char` file, a template's slots filled from `sets`.
fn read_sprite_with(file: &str, sets: &[(String, String)]) -> Result<crate::sprite::Sprite, String> {
    let (text, load) = file_and_loader(file)?;
    let palette = PALETTE.get().and_then(|p| p.as_deref());
    crate::sprite::format::parse_in(&text, &load, sets, palette).map_err(|e| format!("{}: {}", file, e))
}

/// `SLOT=VALUE`, from `--set`.
fn slot_value(v: &str) -> Result<(String, String), String> {
    v.split_once('=').filter(|(k, _)| !k.is_empty()).map(|(k, v)| (k.to_string(), v.to_string())).ok_or_else(|| format!("--set is SLOT=VALUE, got '{}'", v))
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
        return Err("usage: doug new TEMPLATE.char [--set SLOT=VALUE ...] -o NEW.char".to_string());
    }
    new_file(&file, &sets, &out)
}

/// Writes `out`, a plain character file made from the template `file` with `sets` (`doug new`).
pub(crate) fn new_file(file: &str, sets: &[(String, String)], out: &str) -> Result<(), String> {
    let (file, out) = (file.to_string(), out.to_string());
    let (text, load) = file_and_loader(&file)?;
    if !crate::sprite::template::uses_templates(&text) {
        return Err(format!("{}: not a template (no extends, slot, parts or place line)", file));
    }
    let plain = crate::sprite::template::expand(&text, &load, sets).map_err(|e| format!("{}: {}", file, e))?;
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
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let val = |i: usize| args.get(i + 1).cloned().ok_or_else(|| format!("{} needs a value", a));
        match a {
            "-o" | "--out" => { out = val(i)?; i += 1; }
            "--split-fx" => split = true,
            "--upscale" => {
                if val(i)? != "2" {
                    return Err("--upscale takes 2 (MMPX)".to_string());
                }
                up2 = true;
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
    if file.is_empty() || out.is_empty() || !["app", "aseprite"].contains(&format.as_str()) {
        return Err("usage: doug export FILE.char --format app|aseprite -o OUT.json [--clips A,B,...] [--fit-top ROW] [--set SLOT=VALUE ...] [--palette NAME|all] [--normals] [--split-fx] [--upscale 2]".to_string());
    }
    // `--palette all`: one export per colourway, OUT.NAME.json beside OUT.json.
    if PALETTE.get().and_then(|p| p.as_deref()) == Some("all") {
        let (text, load) = file_and_loader(&file)?;
        let plain = crate::sprite::format::parse_with(&text, &load, &sets).map_err(|e| format!("{}: {}", file, e))?;
        if plain.palettes.is_empty() {
            return Err(format!("{}: --palette all: this file has no palette lines", file));
        }
        let stem = out.strip_suffix(".json").unwrap_or(&out).to_string();
        for (name, _) in &plain.palettes {
            let s = crate::sprite::format::parse_in(&text, &load, &sets, Some(name)).map_err(|e| format!("{}: {}", file, e))?;
            export_one(&s, &file, &format!("{}.{}.json", stem, name), &format, only.clone(), fit_top, normals, split, up2)?;
        }
        return Ok(());
    }
    let s = read_sprite_with(&file, &sets)?;
    export_one(&s, &file, &out, &format, only, fit_top, normals, split, up2)
}

/// Exports one character's clips as an app sheet or an Aseprite sheet.
fn export_one(s: &crate::sprite::Sprite, file: &str, out: &str, format: &str, only: Option<Vec<String>>, fit_top: Option<i32>, normals: bool, split: bool, up2: bool) -> Result<(), String> {
    let s = s.clone();
    let names: Vec<String> = only.unwrap_or_else(|| s.clips.iter().map(|c| c.name.clone()).collect());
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
    for n in &names {
        let mut frames = crate::sprite::anim::render_clip(&s, n)?;
        let c = s.clips.iter().find(|c| &c.name == n).ok_or_else(|| format!("no clip '{}'", n))?;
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
            fx.push(crate::adapt::appsheet::Rendered { name: n.clone(), looped: c.looped, origin: c.origin, frames: only });
            frames = bare;
        }
        clips.push(crate::adapt::appsheet::Rendered { name: n.clone(), looped: c.looped, origin: c.origin, frames });
    }
    let write = |path: &str, bytes: Vec<u8>| std::fs::write(path, bytes).map_err(|e| format!("{}: {}", path, e));
    if format == "app" && up2 {
        return Err("--upscale goes with --format aseprite".to_string());
    }
    if format == "app" && normals {
        return Err("--normals goes with --format aseprite".to_string());
    }
    if format == "app" {
        let text = crate::adapt::appsheet::export(&s, &mut clips, fit_top).map_err(|e| format!("{}: {}", file, e))?;
        return write(out, text.into_bytes());
    }
    if fit_top.is_some() {
        for c in clips.iter_mut() {
            for (_, f) in c.frames.iter_mut() {
                crate::adapt::appsheet::fit_loose(f, c.origin.1 + fit_top.unwrap_or(0));
            }
        }
    }
    // MMPX 2x: every frame doubled, each canvas's origin with it (the sheet's cell is the
    // drawing's size doubled).
    let (sw, sh) = if up2 { (s.w * 2, s.h * 2) } else { (s.w, s.h) };
    if up2 {
        for c in clips.iter_mut().chain(fx.iter_mut()) {
            c.origin = (c.origin.0 * 2, c.origin.1 * 2);
            for (_, f) in c.frames.iter_mut() {
                *f = crate::sprite::upscale::mmpx(f);
            }
        }
    }
    let base = out.strip_suffix(".json").unwrap_or(out).to_string();
    let png = format!("{}.png", base);
    let image = png.rsplit(['/', '\\']).next().unwrap_or(&png).to_string();
    let (w, h, px, text) = crate::adapt::aseprite::export(&s.name, sw, sh, &clips, &image, VERSION);
    write(&png, crate::io::png(w, h, &px))?;
    if split {
        if fit_top.is_some() {
            for c in fx.iter_mut() {
                for (_, f) in c.frames.iter_mut() {
                    crate::adapt::appsheet::fit_loose(f, c.origin.1 + fit_top.unwrap_or(0));
                }
            }
        }
        let (w, h, px, _) = crate::adapt::aseprite::export(&s.name, sw, sh, &fx, &image, VERSION);
        write(&format!("{}_fx.png", base), crate::io::png(w, h, &px))?;
    }
    // The normal map sheet, frame for frame in the same places (OUT_n.png).
    if normals {
        let cx = crate::sprite::lint::Ctx::of(&s);
        for c in clips.iter_mut() {
            for (_, f) in c.frames.iter_mut() {
                *f = crate::sprite::light::normal_map(f, &cx);
            }
        }
        let (w, h, px, _) = crate::adapt::aseprite::export(&s.name, sw, sh, &clips, &image, VERSION);
        write(&format!("{}_n.png", base), crate::io::png(w, h, &px))?;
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
/// `--motion`, the motion checks instead (`sprite::motion`: pop, eye, prop, still, cadence, wrap).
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
    let names: Vec<String> = only.unwrap_or_else(|| s.clips.iter().map(|c| c.name.clone()).collect());
    if motion {
        let mut bad = 0;
        for n in &names {
            let r = crate::sprite::motion::check(&s, n)?;
            for f in &r.faults {
                println!("{}: {}", n, f);
            }
            // A clip whose motion breaks the checks on purpose (a roll turns the whole body).
            let allowed = s.lint_allow.iter().find(|(rule, clip, _)| rule == "motion" && clip == n);
            if let Some((_, _, why)) = allowed {
                println!("{}: {} faults allowed: {}", n, r.faults.len(), why);
            } else {
                bad += r.faults.len();
            }
            println!(
                "{}: pop {}, eye jump {:.1} px, props {}, still {} ms, cadence {}, wrap {:.2}: {}",
                n,
                r.pops,
                r.eye,
                r.props,
                r.still,
                if r.cadence { "uneven" } else { "even" },
                r.wrap,
                if r.faults.is_empty() || allowed.is_some() { "ok" } else { "FAIL" }
            );
        }
        println!("{}: {} clips checked for motion; {} faults", file, names.len(), bad);
        return if bad > 0 { Err(String::new()) } else { Ok(()) };
    }
    let watched: Vec<String> = s.bones.iter().filter(|b| b.visible.is_some()).map(|b| b.name.clone()).collect();
    let mut bad = 0;
    for n in &names {
        // A clip that turns or hides its props on purpose (`lint allow props CLIP because ...`).
        let allowed = s.lint_allow.iter().find(|(rule, clip, _)| rule == "props" && clip == n);
        let mut here = 0;
        for (f, bone, share) in crate::sprite::anim::hidden(&s, n)? {
            let want = s.bones.iter().find(|b| b.name == bone).and_then(|b| b.visible).unwrap_or(0.0);
            println!("{} frame {}: {} shows {:.0}% of its cells (needs {:.0}%)", n, f, bone, share * 100.0, want * 100.0);
            here += 1;
        }
        // Held items drawn from a sheet show their entry cell for cell, but where covered.
        for (f, bone, cells) in crate::sprite::anim::rigid(&s, n)? {
            println!("{} frame {}: {} differs from its sheet entry in {} cells (cut or changed, not covered)", n, f, bone, cells);
            here += 1;
        }
        match allowed {
            Some((_, _, why)) if here > 0 => println!("{}: {} frames allowed: {}", n, here, why),
            _ => bad += here,
        }
    }
    // Fidelity of every angle sheet: each angle against the item at rest.
    let mut sheets: Vec<(&usize, &crate::sprite::sheet::Sheet)> = s.sheets.iter().collect();
    sheets.sort_by_key(|p| *p.0);
    for (k, sh) in sheets {
        let name = &s.bones[*k].name;
        let mut faithful = 0;
        for e in 0..sh.n {
            let a = e as f64 * 360.0 / sh.n as f64;
            let f = crate::sprite::sheet::measure(sh, &sh.entries[e], a);
            let p = f.problems(sh.straight.is_some());
            if p.is_empty() {
                faithful += 1;
            } else {
                // A held item (visible=) must be faithful at every angle; a limb's pose sheet is
                // reported (a 2- or 3-pixel limb at a diagonal reads a pixel wider or narrower).
                let held = s.bones[*k].visible.is_some();
                println!("{} at {} degrees ({}{}): {}", name, a, if sh.approved[e] { "approved" } else { "generated" }, if held { "" } else { ", a limb: reported" }, p.join(", "));
                if held {
                    bad += 1;
                }
            }
        }
        let kind = match &sh.straight {
            Some(st) => {
                let blade = st.segments.iter().filter(|g| g.long()).max_by_key(|g| g.len());
                format!("straight, redrawn: blade {} long, {} wide", blade.map_or(0, |b| b.len()), blade.map_or(0, |b| b.width()))
            }
            None => "turned with cleanEdge".to_string(),
        };
        let approved = sh.approved.iter().filter(|&&a| a).count();
        println!("{}: angle sheet of {} ({}; {} approved): {} of {} angles faithful (length within 1 or 5%, constant width, whole guard, same colours, no loose pixel)", file, name, kind, approved, faithful, sh.n);
    }
    if watched.is_empty() {
        println!("{}: no bone has visible=, nothing to check", file);
    } else {
        println!("{}: {} clips checked for {}; {} frames hide them", file, names.len(), watched.join(", "), bad);
    }
    if bad > 0 {
        return Err(String::new());
    }
    Ok(())
}

/// `doug validate FILE.char ... [--json] [--set SLOT=VALUE ...]`: the mistakes that render without
/// an error (`sprite::validate`): chars with no region, unknown groups, selection chars no region
/// has. Fails when it finds any.
fn cmd_validate(args: &[String]) -> Result<(), String> {
    let mut files: Vec<String> = Vec::new();
    let mut sets: Vec<(String, String)> = Vec::new();
    let mut json = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json = true,
            "--set" => {
                sets.push(slot_value(args.get(i + 1).ok_or("--set needs a value")?)?);
                i += 1;
            }
            a if !a.starts_with('-') => files.push(a.to_string()),
            a => return Err(format!("validate: unknown argument '{}'", a)),
        }
        i += 1;
    }
    if files.is_empty() {
        return Err("usage: doug validate FILE.char ... [--json] [--set SLOT=VALUE ...]".to_string());
    }
    let mut bad = 0;
    let mut js: Vec<String> = Vec::new();
    for file in &files {
        let s = read_sprite_with(file, &sets)?;
        let p = crate::sprite::validate::problems(&s);
        bad += p.len();
        if json {
            let items: Vec<String> = p
                .iter()
                .map(|p| {
                    let cells: Vec<String> = p.cells.iter().map(|c| format!("[{},{}]", c.0, c.1)).collect();
                    format!("{{\"kind\":{},\"message\":{},\"cells\":[{}]}}", json_str(p.kind), json_str(&p.message), cells.join(","))
                })
                .collect();
            js.push(format!("{{\"file\":{},\"problems\":[{}]}}", json_str(file), items.join(",")));
            continue;
        }
        for p in &p {
            let cells: Vec<String> = p.cells.iter().map(|c| format!("{},{}", c.0, c.1)).collect();
            println!("{}: {}{}", file, p.message, if cells.is_empty() { String::new() } else { format!(" at {}", cells.join(" ")) });
        }
        println!("{}: {}", file, if p.is_empty() { "ok".to_string() } else { format!("{} problems", p.len()) });
    }
    if json {
        println!("[{}]", js.join(","));
    }
    if bad > 0 {
        return Err(String::new());
    }
    Ok(())
}

/// One linted frame or clip: its label and findings.
struct Linted {
    label: String,
    findings: Vec<crate::sprite::lint::Finding>,
}

pub(crate) fn json_str(s: &str) -> String {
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
    let mut runs: Vec<(String, Option<String>)> = Vec::new();
    for file in &files {
        if PALETTE.get().and_then(|p| p.as_deref()) == Some("all") {
            let (text, load) = file_and_loader(file)?;
            let plain = crate::sprite::format::parse_with(&text, &load, &[]).map_err(|e| format!("{}: {}", file, e))?;
            runs.push((file.clone(), None));
            for (name, _) in &plain.palettes {
                runs.push((file.clone(), Some(name.clone())));
            }
        } else {
            runs.push((file.clone(), PALETTE.get().cloned().flatten()));
        }
    }
    for (path, pal) in &runs {
        let s = {
            let (text, load) = file_and_loader(path)?;
            crate::sprite::format::parse_in(&text, &load, &[], pal.as_deref()).map_err(|e| format!("{}: {}", path, e))?
        };
        let shown = match pal {
            Some(p) => format!("{} [palette {}]", path, p),
            None => path.clone(),
        };
        let file = &shown;
        let mut cx = lint::Ctx::of(&s);
        cx.ground = ground;
        let mut out: Vec<Linted> = Vec::new();
        let mut views: Vec<Option<String>> = vec![None];
        let mut vn: Vec<&String> = s.views.keys().collect();
        vn.sort();
        views.extend(vn.into_iter().map(|v| Some(v.clone())));
        for v in &views {
            let f = s.render(v.as_deref(), false)?;
            let mut findings = lint::frame(&f, &cx);
            if v.is_none() {
                findings.extend(lint::head(&s));
            }
            out.push(Linted { label: format!("drawing {}", v.as_deref().unwrap_or("main")), findings });
        }
        // The odd frame (flicker, sparks; the main drawing again when it has none).
        {
            let f = s.render(None, true)?;
            out.push(Linted { label: "drawing main (odd)".to_string(), findings: lint::frame(&f, &cx) });
        }
        if let Some(only) = &clips {
            let names: Vec<String> = only.clone().unwrap_or_else(|| s.clips.iter().map(|c| c.name.clone()).collect());
            // One thread per clip (each renders and lints its frames); results kept in clip order.
            let one = |n: &String| -> Result<Vec<Linted>, String> {
                let frames = crate::sprite::anim::render_clip_untrailed(&s, n)?;
                let c = s.clips.iter().find(|c| &c.name == n).ok_or_else(|| format!("no clip '{}'", n))?;
                let mut v = Vec::new();
                for (k, (_, f)) in frames.iter().enumerate() {
                    v.push(Linted { label: format!("clip {} frame {}", n, k), findings: lint::frame(f, &cx) });
                }
                v.push(Linted { label: format!("clip {}", n), findings: lint::clip(&frames, c.looped, n.starts_with("idle"), &cx) });
                Ok(v)
            };
            let done: Vec<Result<Vec<Linted>, String>> = std::thread::scope(|sc| {
                let hs: Vec<_> = names.iter().map(|n| sc.spawn(|| one(n))).collect();
                hs.into_iter().map(|h| h.join().unwrap()).collect()
            });
            for r in done {
                out.extend(r?);
            }
        }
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
            if matches!(k, "style" | "parts" | "extends" | "include") {
                if let Some(rel) = w.next() {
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
    let s = crate::sprite::format::parse_with(&text, &load, &opts.sets).map_err(|e| format!("{}: {}", opts.file, e))?;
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
}

/// `items.iter().map(f)` on up to `available_parallelism` threads, results in item order.
fn par_map<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let n = std::thread::available_parallelism().map_or(1, |n| n.get()).min(items.len().max(1));
    let next = AtomicUsize::new(0);
    let mut out: Vec<Option<R>> = (0..items.len()).map(|_| None).collect();
    let parts: Vec<Vec<(usize, R)>> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..n)
            .map(|_| {
                sc.spawn(|| {
                    let mut got = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= items.len() {
                            break got;
                        }
                        got.push((i, f(&items[i])));
                    }
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for (i, r) in parts.into_iter().flatten() {
        out[i] = Some(r);
    }
    out.into_iter().map(|r| r.unwrap()).collect()
}
