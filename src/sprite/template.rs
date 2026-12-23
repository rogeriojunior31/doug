// Templates: a `.char` with slots, parts placed from a part library, and inheritance.
//
// A template is expanded, as text, into a plain `.char` before it is parsed, so what `doug new`
// writes and what `doug sprite` renders are the same file:
//
//   extends base.char            # the base file's lines come in here; a later definition of a
//                                #   named thing (rows, view V, clip C, region C, ramp R, group G,
//                                #   piece P, pic P, slot S, sprite, lamp, ink...) replaces it
//   clear marks                  # drops the marks (glints, sparks, clips, views...) above
//   slot head helm-knight        # a value a new character fills; `${head}` reads it
//   parts parts/heads.parts      # a part library
//   place ${head} at=9,11 as=head [in=main,front] [map=ab,cd] [swap=cloak:moss] [under]
//
// `place` pastes a library part into the drawing (and each view) with its anchor on `at`. Its
// `as=ROLE` names it for the clips: `${ROLE.chars}` is the chars it placed, `${ROLE.NAME}` each of
// its points (moved to where it landed), char lists and values. A later `place` of the same role
// replaces an earlier one (a child template swaps the head). The part's region, glint and mark lines
// come with it. A `.parts` file:
//
//   ramp NAME #.. #..            # shared by its parts
//   part helm-knight anchor=9,11
//   region h iron
//   glint 3,2
//   point grip 14.5,19
//   chars eyes y                 # a list of the part's chars (follows map=)
//   value raise -150             # any text
//   rows ... end                 # run-length rows, as in a `.char`
//   view front ... end           # its drawing in a view; an empty view block: not in that view
//   end

use super::format::{block_rows, strip_comment, Loader};
use super::grid::{runs, EMPTY};
use std::collections::HashMap;

/// True when a file uses any template line, so plain files are parsed exactly as they were.
pub fn uses_templates(text: &str) -> bool {
    lines_ctx(&text.lines().map(|l| l.to_string()).collect::<Vec<_>>()).iter().any(|(l, ctx)| {
        *ctx == Ctx::Top && matches!(first_word(l), "extends" | "slot" | "parts" | "place" | "clear")
    })
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Ctx {
    /// A line outside any block.
    Top,
    /// A block's opening line (`rows`, `view V`, `pic P`, `clip C`).
    Open,
    /// A drawing row inside `rows`, `view` or `pic`.
    Row,
    /// A line inside a clip.
    Clip,
    /// A block's `end`.
    End,
}

fn first_word(line: &str) -> &str {
    strip_comment(line).split_whitespace().next().unwrap_or("")
}

/// Each line with where it stands: outside blocks, a block's head or end, a row, a clip line.
fn lines_ctx(lines: &[String]) -> Vec<(String, Ctx)> {
    let mut out = Vec::new();
    // 0: top, 1: drawing block, 2: clip.
    let mut state = 0;
    for raw in lines {
        let ctx = match state {
            1 => {
                let t = raw.trim();
                if t == "end" {
                    state = 0;
                    Ctx::End
                } else {
                    Ctx::Row
                }
            }
            2 => {
                if strip_comment(raw).trim() == "end" {
                    state = 0;
                    Ctx::End
                } else {
                    Ctx::Clip
                }
            }
            _ => match first_word(raw) {
                "rows" | "view" | "pic" | "angle" => {
                    state = 1;
                    Ctx::Open
                }
                "clip" | "model" => {
                    state = 2;
                    Ctx::Open
                }
                _ => Ctx::Top,
            },
        };
        out.push((raw.clone(), ctx));
    }
    out
}

/// A version of the character the file names: `variant NAME SLOT=VALUE ... [palette=NAME]`.
#[derive(Clone, Debug, PartialEq)]
pub struct Variant {
    pub name: String,
    pub sets: Vec<(String, String)>,
    pub palette: Option<String>,
}

/// The file's variants, its bases' included, in order.
pub fn variants(text: &str, load: &Loader) -> Result<Vec<Variant>, String> {
    let mut out = Vec::new();
    for it in settle(items_of(&flatten(text, "", load, 0)?))?.iter().filter(|i| i.kind == "variant") {
        let line = strip_comment(&it.lines[0]);
        let mut w = line.split_whitespace().skip(1);
        let name = w.next().filter(|n| !n.contains('=')).ok_or("variant NAME SLOT=VALUE ... [palette=NAME]: missing name")?;
        if name == "all" || name.contains(['/', '\\', ':', '.']) {
            return Err(format!("variant: '{}' cannot be a variant's name (it names a folder)", name));
        }
        let mut v = Variant { name: name.to_string(), sets: Vec::new(), palette: None };
        for kv in w {
            match kv.split_once('=').ok_or_else(|| format!("variant {}: '{}' is not SLOT=VALUE", name, kv))? {
                ("palette", p) => v.palette = Some(p.to_string()),
                (k, x) => v.sets.push((k.to_string(), x.to_string())),
            }
        }
        out.push(v);
    }
    Ok(out)
}

/// `dir/name`, with `a/../` folded; an empty `dir` leaves `name` as it is.
pub fn join(dir: &str, name: &str) -> String {
    if dir.is_empty() || name.starts_with('/') || name.contains(':') {
        return name.to_string();
    }
    let mut parts: Vec<&str> = dir.split(['/', '\\']).filter(|p| !p.is_empty() && *p != ".").collect();
    for p in name.split(['/', '\\']) {
        match p {
            "" | "." => {}
            ".." if parts.last().map_or(false, |l| *l != "..") => {
                parts.pop();
            }
            _ => parts.push(p),
        }
    }
    parts.join("/")
}

fn dir_of(path: &str) -> String {
    match path.rfind(['/', '\\']) {
        Some(i) => path[..i].to_string(),
        None => String::new(),
    }
}

/// The file with every `extends` replaced by the base file's lines; paths in a base file's
/// `include`, `style`, `parts` and `extends` lines are made relative to the first file.
fn flatten(text: &str, dir: &str, load: &Loader, depth: usize) -> Result<Vec<String>, String> {
    if depth > 8 {
        return Err("extends nested too deep".to_string());
    }
    let mut out = Vec::new();
    for (line, ctx) in lines_ctx(&text.lines().map(|l| l.to_string()).collect::<Vec<_>>()) {
        if ctx != Ctx::Top {
            out.push(line);
            continue;
        }
        let words: Vec<&str> = strip_comment(&line).split_whitespace().collect();
        match words.first().copied() {
            Some("extends") => {
                let path = join(dir, words.get(1).ok_or("extends: missing file")?);
                let base = load(&path)?;
                out.extend(flatten(&base, &dir_of(&path), load, depth + 1).map_err(|e| format!("{}: {}", path, e))?);
            }
            Some(w @ ("include" | "style" | "parts")) if !dir.is_empty() && !words.get(1).is_some_and(|f| f.starts_with("doug:")) => {
                let path = join(dir, words.get(1).ok_or(format!("{}: missing file", w))?);
                out.push(std::iter::once(format!("{} {}", w, path)).chain(words[2..].iter().map(|s| s.to_string())).collect::<Vec<_>>().join(" "));
            }
            _ => out.push(line),
        }
    }
    Ok(out)
}

/// One top-level line or one whole block, with the name a later definition replaces it by.
#[derive(Clone, Debug)]
struct Item {
    lines: Vec<String>,
    key: Option<String>,
    kind: String,
}

fn items_of(lines: &[String]) -> Vec<Item> {
    let mut out: Vec<Item> = Vec::new();
    let mut open = false;
    for (line, ctx) in lines_ctx(lines) {
        if open {
            out.last_mut().unwrap().lines.push(line);
            if ctx == Ctx::End {
                open = false;
            }
            continue;
        }
        let words: Vec<String> = strip_comment(&line).split_whitespace().map(|w| w.to_string()).collect();
        let kind = words.first().cloned().unwrap_or_default();
        let arg = words.get(1).cloned().unwrap_or_default();
        let key = match kind.as_str() {
            "sprite" | "rows" | "lamp" | "ink" | "sparks-need" | "style" => Some(kind.clone()),
            "view" | "pic" | "clip" | "region" | "ramp" | "group" | "piece" | "slot" | "variant" | "flicker" => Some(format!("{} {}", kind, arg)),
            _ => None,
        };
        open = ctx == Ctx::Open;
        out.push(Item { lines: vec![line], key, kind });
    }
    out
}

/// Later definitions replace earlier ones (in the earlier one's place); `clear KIND` drops the
/// lines of that kind above it.
fn settle(items: Vec<Item>) -> Result<Vec<Item>, String> {
    let mut out: Vec<Item> = Vec::new();
    for it in items {
        if it.kind == "clear" {
            let w: Vec<&str> = strip_comment(&it.lines[0]).split_whitespace().collect();
            let kind = match w.get(1).copied() {
                Some("marks") => "mark",
                Some("glints") => "glint",
                Some("sparks") => "spark",
                Some("clips") => "clip",
                Some("views") => "view",
                Some("places") => "place",
                Some("groups") => "group",
                Some("pics") => "pic",
                Some("pieces") => "piece",
                Some("flickers") => "flicker",
                other => return Err(format!("clear: marks, glints, sparks, clips, views, places, groups, pics, pieces or flickers, got '{}'", other.unwrap_or(""))),
            };
            out.retain(|o| o.kind != kind);
            continue;
        }
        if let Some(k) = &it.key {
            if let Some(o) = out.iter_mut().find(|o| o.key.as_ref() == Some(k)) {
                *o = it;
                continue;
            }
        }
        out.push(it);
    }
    Ok(out)
}

/// `${NAME}` replaced from `vars`, innermost first, so a name can be built from a value
/// (`${body.${hold}}`); an unknown name is an error. Values are not read again.
fn substitute(line: &str, vars: &HashMap<String, String>) -> Result<String, String> {
    let mut s = line.to_string();
    // Where substituted text ends: `${` inside a value is left as it is.
    let mut done = 0;
    loop {
        let Some(close) = s[done..].find('}').map(|i| i + done) else { break };
        let Some(open) = s[done..close].rfind("${").map(|i| i + done) else {
            if s[done..].contains("${") {
                done = close + 1;
                continue;
            }
            break;
        };
        let name = &s[open + 2..close];
        let v = vars.get(name).ok_or_else(|| {
            let mut known: Vec<&String> = vars.keys().collect();
            known.sort();
            format!("no value '${{{}}}' (known: {})", name, known.iter().map(|k| k.as_str()).collect::<Vec<_>>().join(", "))
        })?;
        // An enclosing `${` still open before this one: rescan from it; otherwise go past the value.
        let outer = s[done..open].contains("${");
        s = format!("{}{}{}", &s[..open], v, &s[close + 1..]);
        if !outer {
            done = open + v.len();
        }
    }
    if s[done..].contains("${") {
        return Err(format!("'${{' without '}}' in '{}'", line.trim()));
    }
    Ok(s)
}

/// `substitute` on a line's code, its comment left as written.
fn subst_code(line: &str, vars: &HashMap<String, String>) -> Result<String, String> {
    let code = strip_comment(line);
    Ok(format!("{}{}", substitute(code, vars)?, &line[code.len()..]))
}

/// A drawing in a part library.
#[derive(Clone, Debug, Default)]
pub struct Part {
    pub name: String,
    pub anchor: (i32, i32),
    /// `region`, `glint` and `mark` lines, in the part's own coordinates.
    pub regions: Vec<(char, String)>,
    pub glints: Vec<(f64, f64, Option<String>)>,
    pub marks: Vec<((i32, i32), (i32, i32), char)>,
    pub points: Vec<(String, (f64, f64))>,
    pub char_lists: Vec<(String, String)>,
    pub values: Vec<(String, String)>,
    pub rows: Vec<Vec<char>>,
    /// Its drawing in named views; an empty one means it is not in that view.
    pub views: HashMap<String, Vec<Vec<char>>>,
    /// The library file's `ramp` lines.
    pub ramps: Vec<String>,
}

fn xy_i(s: &str) -> Result<(i32, i32), String> {
    let (a, b) = s.split_once(',').ok_or_else(|| format!("expected X,Y, got '{}'", s))?;
    let p = |v: &str| v.trim().parse::<i32>().map_err(|_| format!("expected a whole number, got '{}'", v));
    Ok((p(a)?, p(b)?))
}

fn xy_f(s: &str) -> Result<(f64, f64), String> {
    let (a, b) = s.split_once(',').ok_or_else(|| format!("expected X,Y, got '{}'", s))?;
    let p = |v: &str| v.trim().parse::<f64>().map_err(|_| format!("expected a number, got '{}'", v));
    Ok((p(a)?, p(b)?))
}

fn one_char(s: &str) -> Result<char, String> {
    let s = if s.len() > 2 && s.starts_with('"') && s.ends_with('"') { &s[1..s.len() - 1] } else { s };
    let mut it = s.chars();
    match (it.next(), it.next()) {
        (Some(c), None) if c != '.' => Ok(c),
        _ => Err(format!("expected one char (not '.'), got '{}'", s)),
    }
}

/// Parses a `.parts` file.
pub fn parse_parts(text: &str) -> Result<Vec<Part>, String> {
    let mut out: Vec<Part> = Vec::new();
    let mut ramps: Vec<String> = Vec::new();
    let mut part: Option<Part> = None;
    // The drawing block being read inside a part: None for the main rows, Some(view).
    let mut block: Option<Option<String>> = None;
    let mut rows: Vec<Vec<char>> = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        let err = |e: String| format!("line {}: {}", n + 1, e);
        if let Some(b) = &block {
            let t = raw.trim();
            if t == "end" {
                let p = part.as_mut().unwrap();
                match b {
                    None => p.rows = std::mem::take(&mut rows),
                    Some(v) => {
                        p.views.insert(v.clone(), std::mem::take(&mut rows));
                    }
                }
                block = None;
            } else if !(t.is_empty() || t == "#" || t.starts_with("# ")) {
                rows.extend(block_rows(t).iter().map(|r| runs(r)));
            }
            continue;
        }
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        let arg = |i: usize| words.get(i).copied().ok_or_else(|| err(format!("{}: missing value", words[0])));
        let Some(p) = part.as_mut() else {
            match words[0] {
                "ramp" => ramps.push(line.to_string()),
                "part" => {
                    let mut p = Part { name: arg(1)?.to_string(), ..Part::default() };
                    for w in &words[2..] {
                        match w.split_once('=') {
                            Some(("anchor", v)) => p.anchor = xy_i(v).map_err(err)?,
                            _ => return Err(err(format!("part: unknown setting '{}' (anchor)", w))),
                        }
                    }
                    part = Some(p);
                }
                w => return Err(err(format!("unknown line '{}' in a part library (ramp, part)", w))),
            }
            continue;
        };
        match words[0] {
            "end" => {
                let mut p = part.take().unwrap();
                p.ramps = ramps.clone();
                out.retain(|o| o.name != p.name);
                out.push(p);
            }
            "rows" => block = Some(None),
            "view" => block = Some(Some(arg(1)?.to_string())),
            "region" => {
                let ch = one_char(arg(1)?).map_err(err)?;
                p.regions.push((ch, words[2..].join(" ")));
            }
            "glint" => {
                let (x, y) = xy_f(arg(1)?).map_err(err)?;
                let on = words.get(2).and_then(|w| w.strip_prefix("on=")).map(|v| v.to_string());
                p.glints.push((x, y, on));
            }
            "mark" => p.marks.push((xy_i(arg(1)?).map_err(err)?, xy_i(arg(2)?).map_err(err)?, one_char(arg(3)?).map_err(err)?)),
            "point" => p.points.push((arg(1)?.to_string(), xy_f(arg(2)?).map_err(err)?)),
            "chars" => p.char_lists.push((arg(1)?.to_string(), arg(2)?.to_string())),
            "value" => p.values.push((arg(1)?.to_string(), words[2..].join(" "))),
            w => return Err(err(format!("unknown line '{}' in part {} (region, glint, mark, point, chars, value, rows, view, end)", w, p.name))),
        }
    }
    if block.is_some() || part.is_some() {
        return Err("a part or its rows have no `end`".to_string());
    }
    Ok(out)
}

/// A `place` line, read.
#[derive(Clone, Debug)]
struct Place {
    part: String,
    at: (i32, i32),
    role: Option<String>,
    only: Option<Vec<String>>,
    map: HashMap<char, char>,
    swap: Vec<(String, String)>,
    under: bool,
}

fn read_place(line: &str) -> Result<Place, String> {
    let words: Vec<&str> = strip_comment(line).split_whitespace().collect();
    let part = words.get(1).ok_or("place: missing part name")?.to_string();
    let mut p = Place { part, at: (0, 0), role: None, only: None, map: HashMap::new(), swap: Vec::new(), under: false };
    let mut at = false;
    for w in &words[2..] {
        match w.split_once('=') {
            Some(("at", v)) => {
                p.at = xy_i(v)?;
                at = true;
            }
            Some(("as", v)) => p.role = Some(v.to_string()),
            Some(("in", v)) => p.only = Some(v.split(',').map(|s| s.to_string()).collect()),
            Some(("map", v)) => {
                for pair in v.split(',') {
                    let c: Vec<char> = pair.chars().collect();
                    if c.len() != 2 || c.contains(&EMPTY) {
                        return Err(format!("place: map is FROMTO pairs, two chars each (map=hH,yE), got '{}'", pair));
                    }
                    p.map.insert(c[0], c[1]);
                }
            }
            Some(("swap", v)) => {
                for pair in v.split(',') {
                    let (a, b) = pair.split_once(':').ok_or_else(|| format!("place: swap is OLD:NEW (a ramp or a colour), got '{}'", pair))?;
                    p.swap.push((a.to_string(), b.to_string()));
                }
            }
            None if *w == "under" => p.under = true,
            _ => return Err(format!("place: unknown setting '{}' (at, as, in, map, swap, under)", w)),
        }
    }
    if !at && p.part != "none" {
        return Err("place: at=X,Y is required".to_string());
    }
    Ok(p)
}

fn num_text(v: f64) -> String {
    if v.fract() == 0.0 {
        format!("{}", v as i64)
    } else {
        format!("{}", v)
    }
}

fn quote_char(c: char) -> String {
    if c == '#' || c == '"' {
        format!("\"{}\"", c)
    } else {
        c.to_string()
    }
}

/// A row as run-length text (`8. 5h k`), trailing empty cells left off.
pub fn encode_row(cells: &[char]) -> String {
    let end = cells.iter().rposition(|&c| c != EMPTY).map_or(0, |i| i + 1);
    let mut toks = Vec::new();
    let mut i = 0;
    while i < end {
        let c = cells[i];
        let mut j = i;
        while j < end && cells[j] == c {
            j += 1;
        }
        toks.push(if j - i == 1 { c.to_string() } else { format!("{}{}", j - i, c) });
        i = j;
    }
    toks.join(" ")
}

/// Expands a template into a plain `.char`: base files merged, slots filled (`sets` override
/// them), parts placed into the drawing and its views, and every `${...}` replaced.
pub fn expand(text: &str, load: &Loader, sets: &[(String, String)]) -> Result<String, String> {
    let items = settle(items_of(&flatten(text, "", load, 0)?))?;

    // Slots, then the values set over them.
    let mut vars: HashMap<String, String> = HashMap::new();
    let mut slot_names: Vec<String> = Vec::new();
    for it in &items {
        if it.kind == "slot" {
            let l = strip_comment(&it.lines[0]).trim().to_string();
            let mut w = l.splitn(3, char::is_whitespace);
            w.next();
            let name = w.next().ok_or("slot: missing name")?.to_string();
            let value = w.next().unwrap_or("").trim().to_string();
            if !slot_names.contains(&name) {
                slot_names.push(name.clone());
            }
            vars.insert(name, value);
        }
    }
    for (k, v) in sets {
        if !vars.contains_key(k) {
            return Err(format!("--set {}: no slot '{}' (slots: {})", k, k, slot_names.join(", ")));
        }
        vars.insert(k.clone(), v.clone());
    }

    // Part libraries and placements (a later place of a role takes the earlier one's turn).
    let mut lib: HashMap<String, Part> = HashMap::new();
    // Place lines by role, read in order later: a place may use the points of one above it.
    let mut places: Vec<(Option<String>, String)> = Vec::new();
    for it in &items {
        match it.kind.as_str() {
            "parts" => {
                let l = substitute(strip_comment(&it.lines[0]), &vars)?;
                let path = l.split_whitespace().nth(1).ok_or("parts: missing file")?.to_string();
                for p in parse_parts(&load(&path)?).map_err(|e| format!("{}: {}", path, e))? {
                    lib.insert(p.name.clone(), p);
                }
            }
            "place" => {
                let code = strip_comment(&it.lines[0]).to_string();
                let role = code.split_whitespace().find_map(|w| w.strip_prefix("as=")).map(|r| r.to_string());
                match places.iter_mut().find(|o| o.0.is_some() && o.0 == role) {
                    Some(o) => o.1 = code,
                    None => places.push((role, code)),
                }
            }
            _ => {}
        }
    }

    // The drawing and its views, as grids.
    let (mut w, mut h) = (0usize, 0usize);
    for it in &items {
        if it.kind == "sprite" {
            let l = substitute(strip_comment(&it.lines[0]), &vars)?;
            let size = l.split_whitespace().nth(2).ok_or("sprite NAME WxH: missing size")?.to_string();
            let (a, b) = size.split_once('x').ok_or("size is WxH")?;
            w = a.parse().map_err(|_| "size is WxH")?;
            h = b.parse().map_err(|_| "size is WxH")?;
        }
    }
    if w == 0 || h == 0 {
        return Err("missing `sprite NAME WxH` line".to_string());
    }
    let grid_of = |it: &Item| -> Vec<char> {
        let mut g = vec![EMPTY; w * h];
        let mut y = 0;
        for l in &it.lines[1..it.lines.len().saturating_sub(1)] {
            let t = l.trim();
            if t.is_empty() || t == "#" || t.starts_with("# ") {
                continue;
            }
            for r in block_rows(t) {
                if y < h {
                    for (x, c) in runs(&r).into_iter().take(w).enumerate() {
                        g[y * w + x] = c;
                    }
                }
                y += 1;
            }
        }
        g
    };
    // Drawings by name ("main" for the rows), in file order.
    let mut drawings: Vec<(String, Vec<char>)> = Vec::new();
    for it in &items {
        if it.kind == "rows" {
            drawings.push(("main".to_string(), grid_of(it)));
        } else if it.kind == "view" {
            let name = strip_comment(&it.lines[0]).split_whitespace().nth(1).unwrap_or("").to_string();
            drawings.push((name, grid_of(it)));
        }
    }
    if !drawings.iter().any(|d| d.0 == "main") {
        drawings.insert(0, ("main".to_string(), vec![EMPTY; w * h]));
    }

    // Place the parts; gather their lines and the values the clips read.
    let mut extra: Vec<String> = Vec::new();
    let mut ramps_added: Vec<String> = Vec::new();
    let mut own_regions: HashMap<char, String> = HashMap::new();
    for it in &items {
        if it.kind == "region" {
            let l = substitute(strip_comment(&it.lines[0]), &vars)?;
            let ws: Vec<&str> = l.split_whitespace().collect();
            if ws.len() >= 3 {
                own_regions.insert(one_char(ws[1])?, ws[2..].join(" "));
            }
        }
    }
    let mut placed_regions: HashMap<char, (String, String)> = HashMap::new();
    for (_, line) in &places {
        let p = &read_place(&substitute(line, &vars)?)?;
        if p.part == "none" {
            if let Some(r) = &p.role {
                vars.insert(format!("{}.chars", r), String::new());
                vars.insert(format!("{}.part", r), "none".to_string());
            }
            continue;
        }
        let part = lib.get(&p.part).ok_or_else(|| {
            let mut names: Vec<&String> = lib.keys().collect();
            names.sort();
            format!("place: no part '{}' (the libraries hold: {})", p.part, names.iter().map(|n| n.as_str()).collect::<Vec<_>>().join(", "))
        })?;
        let m = |c: char| *p.map.get(&c).unwrap_or(&c);
        let (ox, oy) = (p.at.0 - part.anchor.0, p.at.1 - part.anchor.1);
        let mut chars: Vec<char> = Vec::new();
        let mut in_main = false;
        for (name, g) in drawings.iter_mut() {
            if let Some(only) = &p.only {
                if !only.iter().any(|o| o == name) {
                    continue;
                }
            }
            let src = if name == "main" { Some(&part.rows) } else { part.views.get(name.as_str()).or(Some(&part.rows)) };
            let Some(src) = src else { continue };
            if name == "main" {
                in_main = true;
            }
            for (y, row) in src.iter().enumerate() {
                for (x, &c) in row.iter().enumerate() {
                    if c == EMPTY {
                        continue;
                    }
                    let (gx, gy) = (ox + x as i32, oy + y as i32);
                    if gx < 0 || gy < 0 || gx as usize >= w || gy as usize >= h {
                        continue;
                    }
                    let i = gy as usize * w + gx as usize;
                    if p.under && g[i] != EMPTY {
                        continue;
                    }
                    let c = m(c);
                    g[i] = c;
                    if !chars.contains(&c) {
                        chars.push(c);
                    }
                }
            }
        }
        for r in &part.ramps {
            if !ramps_added.contains(r) {
                ramps_added.push(r.clone());
            }
        }
        extra.push(format!("# part {}{}", p.part, p.role.as_ref().map_or(String::new(), |r| format!(" ({})", r))));
        for (c, def) in &part.regions {
            let c = m(*c);
            let def = def.split_whitespace().map(|wd| p.swap.iter().find(|s| s.0 == wd).map_or(wd.to_string(), |s| s.1.clone())).collect::<Vec<_>>().join(" ");
            // The file's own `region` line for the char wins: that is how a part is recoloured.
            if own_regions.contains_key(&c) {
                continue;
            }
            if let Some((other, d)) = placed_regions.get(&c) {
                if *d != def {
                    return Err(format!("place {}: its char '{}' ({}) is '{}' in part {}; give it another char with map={}X", p.part, c, def, d, other, c));
                }
                continue;
            }
            placed_regions.insert(c, (p.part.clone(), def.clone()));
            extra.push(format!("region {} {}", quote_char(c), def));
        }
        if in_main {
            for ((x0, y0), (x1, y1), c) in &part.marks {
                extra.push(format!("mark {},{} {},{} {}", x0 + ox, y0 + oy, x1 + ox, y1 + oy, quote_char(m(*c))));
            }
            for (x, y, on) in &part.glints {
                let on = on.as_ref().map_or(String::new(), |o| format!(" on={}", o.chars().map(m).collect::<String>()));
                extra.push(format!("glint {},{}{}", num_text(x + ox as f64), num_text(y + oy as f64), on));
            }
        }
        if let Some(r) = &p.role {
            vars.insert(format!("{}.chars", r), chars.iter().collect());
            vars.insert(format!("{}.part", r), p.part.clone());
            vars.insert(format!("{}.at", r), format!("{},{}", p.at.0, p.at.1));
            for (n, (x, y)) in &part.points {
                vars.insert(format!("{}.{}", r, n), format!("{},{}", num_text(x + ox as f64), num_text(y + oy as f64)));
            }
            for (n, cs) in &part.char_lists {
                vars.insert(format!("{}.{}", r, n), cs.chars().map(m).collect());
            }
            for (n, v) in &part.values {
                vars.insert(format!("{}.{}", r, n), v.clone());
            }
        }
    }

    // Write the plain file.
    let mut out: Vec<String> = Vec::new();
    if !slot_names.is_empty() {
        out.push(format!("# Slots: {}", slot_names.iter().map(|n| format!("{}={}", n, vars[n])).collect::<Vec<_>>().join(" ")));
    }
    let mut extra_done = false;
    let rows_text = |g: &[char]| -> Vec<String> { (0..h).map(|y| format!("\"{}\"", encode_row(&g[y * w..(y + 1) * w]))).collect() };
    // A comment-only line, which goes with the line below it.
    let is_note = |l: &str| l.trim_start().starts_with('#') && strip_comment(l).trim().is_empty();
    // The first file's opening comment describes the template, not what it makes.
    let lead = items.iter().take_while(|i| i.lines.len() == 1 && (is_note(&i.lines[0]) || i.lines[0].trim().is_empty())).count();
    for it in &items[lead..] {
        match it.kind.as_str() {
            "slot" | "parts" | "place" | "variant" => {
                // Its comment goes with it.
                while out.last().map_or(false, |l| is_note(l)) {
                    out.pop();
                }
                continue;
            }
            "rows" | "view" => {
                if !extra_done {
                    // Before the comment that heads this block.
                    let mut notes = Vec::new();
                    while out.last().map_or(false, |l| is_note(l)) {
                        notes.insert(0, out.pop().unwrap());
                    }
                    out.extend(ramps_added.iter().cloned());
                    out.append(&mut extra);
                    out.push(String::new());
                    extra_done = true;
                    // A file of placed parts may have no rows of its own: the main drawing goes first.
                    if !items.iter().any(|i| i.kind == "rows") {
                        out.push("rows".to_string());
                        out.extend(rows_text(&drawings[0].1));
                        out.push("end".to_string());
                        out.push(String::new());
                    }
                    out.extend(notes);
                }
                let name = if it.kind == "rows" { "main".to_string() } else { strip_comment(&it.lines[0]).split_whitespace().nth(1).unwrap_or("").to_string() };
                let g = &drawings.iter().find(|d| d.0 == name).unwrap().1;
                out.push(if it.kind == "rows" { "rows".to_string() } else { format!("view {}", name) });
                out.extend(rows_text(g));
                out.push("end".to_string());
            }
            _ => {
                for (l, ctx) in lines_ctx(&it.lines) {
                    out.push(if ctx == Ctx::Row { l } else { subst_code(&l, &vars)? });
                }
            }
        }
    }
    // A model draws itself: it needs no empty rows.
    if !extra_done && (!extra.is_empty() || !items.iter().any(|i| i.kind == "model")) {
        out.extend(ramps_added.iter().cloned());
        out.append(&mut extra);
        out.push("rows".to_string());
        out.extend(rows_text(&drawings[0].1));
        out.push("end".to_string());
    }
    // Lines taken out leave runs of blank lines: one is enough.
    out.dedup_by(|a, b| a.trim().is_empty() && b.trim().is_empty());
    let mut text = out.join("\n");
    text.push('\n');
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(list: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Result<String, String> {
        move |p: &str| list.iter().find(|f| f.0 == p).map(|f| f.1.to_string()).ok_or_else(|| format!("no file {}", p))
    }

    const LIB: &str = "part dot anchor=1,1\nregion a #ff0000\npoint tip 1.5,0\nchars eye a\nvalue lift -30\nrows\n.\n. a\nend\nview side\nend\nend\n\
part bar anchor=0,0\nregion b #00ff00\nglint 1,0\nrows\n3b\nend\nend\n\
part blue anchor=0,0\nregion a #0000ff\nrows\na\nend\nend\n";

    #[test]
    fn variants_are_read_with_their_bases_and_left_out_of_what_is_made() {
        let load = files(&[("base.char", "sprite t 3x3\nslot a 1\nvariant red palette=red a=2\nvariant big a=3\n")]);
        let text = "extends base.char\nvariant big a=4\nmodel scale=${a}\nend\n";
        let v = variants(text, &load).unwrap();
        assert_eq!(v.iter().map(|v| v.name.as_str()).collect::<Vec<_>>(), ["red", "big"]);
        assert_eq!((v[0].palette.as_deref(), &v[1].sets[..]), (Some("red"), &[("a".to_string(), "4".to_string())][..]));
        let made = expand(text, &load, &v[1].sets).unwrap();
        assert!(made.contains("scale=4") && !made.contains("variant") && !made.contains("rows"), "{}", made);
        assert!(variants("sprite t 3x3\nvariant all a=1\n", &load).is_err());
    }

    #[test]
    fn rows_round_trip() {
        let cells: Vec<char> = "..hhhk....".chars().collect();
        assert_eq!(encode_row(&cells), "2. 3h k");
        assert_eq!(runs("2. 3h k"), "..hhhk".chars().collect::<Vec<_>>());
        assert_eq!(join("a/b", "../c.txt"), "a/c.txt");
        assert_eq!(join("", "c.txt"), "c.txt");
        let v: HashMap<String, String> = [("hold", "side"), ("body.side", "3,4"), ("x", "${y}")].iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        assert_eq!(substitute("at=${body.${hold}} ${x}!", &v).unwrap(), "at=3,4 ${y}!");
        assert!(substitute("at=${nope}", &v).is_err());
        assert!(substitute("at=${hold", &v).is_err());
    }

    #[test]
    fn places_parts_fills_slots_and_names_roles() {
        static F: &[(&str, &str)] = &[("lib.parts", LIB)];
        let t = "sprite t 4x3\nslot what dot\nparts lib.parts\nplace ${what} at=2,1 as=head\nplace bar at=0,2\ngroup head chars=${head.chars}\n\
rows\nend\nview side\n4c\nend\n";
        let more = format!("{}piece w chars=${{head.eye}} pivot=${{head.tip}} angle=${{head.lift}} # ${{not.read}}\n", t);
        let out = expand(&more, &files(F), &[]).unwrap();
        assert!(out.contains("piece w chars=a pivot=2.5,0 angle=-30 # ${not.read}\n"), "{}", out);
        assert!(out.contains("\"\"\n\"2. a\"\n\"3b\"\n"), "{}", out);
        assert!(out.contains("group head chars=a\n"), "{}", out);
        assert!(out.contains("region a #ff0000\n") && out.contains("glint 1,2\n"), "{}", out);
        // The dot is not in the side view (its view block is empty); the bar is (its main rows).
        assert!(out.contains("view side\n\"4c\"\n\"\"\n\"3b\"\nend"), "{}", out);
        // --set swaps the slot; a missing part or slot is an error.
        let out = expand(t, &files(F), &[("what".into(), "bar".into())]).unwrap();
        assert!(out.contains("group head chars=b\n"), "{}", out);
        assert!(expand(t, &files(F), &[("what".into(), "nothing".into())]).is_err());
        assert!(expand(t, &files(F), &[("nope".into(), "x".into())]).is_err());
    }

    #[test]
    fn extends_overrides_and_conflicts() {
        static F: &[(&str, &str)] = &[
            ("lib.parts", LIB),
            ("base/base.char", "sprite b 3x2\ninclude ramps.txt\nregion a #000000\nmark 0,0 1,0 a\nrows\n3a\nend\nclip c\nframe 10\nend\n"),
        ];
        let t = "extends base/base.char\nregion a #111111\nclear marks\nrows\n2a\nend\nclip c\nframe 20\nend\n";
        let out = expand(t, &files(F), &[]).unwrap();
        // The base's path is made relative to this file; the child's rows, region and clip win.
        assert!(out.contains("include base/ramps.txt\n"), "{}", out);
        assert!(out.contains("region a #111111\n") && !out.contains("#000000"), "{}", out);
        assert!(!out.contains("mark "), "{}", out);
        assert!(out.contains("\"2a\"") && !out.contains("\"3a\""), "{}", out);
        assert!(out.contains("frame 20") && !out.contains("frame 10"), "{}", out);
        // The file's own region line recolours a part's char; two parts that give one char two
        // regions are refused, unless one is mapped to another char.
        let own = expand("sprite t 3x3\nregion a #123456\nparts lib.parts\nplace dot at=1,1\nrows\nend\n", &files(F), &[]).unwrap();
        assert!(own.contains("region a #123456") && !own.contains("#ff0000"), "{}", own);
        let bad = "sprite t 3x3\nparts lib.parts\nplace dot at=1,1\nplace blue at=0,0\nrows\nend\n";
        assert!(expand(bad, &files(F), &[]).is_err());
        let ok = "sprite t 3x3\nparts lib.parts\nplace dot at=1,1\nplace blue at=0,0 map=aZ swap=#0000ff:#00ffff\nrows\nend\n";
        let out = expand(ok, &files(F), &[]).unwrap();
        assert!(out.contains("region Z #00ffff") && out.contains("\"Z\"\n\". a\""), "{}", out);
    }
}
